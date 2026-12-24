//! Thread-safe progress state shared between background tasks and the UI.
//! `percent == None` means indeterminate (animated progress bar).

use std::sync::atomic::{AtomicU32, Ordering};

pub struct TaskProgress {
    value: AtomicU32,
}

impl TaskProgress {
    const INDETERMINATE: u32 = u32::MAX;

    pub fn new() -> Self {
        Self {
            value: AtomicU32::new(Self::INDETERMINATE),
        }
    }

    pub fn indeterminate(&self) {
        self.value.store(Self::INDETERMINATE, Ordering::Relaxed);
    }

    pub fn set_percent(&self, fraction: f32) {
        let scaled = (fraction.clamp(0.0, 1.0) * 1000.0).round() as u32;
        self.value.store(scaled.min(1000), Ordering::Relaxed);
    }

    pub fn percent(&self) -> Option<f32> {
        let value = self.value.load(Ordering::Relaxed);
        if value == Self::INDETERMINATE {
            None
        } else {
            Some(value as f32 / 1000.0)
        }
    }
}

impl Default for TaskProgress {
    fn default() -> Self {
        Self::new()
    }
}
