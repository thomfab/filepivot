use std::collections::HashMap;
use std::path::PathBuf;

use crate::scanner::FileEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dim {
    Extension,
    SizeBucket,
    Depth,
    User,
    Group,
    CreatedYear,
    CreatedMonth,
    CreatedDay,
    ModifiedYear,
    ModifiedMonth,
    ModifiedDay,
}

pub const ALL_DIMS: &[Dim] = &[
    Dim::Extension,
    Dim::SizeBucket,
    Dim::Depth,
    Dim::User,
    Dim::Group,
    Dim::CreatedYear,
    Dim::CreatedMonth,
    Dim::CreatedDay,
    Dim::ModifiedYear,
    Dim::ModifiedMonth,
    Dim::ModifiedDay,
];

impl Dim {
    pub fn label(self) -> &'static str {
        match self {
            Dim::Extension => "Extension",
            Dim::SizeBucket => "Size",
            Dim::Depth => "Depth",
            Dim::User => "User",
            Dim::Group => "Group",
            Dim::CreatedYear => "Created Year",
            Dim::CreatedMonth => "Created Month",
            Dim::CreatedDay => "Created Day",
            Dim::ModifiedYear => "Modified Year",
            Dim::ModifiedMonth => "Modified Month",
            Dim::ModifiedDay => "Modified Day",
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Dim::Extension => "ext",
            Dim::SizeBucket => "size",
            Dim::Depth => "depth",
            Dim::User => "user",
            Dim::Group => "grp",
            Dim::CreatedYear => "cy",
            Dim::CreatedMonth => "cm",
            Dim::CreatedDay => "cd",
            Dim::ModifiedYear => "my",
            Dim::ModifiedMonth => "mm",
            Dim::ModifiedDay => "md",
        }
    }

    pub fn value(self, f: &FileEntry) -> String {
        match self {
            Dim::Extension => f.extension.clone(),
            Dim::SizeBucket => f.size_bucket.clone(),
            Dim::Depth => f.depth.to_string(),
            Dim::User => f.user.clone(),
            Dim::Group => f.group.clone(),
            Dim::CreatedYear => f
                .created
                .map(|(y, _, _)| y.to_string())
                .unwrap_or_else(|| "N/A".to_string()),
            Dim::CreatedMonth => f
                .created
                .map(|(_, m, _)| format!("{:02}", m))
                .unwrap_or_else(|| "N/A".to_string()),
            Dim::CreatedDay => f
                .created
                .map(|(_, _, d)| format!("{:02}", d))
                .unwrap_or_else(|| "N/A".to_string()),
            Dim::ModifiedYear => f
                .modified
                .map(|(y, _, _)| y.to_string())
                .unwrap_or_else(|| "N/A".to_string()),
            Dim::ModifiedMonth => f
                .modified
                .map(|(_, m, _)| format!("{:02}", m))
                .unwrap_or_else(|| "N/A".to_string()),
            Dim::ModifiedDay => f
                .modified
                .map(|(_, _, d)| format!("{:02}", d))
                .unwrap_or_else(|| "N/A".to_string()),
        }
    }
}

pub struct PivotRow {
    pub values: Vec<String>,
    pub count: usize,
    pub files: Vec<PathBuf>,
}

pub enum Focus {
    Left,
    Right,
}

pub struct App {
    pub files: Vec<FileEntry>,
    pub selected: Vec<bool>,
    pub col_order: Vec<usize>,

    pub focus: Focus,
    pub left_cursor: usize,

    pub pivot_rows: Vec<PivotRow>,
    pub right_row: usize,
    pub right_col: usize,

    // Sort state: sort_dim is an index into ALL_DIMS
    pub sort_dim: Option<usize>,
    pub sort_desc: bool,

    // Popup state
    pub show_popup: bool,
    pub popup_cursor: usize,
    pub popup_scroll: usize,
    pub popup_visible_height: usize,
    pub popup_confirm_delete: bool,
    pub popup_message: Option<String>,

    pub should_quit: bool,
}

impl App {
    pub fn new(files: Vec<FileEntry>) -> Self {
        Self {
            files,
            selected: vec![false; ALL_DIMS.len()],
            col_order: vec![],
            focus: Focus::Left,
            left_cursor: 0,
            pivot_rows: vec![],
            right_row: 0,
            right_col: 0,
            sort_dim: None,
            sort_desc: false,
            show_popup: false,
            popup_cursor: 0,
            popup_scroll: 0,
            popup_visible_height: 0,
            popup_confirm_delete: false,
            popup_message: None,
            should_quit: false,
        }
    }

    pub fn recompute_pivot(&mut self) {
        if self.col_order.is_empty() {
            self.pivot_rows = vec![];
            return;
        }

        let dims: Vec<Dim> = self.col_order.iter().map(|&i| ALL_DIMS[i]).collect();
        let mut groups: HashMap<Vec<String>, Vec<PathBuf>> = HashMap::new();

        for file in &self.files {
            let key: Vec<String> = dims.iter().map(|d| d.value(file)).collect();
            groups.entry(key).or_default().push(file.path.clone());
        }

        let mut rows: Vec<PivotRow> = groups
            .into_iter()
            .map(|(values, files)| PivotRow {
                count: files.len(),
                values,
                files,
            })
            .collect();

        // Determine the sort column position within the row's values vec
        let sort_pos = self.sort_dim.and_then(|d| self.col_order.iter().position(|&i| i == d));

        rows.sort_by(|a, b| {
            if let Some(pos) = sort_pos {
                let cmp = a.values[pos].cmp(&b.values[pos]);
                let cmp = if self.sort_desc { cmp.reverse() } else { cmp };
                if cmp != std::cmp::Ordering::Equal {
                    return cmp;
                }
            }
            a.values.cmp(&b.values)
        });

        self.pivot_rows = rows;

        if !self.pivot_rows.is_empty() && self.right_row >= self.pivot_rows.len() {
            self.right_row = self.pivot_rows.len() - 1;
        }
        if !self.col_order.is_empty() && self.right_col >= self.col_order.len() {
            self.right_col = self.col_order.len().saturating_sub(1);
        }
    }

    pub fn toggle_dim(&mut self, idx: usize) {
        if self.selected[idx] {
            self.selected[idx] = false;
            self.col_order.retain(|&i| i != idx);
            if self.sort_dim == Some(idx) {
                self.sort_dim = None;
                self.sort_desc = false;
            }
        } else {
            self.selected[idx] = true;
            self.col_order.push(idx);
        }
        self.recompute_pivot();
    }

    pub fn toggle_sort(&mut self) {
        if self.col_order.is_empty() {
            return;
        }
        let dim_idx = self.col_order[self.right_col];
        if self.sort_dim == Some(dim_idx) {
            self.sort_desc = !self.sort_desc;
        } else {
            self.sort_dim = Some(dim_idx);
            self.sort_desc = false;
        }
        self.recompute_pivot();
    }

    pub fn move_col_left(&mut self) {
        if self.right_col > 0 && self.col_order.len() > 1 {
            self.col_order.swap(self.right_col - 1, self.right_col);
            self.right_col -= 1;
            self.recompute_pivot();
        }
    }

    pub fn move_col_right(&mut self) {
        if self.right_col + 1 < self.col_order.len() {
            self.col_order.swap(self.right_col, self.right_col + 1);
            self.right_col += 1;
            self.recompute_pivot();
        }
    }

    pub fn popup_files_len(&self) -> usize {
        self.pivot_rows
            .get(self.right_row)
            .map(|r| r.files.len())
            .unwrap_or(0)
    }

    pub fn popup_move_up(&mut self) {
        if self.popup_cursor > 0 {
            self.popup_cursor -= 1;
            if self.popup_cursor < self.popup_scroll {
                self.popup_scroll = self.popup_cursor;
            }
        }
    }

    pub fn popup_move_down(&mut self) {
        let max = self.popup_files_len().saturating_sub(1);
        if self.popup_cursor < max {
            self.popup_cursor += 1;
            if self.popup_visible_height > 0 {
                let bottom = self.popup_scroll + self.popup_visible_height;
                if self.popup_cursor >= bottom {
                    self.popup_scroll = self.popup_cursor - self.popup_visible_height + 1;
                }
            }
        }
    }
}
