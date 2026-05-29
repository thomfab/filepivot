use std::io::{self, Write};
use std::path::PathBuf;

use anyhow::Result;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

mod app;
mod scanner;
mod ui;

use app::{App, ALL_DIMS, Focus};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <folder>", args[0]);
        std::process::exit(1);
    }

    let folder = PathBuf::from(&args[1]);
    if !folder.is_dir() {
        eprintln!("Error: '{}' is not a directory", folder.display());
        std::process::exit(1);
    }

    eprintln!("Scanning {}...", folder.display());
    let files = scanner::scan_folder(&folder, |n| {
        eprint!("\r  {} items scanned...   ", n);
        io::stderr().flush().ok();
    });
    eprintln!("\r  Done — {} entries found.          ", files.len());

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new(files);
    let result = run_app(&mut terminal, &mut app);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {e}");
    }

    Ok(())
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<()> {
    loop {
        terminal.draw(|f| ui::draw(f, app))?;

        if let Event::Key(key) = event::read()? {
            if app.show_popup {
                handle_popup_key(app, key);
            } else {
                handle_key(app, key);
            }
        }

        if app.should_quit {
            break;
        }
    }
    Ok(())
}

fn handle_popup_key(app: &mut App, key: crossterm::event::KeyEvent) {
    // Dismiss message on any key press first
    if app.popup_message.is_some() {
        app.popup_message = None;
        return;
    }

    if app.popup_confirm_delete {
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') => {
                do_delete(app);
            }
            _ => {
                app.popup_confirm_delete = false;
            }
        }
        return;
    }

    match key.code {
        KeyCode::Esc | KeyCode::Char('q') => {
            app.show_popup = false;
            app.popup_scroll = 0;
            app.popup_cursor = 0;
            app.popup_confirm_delete = false;
            app.popup_message = None;
        }
        KeyCode::Up => app.popup_move_up(),
        KeyCode::Down => app.popup_move_down(),
        KeyCode::Char('d') => {
            if app.popup_files_len() > 0 {
                app.popup_confirm_delete = true;
            }
        }
        KeyCode::Char('x') => {
            match export_file_list(app) {
                Ok(path) => {
                    app.popup_message = Some(format!("Exported to {}", path.display()));
                }
                Err(e) => {
                    app.popup_message = Some(format!("Export error: {}", e));
                }
            }
        }
        _ => {}
    }
}

fn do_delete(app: &mut App) {
    app.popup_confirm_delete = false;

    let path = match app
        .pivot_rows
        .get(app.right_row)
        .and_then(|r| r.files.get(app.popup_cursor))
        .cloned()
    {
        Some(p) => p,
        None => return,
    };

    let result = if path.is_dir() {
        std::fs::remove_dir_all(&path)
    } else {
        std::fs::remove_file(&path)
    };

    match result {
        Ok(()) => {
            app.files.retain(|f| f.path != path);
            app.recompute_pivot();

            if app.pivot_rows.is_empty() {
                app.show_popup = false;
            } else {
                let len = app.popup_files_len();
                if app.popup_cursor >= len {
                    app.popup_cursor = len.saturating_sub(1);
                }
                if app.popup_scroll > app.popup_cursor {
                    app.popup_scroll = app.popup_cursor;
                }
                app.popup_message = Some(format!("Deleted {}", path.display()));
            }
        }
        Err(e) => {
            app.popup_message = Some(format!("Delete failed: {}", e));
        }
    }
}

fn export_file_list(app: &App) -> Result<PathBuf, std::io::Error> {
    let row = match app.pivot_rows.get(app.right_row) {
        Some(r) => r,
        None => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "no pivot row",
            ))
        }
    };

    let name_parts: Vec<String> = app
        .col_order
        .iter()
        .enumerate()
        .map(|(i, &dim_idx)| {
            let short = ALL_DIMS[dim_idx].short_label();
            let val = sanitize_filename(&row.values[i]);
            format!("{}-{}", short, val)
        })
        .collect();

    let filename = format!("{}.txt", name_parts.join("_"));
    let dest = std::env::current_dir()?.join(&filename);

    let content: String = row
        .files
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("\n");

    std::fs::write(&dest, content)?;
    Ok(dest)
}

fn sanitize_filename(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' | 'A'..='Z' | '0'..='9' | '.' | '-' | '_' => c,
            _ => '_',
        })
        .collect()
}

fn handle_key(app: &mut App, key: crossterm::event::KeyEvent) {
    let shift = key.modifiers.contains(KeyModifiers::SHIFT);

    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => {
            app.should_quit = true;
        }
        KeyCode::Tab => {
            app.focus = match app.focus {
                Focus::Left => Focus::Right,
                Focus::Right => Focus::Left,
            };
        }
        KeyCode::Up => match app.focus {
            Focus::Left => {
                if app.left_cursor > 0 {
                    app.left_cursor -= 1;
                }
            }
            Focus::Right => {
                if app.right_row > 0 {
                    app.right_row -= 1;
                }
            }
        },
        KeyCode::Down => match app.focus {
            Focus::Left => {
                if app.left_cursor + 1 < ALL_DIMS.len() {
                    app.left_cursor += 1;
                }
            }
            Focus::Right => {
                if app.right_row + 1 < app.pivot_rows.len() {
                    app.right_row += 1;
                }
            }
        },
        KeyCode::Left => {
            if shift {
                if matches!(app.focus, Focus::Right) {
                    app.move_col_left();
                }
            } else {
                match app.focus {
                    Focus::Right => {
                        if app.right_col > 0 {
                            app.right_col -= 1;
                        } else {
                            app.focus = Focus::Left;
                        }
                    }
                    Focus::Left => {}
                }
            }
        }
        KeyCode::Right => {
            if shift {
                if matches!(app.focus, Focus::Right) {
                    app.move_col_right();
                }
            } else {
                match app.focus {
                    Focus::Left => {
                        if !app.col_order.is_empty() {
                            app.focus = Focus::Right;
                        }
                    }
                    Focus::Right => {
                        if app.right_col + 1 < app.col_order.len() {
                            app.right_col += 1;
                        }
                    }
                }
            }
        }
        KeyCode::Char('s') => {
            if matches!(app.focus, Focus::Right) && !app.col_order.is_empty() {
                app.toggle_sort();
            }
        }
        KeyCode::Char(' ') => match app.focus {
            Focus::Left => {
                app.toggle_dim(app.left_cursor);
            }
            Focus::Right => {
                if !app.pivot_rows.is_empty() {
                    app.show_popup = true;
                    app.popup_cursor = 0;
                    app.popup_scroll = 0;
                    app.popup_confirm_delete = false;
                    app.popup_message = None;
                }
            }
        },
        _ => {}
    }
}
