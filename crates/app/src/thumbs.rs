//! Background thumbnail generation with a bounded worker pool and a disk cache.

use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::UNIX_EPOCH;

use futures::channel::oneshot;
use gpui::RenderImage;

use crate::icons;

const THUMBNAIL_SIZE: u32 = 128;
const MAX_QUEUED_JOBS: usize = 256;
const WORKER_THREADS: usize = 2;

pub enum ThumbOutcome {
    Ready(Arc<RenderImage>),
    Failed,
    Cancelled,
}

struct ThumbJob {
    path: String,
    generation: u64,
    reply: oneshot::Sender<ThumbOutcome>,
}

#[derive(Clone)]
pub struct ThumbnailService {
    queue: Arc<(Mutex<VecDeque<ThumbJob>>, Condvar)>,
    generation: Arc<AtomicU64>,
}

impl ThumbnailService {
    pub fn new() -> Self {
        let queue: Arc<(Mutex<VecDeque<ThumbJob>>, Condvar)> =
            Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));
        let generation = Arc::new(AtomicU64::new(0));

        for index in 0..WORKER_THREADS {
            let queue = Arc::clone(&queue);
            let generation = Arc::clone(&generation);
            let _ = std::thread::Builder::new()
                .name(format!("finder-thumbnail-{}", index))
                .spawn(move || worker_loop(queue, generation));
        }

        Self { queue, generation }
    }

    /// Queue a thumbnail request. Jobs are processed FIFO by a small fixed pool.
    pub fn enqueue(&self, path: String) -> oneshot::Receiver<ThumbOutcome> {
        let (tx, rx) = oneshot::channel();
        let generation = self.generation.load(Ordering::Relaxed);
        let (lock, condvar) = &*self.queue;
        let mut queue = lock.lock().unwrap();

        // Bound the queue; drop the oldest pending jobs so fast scrolling never
        // accumulates a huge backlog of stale off-screen work.
        while queue.len() >= MAX_QUEUED_JOBS {
            if let Some(old) = queue.pop_front() {
                let _ = old.reply.send(ThumbOutcome::Cancelled);
            } else {
                break;
            }
        }

        queue.push_back(ThumbJob {
            path,
            generation,
            reply: tx,
        });
        condvar.notify_one();
        rx
    }

    /// Cancel all pending jobs (used when changing directory/search).
    /// Jobs already being decoded finish, but their results are still cached.
    pub fn cancel_pending(&self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
        let (lock, _) = &*self.queue;
        let mut queue = lock.lock().unwrap();
        while let Some(job) = queue.pop_front() {
            let _ = job.reply.send(ThumbOutcome::Cancelled);
        }
    }
}

impl Default for ThumbnailService {
    fn default() -> Self {
        Self::new()
    }
}

fn worker_loop(queue: Arc<(Mutex<VecDeque<ThumbJob>>, Condvar)>, generation: Arc<AtomicU64>) {
    loop {
        let job = {
            let (lock, condvar) = &*queue;
            let mut queue = lock.lock().unwrap();
            loop {
                if let Some(job) = queue.pop_front() {
                    break job;
                }
                queue = condvar.wait(queue).unwrap();
            }
        };

        if job.generation != generation.load(Ordering::Relaxed) {
            let _ = job.reply.send(ThumbOutcome::Cancelled);
            continue;
        }

        let outcome = match load_or_generate_thumbnail(Path::new(&job.path), THUMBNAIL_SIZE) {
            Some(bytes) => match icons::png_to_render_image(&bytes) {
                Some(image) => ThumbOutcome::Ready(image),
                None => ThumbOutcome::Failed,
            },
            None => ThumbOutcome::Failed,
        };
        let _ = job.reply.send(outcome);
    }
}

fn load_or_generate_thumbnail(path: &Path, max_size: u32) -> Option<Vec<u8>> {
    let cache_file = thumbnail_cache_file(path, max_size)?;

    if let Some(bytes) = read_cached_png(&cache_file) {
        return Some(bytes);
    }

    let bytes = icons::generate_thumbnail_png(path, max_size)?;

    if let Some(parent) = cache_file.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let temp_file = cache_file.with_extension("tmp");
    if fs::write(&temp_file, &bytes).is_ok() {
        if fs::rename(&temp_file, &cache_file).is_err() {
            let _ = fs::remove_file(&temp_file);
        }
    }

    Some(bytes)
}

fn read_cached_png(path: &Path) -> Option<Vec<u8>> {
    let bytes = fs::read(path).ok()?;
    const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    if bytes.starts_with(PNG_SIGNATURE) {
        Some(bytes)
    } else {
        let _ = fs::remove_file(path);
        None
    }
}

fn thumbnail_cache_file(path: &Path, max_size: u32) -> Option<PathBuf> {
    let metadata = fs::metadata(path).ok()?;
    if !metadata.is_file() {
        return None;
    }
    let modified = metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    let len = metadata.len();

    let path_lower = path.to_string_lossy().to_lowercase();
    let mut hash: u64 = 14695981039346656037;
    for byte in path_lower
        .as_bytes()
        .iter()
        .chain(modified.to_le_bytes().iter())
        .chain(len.to_le_bytes().iter())
        .chain(max_size.to_le_bytes().iter())
    {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(1099511628211);
    }

    Some(thumbnail_cache_dir().join(format!("{:016x}.png", hash)))
}

fn thumbnail_cache_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.is_empty() {
            return PathBuf::from(local).join("RustExplorer").join("thumbnails");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("rustexplorer").join("thumbnails");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.is_empty() {
            return PathBuf::from(home)
                .join(".cache")
                .join("rustexplorer")
                .join("thumbnails");
        }
    }
    std::env::temp_dir().join("rustexplorer").join("thumbnails")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_and_caches_thumbnail_in_memory_path() {
        let path = std::env::temp_dir().join("finder_thumbs_test.png");
        let image = image::RgbaImage::from_pixel(320, 200, image::Rgba([10, 120, 220, 255]));
        image.save(&path).expect("save test image");

        let first = load_or_generate_thumbnail(&path, THUMBNAIL_SIZE).expect("first thumb");
        let second = load_or_generate_thumbnail(&path, THUMBNAIL_SIZE).expect("cached thumb");
        assert!(first.starts_with(&[0x89, b'P', b'N', b'G']));
        assert_eq!(first, second);

        let _ = fs::remove_file(&path);
    }
}
