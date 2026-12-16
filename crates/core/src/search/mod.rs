use crate::FileIndex;
use nucleo_matcher::{Matcher, Config, pattern::{Pattern, CaseMatching, Normalization, AtomKind}, Utf32Str};

/// Advanced search engine with filtering and fuzzy matching.
pub struct SearchEngine {
    matcher: Matcher,
}

/// Search filters
#[derive(Default, Clone)]
pub struct SearchFilters {
    pub extensions: Vec<String>,
    pub min_size: Option<u64>,
    pub max_size: Option<u64>,
    pub file_type: Option<FileType>,
    pub modified_after: Option<i64>,
    pub modified_before: Option<i64>,
}

#[derive(Clone, Copy)]
pub enum FileType {
    File,
    Directory,
}

impl SearchEngine {
    pub fn new() -> Self {
        Self {
            matcher: Matcher::new(Config::DEFAULT),
        }
    }

    /// Perform fuzzy search with optional filters.
    pub fn search<'a>(
        &mut self,
        index: &'a FileIndex,
        query: &str,
        filters: &SearchFilters,
        limit: usize,
    ) -> Vec<&'a rustexplorer_common::FileEntry> {
        // First filter entries
        let filtered: Vec<&'a rustexplorer_common::FileEntry> = index
            .iter()
            .filter(|entry| self.matches_filters(entry, filters))
            .collect();

        // Then apply fuzzy matching
        let mut results: Vec<(&rustexplorer_common::FileEntry, u32)> = if query.is_empty() {
            filtered.into_iter().map(|entry| (entry, 0)).collect()
        } else {
            let pattern = Pattern::new(
                query,
                CaseMatching::Smart,
                Normalization::Smart,
                AtomKind::Fuzzy,
            );
            filtered
                .into_iter()
                .filter_map(|entry| {
                    let mut chars: Vec<char> = entry.name.chars().collect();
                    let haystack = Utf32Str::Unicode(&mut chars);
                    let score = pattern.score(haystack, &mut self.matcher);
                    score.map(|s| (entry, s))
                })
                .collect()
        };

        // Sort by score (higher is better), then by name
        results.sort_by(|a, b| {
            b.1.cmp(&a.1).then_with(|| {
                match (a.0.is_dir(), b.0.is_dir()) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.0.name.to_lowercase().cmp(&b.0.name.to_lowercase()),
                }
            })
        });

        results.truncate(limit);
        results.into_iter().map(|(entry, _)| entry).collect()
    }

    /// Search a specific slice of entries (for example, just the open directory).
    pub fn search_entries<'a>(
        &mut self,
        entries: &'a [rustexplorer_common::FileEntry],
        query: &str,
        filters: &SearchFilters,
        limit: usize,
    ) -> Vec<&'a rustexplorer_common::FileEntry> {
        let pattern = if query.is_empty() {
            None
        } else {
            Some(Pattern::new(
                query,
                CaseMatching::Smart,
                Normalization::Smart,
                AtomKind::Fuzzy,
            ))
        };

        let mut results: Vec<(&rustexplorer_common::FileEntry, u32)> = Vec::new();
        for entry in entries {
            if !self.matches_filters(entry, filters) {
                continue;
            }
            match &pattern {
                Some(pattern) => {
                    let mut chars: Vec<char> = entry.name.chars().collect();
                    let haystack = Utf32Str::Unicode(&mut chars);
                    if let Some(score) = pattern.score(haystack, &mut self.matcher) {
                        results.push((entry, score));
                    }
                }
                None => results.push((entry, 0)),
            }
        }

        results.sort_by(|a, b| {
            b.1.cmp(&a.1).then_with(|| {
                match (a.0.is_dir(), b.0.is_dir()) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.0.name.to_lowercase().cmp(&b.0.name.to_lowercase()),
                }
            })
        });

        results.truncate(limit);
        results.into_iter().map(|(entry, _)| entry).collect()
    }

    fn matches_filters(&self, entry: &rustexplorer_common::FileEntry, filters: &SearchFilters) -> bool {
        // Extension filter
        if !filters.extensions.is_empty() {
            if !filters.extensions.iter().any(|ext| {
                entry.extension.eq_ignore_ascii_case(ext)
            }) {
                return false;
            }
        }

        // Size filters
        if let Some(min) = filters.min_size {
            if entry.size < min {
                return false;
            }
        }
        if let Some(max) = filters.max_size {
            if entry.size > max {
                return false;
            }
        }

        // File type filter
        if let Some(file_type) = filters.file_type {
            match file_type {
                FileType::File => {
                    if entry.is_dir() {
                        return false;
                    }
                }
                FileType::Directory => {
                    if !entry.is_dir() {
                        return false;
                    }
                }
            }
        }

        // Modified time filters
        if let Some(after) = filters.modified_after {
            if entry.modified < after {
                return false;
            }
        }
        if let Some(before) = filters.modified_before {
            if entry.modified > before {
                return false;
            }
        }

        true
    }

    /// Parse a query string with filters.
    /// Format: "query ext:rs,ts size:>1mb type:file"
    pub fn parse_query(query: &str) -> (String, SearchFilters) {
        let mut filters = SearchFilters::default();
        let mut clean_query = String::new();

        for part in query.split_whitespace() {
            if part.starts_with("ext:") {
                let exts = part.trim_start_matches("ext:");
                filters.extensions = exts.split(',').map(|s| s.to_string()).collect();
            } else if part.starts_with("size:") {
                let size_str = part.trim_start_matches("size:");
                if let Some(size) = Self::parse_size(size_str) {
                    if size_str.starts_with('>') {
                        filters.min_size = Some(size);
                    } else if size_str.starts_with('<') {
                        filters.max_size = Some(size);
                    }
                }
            } else if part.starts_with("type:") {
                let type_str = part.trim_start_matches("type:");
                match type_str {
                    "file" | "f" => filters.file_type = Some(FileType::File),
                    "dir" | "directory" | "d" => filters.file_type = Some(FileType::Directory),
                    _ => {}
                }
            } else {
                if !clean_query.is_empty() {
                    clean_query.push(' ');
                }
                clean_query.push_str(part);
            }
        }

        (clean_query, filters)
    }

    fn parse_size(size_str: &str) -> Option<u64> {
        let size_str = size_str.trim_start_matches(|c| c == '>' || c == '<');
        
        let (num_str, multiplier) = if size_str.ends_with("gb") {
            (&size_str[..size_str.len()-2], 1024 * 1024 * 1024)
        } else if size_str.ends_with("mb") {
            (&size_str[..size_str.len()-2], 1024 * 1024)
        } else if size_str.ends_with("kb") {
            (&size_str[..size_str.len()-2], 1024)
        } else if size_str.ends_with('b') {
            (&size_str[..size_str.len()-1], 1)
        } else {
            (size_str, 1)
        };

        num_str.parse::<u64>().ok().map(|n| n * multiplier)
    }
}

impl Default for SearchEngine {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustexplorer_common::{EntryKind, FileEntry};

    #[test]
    fn search_entries_matches_file_name_with_spaces() {
        let entries = vec![
            FileEntry::new(1, "SILENT HILL 2.url", "C:\\Desktop\\SILENT HILL 2.url", None, EntryKind::File, 100, 0, 0, "url", 0),
            FileEntry::new(2, "other.txt", "C:\\Desktop\\other.txt", None, EntryKind::File, 100, 0, 0, "txt", 0),
        ];
        let mut engine = SearchEngine::new();
        let (query, filters) = SearchEngine::parse_query("SILENT HILL 2.url");
        let results = engine.search_entries(&entries, &query, &filters, 10);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name, "SILENT HILL 2.url");
    }
}
