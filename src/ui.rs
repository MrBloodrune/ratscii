use crate::app::{App, InputMode, Panel};
use crate::file_browser::get_file_icon;
use crate::settings::SettingField;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
    Frame,
};

pub fn draw(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(10),   // Main content
            Constraint::Length(3), // Command preview
            Constraint::Length(1), // Status bar
        ])
        .split(frame.area());

    draw_header(frame, chunks[0]);
    draw_main_content(frame, app, chunks[1]);
    draw_command_preview(frame, app, chunks[2]);
    draw_status_bar(frame, app, chunks[3]);

    // Draw input popup if editing
    match app.input_mode {
        InputMode::Editing => draw_input_popup(frame, app),
        InputMode::UrlInput => draw_url_popup(frame, app),
        InputMode::Normal => {}
    }
}

fn draw_header(frame: &mut Frame, area: Rect) {
    let title = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("ASCII ", Style::default().fg(Color::Cyan).bold()),
            Span::styled("Image ", Style::default().fg(Color::Magenta).bold()),
            Span::styled("Converter ", Style::default().fg(Color::Yellow).bold()),
            Span::styled("TUI", Style::default().fg(Color::Green).bold()),
        ]),
        Line::from(Span::styled(
            "Tab: switch panels | u: load URL | q: quit",
            Style::default().fg(Color::DarkGray),
        )),
    ])
    .block(Block::default().borders(Borders::BOTTOM));

    frame.render_widget(title, area);
}

fn draw_main_content(frame: &mut Frame, app: &mut App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(25), // File browser
            Constraint::Percentage(25), // Settings
            Constraint::Percentage(50), // Preview
        ])
        .split(area);

    // Store layout areas for mouse handling
    app.file_browser_area = chunks[0];
    app.settings_area = chunks[1];
    app.preview_area = chunks[2];

    draw_file_browser(frame, app, chunks[0]);
    draw_settings_panel(frame, app, chunks[1]);
    draw_preview_panel(frame, app, chunks[2]);
}

fn draw_file_browser(frame: &mut Frame, app: &mut App, area: Rect) {
    let is_active = app.active_panel == Panel::FileBrowser;
    let border_style = if is_active {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let current_dir = app.file_browser.current_dir.to_string_lossy();
    let dir_display = if current_dir.len() > area.width as usize - 4 {
        format!("...{}", &current_dir[current_dir.len() - (area.width as usize - 7)..])
    } else {
        current_dir.to_string()
    };

    let title = format!(
        " Files {} ",
        if app.file_browser.filter_images_only {
            "[img]"
        } else {
            ""
        }
    );

    let block = Block::default()
        .title(title)
        .title_bottom(Line::from(dir_display).centered())
        .borders(Borders::ALL)
        .border_style(border_style);

    let inner_area = block.inner(area);
    let visible_height = inner_area.height as usize;

    // Adjust scroll
    app.file_browser.adjust_scroll(visible_height);

    let items: Vec<ListItem> = app
        .file_browser
        .entries
        .iter()
        .enumerate()
        .skip(app.file_browser.scroll_offset)
        .take(visible_height)
        .map(|(idx, entry)| {
            let icon = get_file_icon(entry);
            let style = if idx == app.file_browser.selected_index {
                Style::default()
                    .bg(Color::DarkGray)
                    .add_modifier(Modifier::BOLD)
            } else if entry.is_dir {
                Style::default().fg(Color::Blue)
            } else if entry.is_image {
                Style::default().fg(Color::Green)
            } else {
                Style::default()
            };

            let selected_marker = if Some(&entry.path) == app.file_browser.selected_file.as_ref() {
                " *"
            } else {
                ""
            };

            ListItem::new(format!("{} {}{}", icon, entry.name, selected_marker)).style(style)
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, area);

    // Draw scrollbar indicator if needed
    if app.file_browser.entries.len() > visible_height {
        let scroll_ratio =
            app.file_browser.scroll_offset as f64 / app.file_browser.entries.len() as f64;
        let indicator_pos = (scroll_ratio * visible_height as f64) as u16;
        let indicator_area = Rect::new(
            area.x + area.width - 1,
            inner_area.y + indicator_pos.min(inner_area.height.saturating_sub(1)),
            1,
            1,
        );
        frame.render_widget(
            Paragraph::new("█").style(Style::default().fg(Color::Cyan)),
            indicator_area,
        );
    }
}

fn draw_settings_panel(frame: &mut Frame, app: &mut App, area: Rect) {
    let is_active = app.active_panel == Panel::Settings;
    let border_style = if is_active {
        Style::default().fg(Color::Magenta)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let block = Block::default()
        .title(" Settings ")
        .title_bottom(Line::from(" Enter: toggle/edit | r: reset ").centered())
        .borders(Borders::ALL)
        .border_style(border_style);

    let items: Vec<ListItem> = SettingField::ALL
        .iter()
        .enumerate()
        .map(|(idx, field)| {
            let is_selected = idx == app.settings_index && is_active;
            let value = app.get_display_value(*field);

            let value_style = if field.is_toggle() {
                if app.get_bool_setting(*field) {
                    Style::default().fg(Color::Green)
                } else {
                    Style::default().fg(Color::Red)
                }
            } else {
                Style::default().fg(Color::Yellow)
            };

            let line = Line::from(vec![
                Span::styled(
                    if is_selected { "▶ " } else { "  " },
                    Style::default().fg(Color::Cyan),
                ),
                Span::styled(
                    format!("{:<10}", field.label()),
                    if is_selected {
                        Style::default().add_modifier(Modifier::BOLD)
                    } else {
                        Style::default()
                    },
                ),
                Span::styled(value, value_style),
            ]);

            ListItem::new(line).style(if is_selected {
                Style::default().bg(Color::DarkGray)
            } else {
                Style::default()
            })
        })
        .collect();

    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}

fn draw_preview_panel(frame: &mut Frame, app: &mut App, area: Rect) {
    let is_active = app.active_panel == Panel::Preview;
    let border_style = if is_active {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let block = Block::default()
        .title(" Preview ")
        .title_bottom(Line::from(" r: refresh | s: save ").centered())
        .borders(Borders::ALL)
        .border_style(border_style);

    let inner = block.inner(area);

    // Update preview dimensions for the converter
    app.set_preview_dims(inner.width, inner.height);

    frame.render_widget(block, area);

    if app.image_source.is_none() {
        let help = Paragraph::new(vec![
            Line::from(""),
            Line::from("No image selected"),
            Line::from(""),
            Line::from("Navigate to an image file"),
            Line::from("and press Enter to select it"),
            Line::from(""),
            Line::from("Or press 'u' to load from URL"),
        ])
        .style(Style::default().fg(Color::DarkGray))
        .centered();
        frame.render_widget(help, inner);
        return;
    }

    if !app.preview.success {
        let error_msg = app.preview.error.as_deref().unwrap_or("Unknown error");
        let error = Paragraph::new(vec![
            Line::from(Span::styled("Error:", Style::default().fg(Color::Red))),
            Line::from(error_msg),
        ])
        .wrap(Wrap { trim: true });
        frame.render_widget(error, inner);
        return;
    }

    // Parse and render the ANSI output
    let lines: Vec<Line> = app
        .preview
        .output
        .lines()
        .skip(app.preview_scroll as usize)
        .take(inner.height as usize)
        .map(|line| parse_ansi_line(line))
        .collect();

    let preview_text = Text::from(lines);
    let preview = Paragraph::new(preview_text);
    frame.render_widget(preview, inner);
}

fn parse_ansi_line(line: &str) -> Line<'static> {
    let mut spans = Vec::new();
    let mut current_style = Style::default();
    let mut chars = line.chars().peekable();
    let mut current_text = String::new();

    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Flush current text
            if !current_text.is_empty() {
                spans.push(Span::styled(current_text.clone(), current_style));
                current_text.clear();
            }

            // Parse escape sequence
            if chars.peek() == Some(&'[') {
                chars.next(); // consume '['
                let mut seq = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() || c == ';' {
                        seq.push(chars.next().unwrap());
                    } else {
                        break;
                    }
                }
                if chars.peek() == Some(&'m') {
                    chars.next(); // consume 'm'
                    current_style = parse_sgr(&seq, current_style);
                }
            }
        } else {
            current_text.push(c);
        }
    }

    // Flush remaining text
    if !current_text.is_empty() {
        spans.push(Span::styled(current_text, current_style));
    }

    Line::from(spans)
}

fn parse_sgr(seq: &str, mut style: Style) -> Style {
    let codes: Vec<u8> = seq
        .split(';')
        .filter_map(|s| s.parse().ok())
        .collect();

    let mut i = 0;
    while i < codes.len() {
        match codes[i] {
            0 => style = Style::default(),
            1 => style = style.add_modifier(Modifier::BOLD),
            2 => style = style.add_modifier(Modifier::DIM),
            3 => style = style.add_modifier(Modifier::ITALIC),
            4 => style = style.add_modifier(Modifier::UNDERLINED),
            7 => style = style.add_modifier(Modifier::REVERSED),
            22 => {
                style = style
                    .remove_modifier(Modifier::BOLD)
                    .remove_modifier(Modifier::DIM)
            }
            23 => style = style.remove_modifier(Modifier::ITALIC),
            24 => style = style.remove_modifier(Modifier::UNDERLINED),
            27 => style = style.remove_modifier(Modifier::REVERSED),
            30..=37 => {
                style = style.fg(ansi_to_color(codes[i] - 30));
            }
            38 => {
                // Extended foreground color
                if i + 2 < codes.len() && codes[i + 1] == 5 {
                    // 256 color
                    style = style.fg(Color::Indexed(codes[i + 2]));
                    i += 2;
                } else if i + 4 < codes.len() && codes[i + 1] == 2 {
                    // True color
                    style = style.fg(Color::Rgb(codes[i + 2], codes[i + 3], codes[i + 4]));
                    i += 4;
                }
            }
            39 => style = style.fg(Color::Reset),
            40..=47 => {
                style = style.bg(ansi_to_color(codes[i] - 40));
            }
            48 => {
                // Extended background color
                if i + 2 < codes.len() && codes[i + 1] == 5 {
                    // 256 color
                    style = style.bg(Color::Indexed(codes[i + 2]));
                    i += 2;
                } else if i + 4 < codes.len() && codes[i + 1] == 2 {
                    // True color
                    style = style.bg(Color::Rgb(codes[i + 2], codes[i + 3], codes[i + 4]));
                    i += 4;
                }
            }
            49 => style = style.bg(Color::Reset),
            90..=97 => {
                style = style.fg(ansi_to_bright_color(codes[i] - 90));
            }
            100..=107 => {
                style = style.bg(ansi_to_bright_color(codes[i] - 100));
            }
            _ => {}
        }
        i += 1;
    }

    style
}

fn ansi_to_color(code: u8) -> Color {
    match code {
        0 => Color::Black,
        1 => Color::Red,
        2 => Color::Green,
        3 => Color::Yellow,
        4 => Color::Blue,
        5 => Color::Magenta,
        6 => Color::Cyan,
        7 => Color::White,
        _ => Color::Reset,
    }
}

fn ansi_to_bright_color(code: u8) -> Color {
    match code {
        0 => Color::DarkGray,
        1 => Color::LightRed,
        2 => Color::LightGreen,
        3 => Color::LightYellow,
        4 => Color::LightBlue,
        5 => Color::LightMagenta,
        6 => Color::LightCyan,
        7 => Color::White,
        _ => Color::Reset,
    }
}

fn draw_command_preview(frame: &mut Frame, app: &App, area: Rect) {
    let command = if app.command_preview.is_empty() {
        "ascii-image-converter <image>".to_string()
    } else {
        app.command_preview.clone()
    };

    let block = Block::default()
        .title(" Command ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let paragraph = Paragraph::new(command)
        .style(Style::default().fg(Color::Cyan))
        .block(block)
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}

fn draw_status_bar(frame: &mut Frame, app: &App, area: Rect) {
    let status = if let Some((msg, _)) = &app.status_message {
        msg.clone()
    } else {
        let panel_name = match app.active_panel {
            Panel::FileBrowser => "FILE BROWSER",
            Panel::Settings => "SETTINGS",
            Panel::Preview => "PREVIEW",
        };
        format!(
            " {} | Image: {}",
            panel_name,
            app.get_image_display_name()
        )
    };

    let style = if app.status_message.is_some() {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White).bg(Color::DarkGray)
    };

    let paragraph = Paragraph::new(status).style(style);
    frame.render_widget(paragraph, area);
}

fn draw_input_popup(frame: &mut Frame, app: &App) {
    let field = SettingField::ALL[app.settings_index];
    let area = centered_rect(50, 20, frame.area());

    // Clear the area
    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(format!(" Edit {} ", field.label()))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);

    frame.render_widget(block, area);

    let content = Paragraph::new(vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("{}▌", app.input_buffer),
            Style::default().fg(Color::Yellow),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Enter: confirm | Esc: cancel",
            Style::default().fg(Color::DarkGray),
        )),
    ])
    .centered();

    frame.render_widget(content, inner);
}

fn draw_url_popup(frame: &mut Frame, app: &App) {
    let area = centered_rect(70, 25, frame.area());

    frame.render_widget(Clear, area);

    let block = Block::default()
        .title(" Load Image from URL ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan));

    let inner = block.inner(area);

    frame.render_widget(block, area);

    let content = Paragraph::new(vec![
        Line::from(""),
        Line::from(Span::styled(
            "Enter image URL:",
            Style::default().fg(Color::White),
        )),
        Line::from(""),
        Line::from(Span::styled(
            format!("{}▌", app.input_buffer),
            Style::default().fg(Color::Yellow),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Supports: jpg, png, gif, bmp, webp, tiff",
            Style::default().fg(Color::DarkGray),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "Enter: confirm | Esc: cancel",
            Style::default().fg(Color::DarkGray),
        )),
    ])
    .centered();

    frame.render_widget(content, inner);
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
