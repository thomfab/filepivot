use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    widgets::{Block, Borders, Cell, Clear, List, ListItem, ListState, Paragraph, Row, Table, TableState},
};

use crate::app::{App, ALL_DIMS, Focus};

pub fn draw(frame: &mut Frame, app: &mut App) {
    let area = frame.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    let title = Paragraph::new(format!(
        " FilePivot v{}  {}  {} entries", env!("CARGO_PKG_VERSION"),
        if matches!(app.focus, Focus::Left) {
            "[Dimensions]  Pivot Table "
        } else {
            " Dimensions  [Pivot Table]"
        },
        app.files.len()
    ))
    .style(
        Style::default()
            .bg(Color::Blue)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    );
    frame.render_widget(title, chunks[0]);

    let content = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(28), Constraint::Percentage(72)])
        .split(chunks[1]);

    draw_left(frame, app, content[0]);
    draw_right(frame, app, content[1]);

    let help = Paragraph::new(
        " Tab: switch  Space: select/files  s: sort  Shift+\u{2190}\u{2192}: reorder  q: quit",
    )
    .style(Style::default().bg(Color::DarkGray).fg(Color::White));
    frame.render_widget(help, chunks[2]);

    if app.show_popup {
        draw_popup(frame, app, area);
    }
}

fn draw_left(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = matches!(app.focus, Focus::Left);
    let border_style = if is_focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::Gray)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Dimensions ")
        .border_style(border_style);

    let items: Vec<ListItem> = ALL_DIMS
        .iter()
        .enumerate()
        .map(|(i, dim)| {
            let check = if app.selected[i] { "[x]" } else { "[ ]" };
            let sort_mark = if app.sort_dim == Some(i) {
                if app.sort_desc { " \u{25bc}" } else { " \u{25b2}" }
            } else {
                ""
            };
            let style = if app.selected[i] {
                Style::default().fg(Color::Green)
            } else {
                Style::default()
            };
            ListItem::new(format!("{} {}{}", check, dim.label(), sort_mark)).style(style)
        })
        .collect();

    let highlight_style = if is_focused {
        Style::default()
            .bg(Color::Blue)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().bg(Color::DarkGray)
    };

    let list = List::new(items)
        .block(block)
        .highlight_style(highlight_style);

    let mut state = ListState::default();
    state.select(Some(app.left_cursor));
    frame.render_stateful_widget(list, area, &mut state);
}

fn draw_right(frame: &mut Frame, app: &App, area: Rect) {
    let is_focused = matches!(app.focus, Focus::Right);
    let border_style = if is_focused {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::Gray)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .title(" Pivot Table ")
        .border_style(border_style);

    if app.col_order.is_empty() {
        let msg = Paragraph::new("\n  Select dimensions from the left panel with Space")
            .block(block)
            .style(Style::default().fg(Color::DarkGray));
        frame.render_widget(msg, area);
        return;
    }

    let n_dims = app.col_order.len();
    let n_cols = n_dims + 1;

    let header_cells: Vec<Cell> = app
        .col_order
        .iter()
        .enumerate()
        .map(|(col_idx, &dim_idx)| {
            let dim = ALL_DIMS[dim_idx];
            let sort_marker = if app.sort_dim == Some(dim_idx) {
                if app.sort_desc { " \u{25bc}" } else { " \u{25b2}" }
            } else {
                ""
            };
            let label = format!("{}{}", dim.label(), sort_marker);
            if is_focused && col_idx == app.right_col {
                Cell::from(label).style(
                    Style::default()
                        .bg(Color::Cyan)
                        .fg(Color::Black)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Cell::from(label).style(Style::default().add_modifier(Modifier::BOLD))
            }
        })
        .chain(std::iter::once(
            Cell::from("Count").style(Style::default().add_modifier(Modifier::BOLD)),
        ))
        .collect();
    let header = Row::new(header_cells).style(Style::default().bg(Color::DarkGray));

    let total_count: usize = app.pivot_rows.iter().map(|r| r.count).sum();

    let data_rows: Vec<Row> = app
        .pivot_rows
        .iter()
        .enumerate()
        .map(|(row_idx, row)| {
            let is_sel = is_focused && row_idx == app.right_row;
            let cells: Vec<Cell> = row
                .values
                .iter()
                .enumerate()
                .map(|(col_idx, val)| {
                    let style = if is_sel && col_idx == app.right_col {
                        Style::default().bg(Color::Blue).fg(Color::White)
                    } else if is_sel {
                        Style::default()
                            .bg(Color::Rgb(40, 40, 80))
                            .fg(Color::White)
                    } else {
                        Style::default()
                    };
                    Cell::from(val.as_str()).style(style)
                })
                .chain(std::iter::once({
                    let style = if is_sel {
                        Style::default()
                            .bg(Color::Rgb(40, 40, 80))
                            .fg(Color::Cyan)
                    } else {
                        Style::default().fg(Color::Cyan)
                    };
                    Cell::from(row.count.to_string()).style(style)
                }))
                .collect();
            Row::new(cells)
        })
        .collect();

    let total_cells: Vec<Cell> = (0..n_dims)
        .map(|i| {
            if i == 0 {
                Cell::from("TOTAL").style(Style::default().add_modifier(Modifier::BOLD))
            } else {
                Cell::from("")
            }
        })
        .chain(std::iter::once(
            Cell::from(total_count.to_string()).style(
                Style::default()
                    .add_modifier(Modifier::BOLD)
                    .fg(Color::Yellow),
            ),
        ))
        .collect();
    let total_row = Row::new(total_cells).style(Style::default().bg(Color::Rgb(30, 30, 30)));

    let mut all_rows: Vec<Row> = data_rows;
    all_rows.push(total_row);

    let dim_pct = 85u16 / n_dims as u16;
    let count_pct = 100u16 - dim_pct * n_dims as u16;
    let widths: Vec<Constraint> = (0..n_cols)
        .map(|i| {
            if i == n_cols - 1 {
                Constraint::Percentage(count_pct)
            } else {
                Constraint::Percentage(dim_pct)
            }
        })
        .collect();

    let table = Table::new(all_rows, widths).header(header).block(block);

    let mut state = TableState::default();
    if !app.pivot_rows.is_empty() && is_focused {
        state.select(Some(app.right_row));
    }
    frame.render_stateful_widget(table, area, &mut state);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

pub fn draw_popup(frame: &mut Frame, app: &mut App, area: Rect) {
    if app.pivot_rows.is_empty() {
        return;
    }
    let row = &app.pivot_rows[app.right_row];
    let popup_area = centered_rect(75, 65, area);

    frame.render_widget(Clear, popup_area);

    let title = format!(" Files / Folders ({}) ", row.count);
    let block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .border_style(Style::default().fg(Color::Yellow));

    let inner = block.inner(popup_area);
    frame.render_widget(block, popup_area);

    // Reserve bottom line for hint/message
    let list_height = inner.height.saturating_sub(1) as usize;
    app.popup_visible_height = list_height;

    let scroll = app.popup_scroll;
    let cursor = app.popup_cursor;

    let items: Vec<ListItem> = row
        .files
        .iter()
        .enumerate()
        .skip(scroll)
        .take(list_height)
        .map(|(abs_idx, p)| {
            let path_str = p.to_string_lossy().to_string();
            if abs_idx == cursor {
                ListItem::new(path_str)
                    .style(Style::default().bg(Color::Blue).fg(Color::White))
            } else {
                ListItem::new(path_str)
            }
        })
        .collect();

    let list_area = Rect {
        x: inner.x,
        y: inner.y,
        width: inner.width,
        height: list_height as u16,
    };
    frame.render_widget(List::new(items), list_area);

    // Bottom bar: confirm / message / hint
    let bottom_y = inner.y + inner.height.saturating_sub(1);
    let bottom_area = Rect {
        x: inner.x,
        y: bottom_y,
        width: inner.width,
        height: 1,
    };

    if app.popup_confirm_delete {
        let cur_path = row.files.get(cursor).map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        let label = format!(" Delete \"{}\"? y=yes  n/Esc=cancel ", cur_path);
        frame.render_widget(
            Paragraph::new(label).style(Style::default().bg(Color::Red).fg(Color::White)),
            bottom_area,
        );
    } else if let Some(msg) = &app.popup_message {
        frame.render_widget(
            Paragraph::new(format!(" {} ", msg))
                .style(Style::default().bg(Color::DarkGray).fg(Color::White)),
            bottom_area,
        );
    } else {
        // Normal hint
        let hint = " \u{2191}\u{2193}: navigate  d: delete  x: export  Esc: close";
        let scroll_info = if row.files.len() > list_height {
            format!(
                " {}-{}/{} ",
                scroll + 1,
                (scroll + list_height).min(row.files.len()),
                row.files.len()
            )
        } else {
            String::new()
        };
        let hint_width = inner.width.saturating_sub(scroll_info.len() as u16);
        let hint_area = Rect { width: hint_width, ..bottom_area };
        let scroll_area = Rect {
            x: inner.x + hint_width,
            width: scroll_info.len() as u16,
            ..bottom_area
        };
        frame.render_widget(
            Paragraph::new(hint).style(Style::default().fg(Color::DarkGray)),
            hint_area,
        );
        if !scroll_info.is_empty() {
            frame.render_widget(
                Paragraph::new(scroll_info).style(Style::default().fg(Color::DarkGray)),
                scroll_area,
            );
        }
    }
}
