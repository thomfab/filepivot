# FilePivot — User Guide

## Overview

FilePivot is a terminal application that scans a directory tree and presents the results as an interactive pivot table. You choose which file attributes (dimensions) appear as columns, navigate the aggregated rows, and drill down into the individual files behind any combination of values.

## Starting the app

```bash
filepivot <folder>
```

The app scans the folder recursively before opening. A live counter shows progress. Both **files** and **folders** appear as entries; folders use extension `folder` and their size reflects only their direct files (not sub-folders).

## Layout

```
┌─ Dimensions ──────┐┌─ Pivot Table ─────────────────────────────┐
│ [ ] Extension     ││  Extension │ Size        │ Count           │
│ [x] Size          ││  jpg       │ 07: 2.6 MB… │    412          │
│ [ ] Depth         ││  raw       │ 08: 9.6 MB… │    189          │
│ [x] User          ││  …                                         │
│ …                 ││  TOTAL                   │    601          │
└───────────────────┘└────────────────────────────────────────────┘
 Tab: switch  Space: select/files  s: sort  Shift+←→: reorder  q: quit
```

- **Left panel** — all available dimensions. `[x]` = currently selected.
- **Right panel** — pivot table. Each row is a unique combination of the selected dimension values. The last row is always the grand total.
- **Yellow border** — indicates which panel has focus.

## Navigating dimensions (left panel)

| Key | Action |
|-----|--------|
| `↑ ↓` | Move cursor |
| `Space` | Toggle dimension on / off |
| `→` or `Tab` | Switch focus to pivot table |

Dimensions are added to the pivot table in the order you select them.

## Navigating the pivot table (right panel)

| Key | Action |
|-----|--------|
| `↑ ↓` | Move between rows |
| `← →` | Move between columns; `←` at column 0 returns to left panel |
| `Shift+←` | Move focused column one position left |
| `Shift+→` | Move focused column one position right |
| `s` | Toggle sort on focused column (▲ ascending → ▼ descending → next press resets to ▲) |
| `Space` | Open file list for the selected row |
| `Tab` | Switch focus back to left panel |

The sort indicator (▲/▼) appears in both the column header and the left panel next to the dimension name.

## Size buckets

Sizes are bucketed on a **logarithmic scale**: the range from the smallest to the largest entry is divided into 10 equal bands in log space. Labels are prefixed `01`–`10` so they sort correctly. Example for a photo library:

```
01: 1 B - 3.7 KB      (config, tiny thumbnails)
02: 3.7 KB - 14 KB    (small thumbnails)
…
07: 2.6 MB - 9.6 MB   (full-size JPEGs)
08: 9.6 MB - 36 MB    (RAW files)
09: 36 MB - 133 MB    (short videos)
10: 133 MB+           (long videos)
```

## File list popup

Press `Space` on any pivot row to open the list of matching files and folders.

| Key | Action |
|-----|--------|
| `↑ ↓` | Navigate the list (cursor highlighted in blue) |
| `d` | **Delete** the selected entry. A red confirmation bar appears — press `y` to confirm, any other key to cancel. Folders are deleted recursively. The pivot table updates immediately. |
| `x` | **Export** the full list to a `.txt` file in the directory from which the app was launched. The filename encodes the row's dimension values: `ext-jpg_size-07.txt`. A confirmation message appears at the bottom. Press any key to dismiss. |
| `Esc` / `q` | Close the popup |

## Quitting

Press `q` or `Esc` from the main view to exit.
