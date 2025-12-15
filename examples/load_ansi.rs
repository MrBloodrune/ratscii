//! Example: Load and render an ANSI art file in Ratatui
//!
//! Usage: cargo run --example load_ansi -- path/to/file.ansi

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::Paragraph,
};
use std::fs;

/// Parse an ANSI-colored string into Ratatui Text
pub fn parse_ansi_art(content: &str) -> Text<'static> {
    let lines: Vec<Line> = content
        .lines()
        .map(|line| parse_ansi_line(line))
        .collect();
    Text::from(lines)
}

/// Parse a single line with ANSI escape codes into a Ratatui Line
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

/// Parse SGR (Select Graphic Rendition) parameters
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
            38 => {
                // Extended foreground color
                if i + 2 < codes.len() && codes[i + 1] == 5 {
                    // 256 color
                    style = style.fg(Color::Indexed(codes[i + 2]));
                    i += 2;
                } else if i + 4 < codes.len() && codes[i + 1] == 2 {
                    // True color (24-bit)
                    style = style.fg(Color::Rgb(codes[i + 2], codes[i + 3], codes[i + 4]));
                    i += 4;
                }
            }
            48 => {
                // Extended background color
                if i + 2 < codes.len() && codes[i + 1] == 5 {
                    style = style.bg(Color::Indexed(codes[i + 2]));
                    i += 2;
                } else if i + 4 < codes.len() && codes[i + 1] == 2 {
                    style = style.bg(Color::Rgb(codes[i + 2], codes[i + 3], codes[i + 4]));
                    i += 4;
                }
            }
            30..=37 => style = style.fg(ansi_color(codes[i] - 30)),
            40..=47 => style = style.bg(ansi_color(codes[i] - 40)),
            90..=97 => style = style.fg(ansi_bright_color(codes[i] - 90)),
            100..=107 => style = style.bg(ansi_bright_color(codes[i] - 100)),
            _ => {}
        }
        i += 1;
    }
    style
}

fn ansi_color(code: u8) -> Color {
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

fn ansi_bright_color(code: u8) -> Color {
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

// Example usage in your game:
fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <file.ansi>", args[0]);
        std::process::exit(1);
    }

    let content = fs::read_to_string(&args[1]).expect("Failed to read file");
    let text = parse_ansi_art(&content);

    // In your Ratatui app, render it like:
    // let paragraph = Paragraph::new(text);
    // frame.render_widget(paragraph, area);

    println!("Loaded {} lines of ANSI art", text.lines.len());
    println!("Use Paragraph::new(text) to render in Ratatui!");
}
