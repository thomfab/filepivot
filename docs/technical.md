# FilePivot — Technical Reference

## Architecture

FilePivot is a single-binary Rust TUI application built on [ratatui](https://ratatui.rs) and [crossterm](https://github.com/crossterm-rs/crossterm). It is intentionally structured with no async runtime: scanning runs synchronously with a progress callback before the TUI starts, and the event loop is a blocking `event::read()` call.

```
main.rs          Entry point, event loop, key handlers, export logic
scanner.rs       Filesystem traversal, dimension extraction, size bucketing
app.rs           Application state, pivot computation, sort logic
ui.rs            Ratatui rendering (left panel, pivot table, popup)
```

## Data flow

```
1. scan_folder()          Walk tree with walkdir
                          Collect FileEntry for every file and directory
                          Accumulate direct-file sizes per directory
                          Post-process: assign_size_buckets() (log scale)

2. App::new()             Store Vec<FileEntry>, initialise empty pivot

3. User selects dims      App::toggle_dim() → recompute_pivot()
                          Groups files by key = [dim.value() for each selected dim]
                          Sorts groups by key (with optional sort_dim override)

4. Event loop             terminal.draw() → ui::draw()
                          event::read() → handle_key() / handle_popup_key()
```

## Key data structures

### `FileEntry` (scanner.rs)
Represents one file or folder after scanning.

| Field | Type | Notes |
|-------|------|-------|
| `path` | `PathBuf` | Absolute path |
| `extension` | `String` | Lowercase extension, `"folder"` for dirs, `"(none)"` if none |
| `size_bytes` | `u64` | Raw byte count; for folders = sum of direct files only |
| `size_bucket` | `String` | Assigned by `assign_size_buckets()` after full scan |
| `depth` | `usize` | 0 = direct child of root; dirs use `entry.depth()`, files use `entry.depth()-1` |
| `created` | `Option<(i32,u32,u32)>` | (year, month, day); `None` if OS doesn't support `created()` |
| `modified` | `Option<(i32,u32,u32)>` | (year, month, day) |
| `user` | `String` | Username from `/etc/passwd`; falls back to UID string |
| `group` | `String` | Group name from `/etc/group`; falls back to GID string |

### `App` (app.rs)
Central state struct, mutated by both the event handler and the renderer.

| Field | Purpose |
|-------|---------|
| `files` | All scanned `FileEntry` values |
| `selected[i]` | Whether `ALL_DIMS[i]` is active |
| `col_order` | Ordered list of selected dim indices (display order) |
| `pivot_rows` | Computed `Vec<PivotRow>` — recomputed on any dim change |
| `sort_dim` | `Option<usize>` — ALL_DIMS index of primary sort column |
| `sort_desc` | Direction of primary sort |
| `show_popup` | Whether the file list popup is open |
| `popup_cursor` | Highlighted file index in popup |
| `popup_scroll` | First visible item index in popup |
| `popup_visible_height` | Set by renderer; used by event handler for scroll math |
| `popup_confirm_delete` | Whether the `y/n` delete prompt is active |
| `popup_message` | Transient status message (export result, delete error) |

### `PivotRow` (app.rs)
One row in the pivot table.

```rust
pub struct PivotRow {
    pub values: Vec<String>,  // one value per selected dimension
    pub count:  usize,
    pub files:  Vec<PathBuf>,
}
```

## Pivot computation (`App::recompute_pivot`)

```
for each FileEntry:
    key = [dim.value(entry) for dim in col_order]
    groups[key].push(entry.path)

rows = groups.into_iter().map(|(key, paths)| PivotRow { values: key, count: paths.len(), files: paths })

sort rows:
    primary key  = values[sort_pos] (reversed if sort_desc)
    secondary    = values lexicographically (full Vec<String> comparison)
```

Complexity: O(n · d) where n = file count and d = selected dimension count.

## Size bucketing (logarithmic)

After the full scan:

1. Find `max_sz` across all entries.
2. Find `min_pos` = minimum of `max(1, size_bytes)` (avoids `log10(0)`).
3. `log_min = log10(min_pos)`, `log_max = log10(max_sz)`.
4. Step = `(log_max - log_min) / 10`.
5. For each entry: `idx = floor((log10(max(1, size)) - log_min) / step)`, clamped to `[0, 9]`.
6. Label format: `"NN: X.X KB - Y.Y MB"` (two-digit prefix ensures lexicographic = size order).

Zero-byte entries are treated as 1 byte for bucket assignment (go into bucket 01).

## User / group resolution

`/etc/passwd` and `/etc/group` are parsed once at scan start into `HashMap<u32, String>`. Column 0 is the name, column 2 is the numeric ID. Falls back to the raw ID string if lookup fails.

## Rendering

`ui::draw` is called every frame (after each keypress). It:
1. Renders the title bar with current focus indicator and entry count.
2. Renders the left panel as a `ratatui::List` with `ListState` for auto-scroll.
3. Renders the right panel as a `ratatui::Table` with `TableState` for row highlight.
4. If `show_popup`, renders a `Clear` + bordered block + `List` centred over the screen.
5. Updates `app.popup_visible_height` (used by the event handler for scroll math).

Column widths in the pivot table are `Percentage(85/n)` each, with the Count column taking the remainder.

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| `ratatui` | 0.28 | TUI framework |
| `crossterm` | 0.27 | Terminal backend / event input |
| `walkdir` | 2 | Recursive directory traversal |
| `chrono` | 0.4 | SystemTime → year/month/day conversion |
| `anyhow` | 1 | Error propagation in `main` |
