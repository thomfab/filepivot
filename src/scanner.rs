use std::collections::HashMap;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use chrono::{DateTime, Datelike, Local};
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub extension: String,
    pub size_bytes: u64,
    pub size_bucket: String,
    pub depth: usize,
    pub created: Option<(i32, u32, u32)>,
    pub modified: Option<(i32, u32, u32)>,
    pub user: String,
    pub group: String,
}

pub fn scan_folder<F: FnMut(usize)>(root: &Path, mut on_progress: F) -> Vec<FileEntry> {
    let uid_map = load_uid_map();
    let gid_map = load_gid_map();

    let mut results: Vec<FileEntry> = Vec::new();
    let mut dir_direct_sizes: HashMap<PathBuf, u64> = HashMap::new();
    let mut dir_entries: Vec<(PathBuf, std::fs::Metadata, usize)> = Vec::new();
    let mut count = 0usize;

    for entry in WalkDir::new(root).into_iter().filter_map(|e| e.ok()) {
        count += 1;
        if count % 50 == 0 {
            on_progress(count);
        }

        let path = entry.path().to_owned();
        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        if entry.file_type().is_file() {
            if let Some(parent) = path.parent() {
                *dir_direct_sizes.entry(parent.to_owned()).or_insert(0) += metadata.len();
            }
            results.push(FileEntry {
                extension: path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|s| s.to_lowercase())
                    .unwrap_or_else(|| "(none)".to_string()),
                size_bytes: metadata.len(),
                size_bucket: String::new(),
                depth: entry.depth().saturating_sub(1),
                created: to_ymd(metadata.created()),
                modified: to_ymd(metadata.modified()),
                user: resolve(metadata.uid(), &uid_map),
                group: resolve(metadata.gid(), &gid_map),
                path,
            });
        } else if entry.file_type().is_dir() {
            dir_entries.push((path, metadata, entry.depth()));
        }
    }

    on_progress(count);

    for (path, metadata, depth) in dir_entries {
        let direct_size = dir_direct_sizes.get(&path).copied().unwrap_or(0);
        results.push(FileEntry {
            extension: "folder".to_string(),
            size_bytes: direct_size,
            size_bucket: String::new(),
            depth,
            created: to_ymd(metadata.created()),
            modified: to_ymd(metadata.modified()),
            user: resolve(metadata.uid(), &uid_map),
            group: resolve(metadata.gid(), &gid_map),
            path,
        });
    }

    assign_size_buckets(&mut results);
    results
}

fn assign_size_buckets(entries: &mut Vec<FileEntry>) {
    if entries.is_empty() {
        return;
    }
    let max_sz = entries.iter().map(|e| e.size_bytes).max().unwrap_or(0);
    if max_sz == 0 {
        for e in entries.iter_mut() {
            e.size_bucket = "01: 0 B".to_string();
        }
        return;
    }

    // Use max(1, size) so 0-byte entries don't break log10.
    let min_pos = entries.iter().map(|e| e.size_bytes.max(1)).min().unwrap_or(1);
    let log_min = (min_pos as f64).log10();
    let log_max = (max_sz as f64).log10();
    let labels = make_log_bucket_labels(log_min, log_max);
    let log_range = log_max - log_min;

    for e in entries.iter_mut() {
        let idx = if log_range <= 0.0 {
            0
        } else {
            let log_sz = (e.size_bytes.max(1) as f64).log10();
            let raw = ((log_sz - log_min) / (log_range / 10.0)).floor();
            if raw < 0.0 { 0 } else { (raw as usize).min(9) }
        };
        e.size_bucket = labels[idx].clone();
    }
}

fn make_log_bucket_labels(log_min: f64, log_max: f64) -> Vec<String> {
    if log_max <= log_min {
        let lbl = format!("01: {}", fmt_bytes(10f64.powf(log_min) as u64));
        return vec![lbl; 10];
    }
    let step = (log_max - log_min) / 10.0;
    (0..10)
        .map(|i| {
            let lo = 10f64.powf(log_min + i as f64 * step) as u64;
            if i == 9 {
                format!("{:02}: {}+", i + 1, fmt_bytes(lo))
            } else {
                let hi = 10f64.powf(log_min + (i + 1) as f64 * step) as u64;
                format!("{:02}: {} - {}", i + 1, fmt_bytes(lo), fmt_bytes(hi))
            }
        })
        .collect()
}

pub fn fmt_bytes(b: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    let f = b as f64;
    if f < KB {
        format!("{} B", b)
    } else if f < MB {
        format!("{:.1} KB", f / KB)
    } else if f < GB {
        format!("{:.1} MB", f / MB)
    } else {
        format!("{:.1} GB", f / GB)
    }
}

fn to_ymd(t: std::io::Result<std::time::SystemTime>) -> Option<(i32, u32, u32)> {
    t.ok().map(|t| {
        let dt: DateTime<Local> = t.into();
        (dt.year(), dt.month(), dt.day())
    })
}

fn resolve(id: u32, map: &HashMap<u32, String>) -> String {
    map.get(&id).cloned().unwrap_or_else(|| id.to_string())
}

fn load_uid_map() -> HashMap<u32, String> {
    parse_id_file("/etc/passwd", 0, 2)
}

fn load_gid_map() -> HashMap<u32, String> {
    parse_id_file("/etc/group", 0, 2)
}

fn parse_id_file(path: &str, name_col: usize, id_col: usize) -> HashMap<u32, String> {
    let mut map = HashMap::new();
    if let Ok(content) = std::fs::read_to_string(path) {
        for line in content.lines() {
            if line.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split(':').collect();
            if let (Some(&name), Some(id_str)) = (cols.get(name_col), cols.get(id_col)) {
                if let Ok(id) = id_str.parse::<u32>() {
                    map.insert(id, name.to_string());
                }
            }
        }
    }
    map
}
