# FilePivot

A terminal UI pivot-table explorer for your filesystem. Scan any folder and interactively slice and dice files and directories by extension, size, depth, owner, and dates — all without leaving the terminal.

PS: actively vibe coded with Claude Code.

## What it does

FilePivot scans a directory tree and lets you pivot the results across up to 11 dimensions:

| Dimension | Description |
|-----------|-------------|
| Extension | File extension (`rs`, `jpg`, `folder`, …) |
| Size | Logarithmic size bucket (10 auto-computed bands) |
| Depth | Subfolder nesting level (0 = root) |
| User / Group | Owner name resolved from `/etc/passwd` and `/etc/group` |
| Created Year / Month / Day | Creation date components |
| Modified Year / Month / Day | Last-modified date components |

Folders appear as entries with extension `folder` and size equal to their **direct** files only (subdirectories excluded).

## Quick start

```bash
cargo build --release
./target/release/filepivot /path/to/folder
```

## Keyboard reference

| Key | Context | Action |
|-----|---------|--------|
| `Tab` | anywhere | Switch focus between Dimensions and Pivot Table |
| `↑ ↓` | Dimensions | Navigate list |
| `Space` | Dimensions | Toggle dimension on/off |
| `→` | Dimensions | Jump to Pivot Table |
| `↑ ↓` | Pivot Table | Navigate rows |
| `← →` | Pivot Table | Navigate columns |
| `Shift+← →` | Pivot Table | Reorder columns |
| `s` | Pivot Table | Toggle sort ▲/▼ on focused column |
| `Space` | Pivot Table | Open file list for selected row |
| `↑ ↓` | File list | Navigate files |
| `d` | File list | Delete selected file/folder (with confirmation) |
| `x` | File list | Export file list to `.txt` in launch directory |
| `Esc` / `q` | File list | Close |
| `q` / `Esc` | anywhere | Quit |

## Build from source

Requires Rust stable ≥ 1.85.

```bash
git clone <repo-url>
cd filepivot
cargo build --release
```

## Screenshots

**Start screen** — scan in progress and empty pivot table:

![Start screen](docs/Start%20screen.png)

**Dimensions populated** — pivot table with selected dimensions:

![Dimensions populated](docs/Dimensions%20populated.png)

## Documentation

- [User guide](docs/user-guide.md)
- [Technical reference](docs/technical.md)

