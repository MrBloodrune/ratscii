use crate::converter::{run_conversion, save_output, ConversionResult};
use crate::file_browser::FileBrowser;
use crate::settings::{SaveFormat, SettingField, Settings};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    FileBrowser,
    Settings,
    Preview,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Editing,
    UrlInput,
}

#[derive(Debug, Clone)]
pub enum ImageSource {
    File(std::path::PathBuf),
    Url(String),
}

pub struct App {
    pub should_quit: bool,
    pub active_panel: Panel,
    pub file_browser: FileBrowser,
    pub settings: Settings,
    pub preview: ConversionResult,
    pub preview_scroll: u16,
    pub preview_dims: Option<(u16, u16)>,

    pub settings_index: usize,
    pub input_mode: InputMode,
    pub input_buffer: String,

    pub status_message: Option<(String, Instant)>,
    pub command_preview: String,

    pub image_source: Option<ImageSource>,

    // Layout areas for mouse handling
    pub file_browser_area: Rect,
    pub settings_area: Rect,
    pub preview_area: Rect,

    last_settings_hash: u64,
    preview_dirty: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            should_quit: false,
            active_panel: Panel::FileBrowser,
            file_browser: FileBrowser::new(),
            settings: Settings::default(),
            preview: ConversionResult::default(),
            preview_scroll: 0,
            preview_dims: None,
            settings_index: 0,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            status_message: None,
            command_preview: String::new(),
            image_source: None,
            file_browser_area: Rect::default(),
            settings_area: Rect::default(),
            preview_area: Rect::default(),
            last_settings_hash: 0,
            preview_dirty: false,
        }
    }

    pub fn is_editing(&self) -> bool {
        matches!(self.input_mode, InputMode::Editing | InputMode::UrlInput)
    }

    pub fn get_image_path(&self) -> Option<String> {
        match &self.image_source {
            Some(ImageSource::File(p)) => Some(p.to_string_lossy().to_string()),
            Some(ImageSource::Url(u)) => Some(u.clone()),
            None => None,
        }
    }

    pub fn get_image_display_name(&self) -> String {
        match &self.image_source {
            Some(ImageSource::File(p)) => {
                p.file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "unknown".to_string())
            }
            Some(ImageSource::Url(u)) => {
                // Show last part of URL or truncated URL
                u.split('/').last().unwrap_or(u).to_string()
            }
            None => "none".to_string(),
        }
    }

    fn settings_hash(&self) -> u64 {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        format!("{:?}", self.settings).hash(&mut hasher);
        hasher.finish()
    }

    pub fn needs_preview_refresh(&self) -> bool {
        self.preview_dirty
    }

    pub fn mark_preview_dirty(&mut self) {
        self.preview_dirty = true;
    }

    pub fn refresh_preview(&mut self) {
        self.preview_dirty = false;

        if let Some(path_str) = self.get_image_path() {
            self.command_preview = self.settings.get_command_preview(&path_str);
            self.preview = run_conversion(&path_str, &self.settings, self.preview_dims);
            self.last_settings_hash = self.settings_hash();
        }
    }

    pub fn set_preview_dims(&mut self, width: u16, height: u16) {
        let new_dims = Some((width.saturating_sub(2), height.saturating_sub(2)));
        if self.preview_dims != new_dims {
            self.preview_dims = new_dims;
            self.mark_preview_dirty();
        }
    }

    fn set_status(&mut self, msg: &str) {
        self.status_message = Some((msg.to_string(), Instant::now()));
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        // Clear old status messages
        if let Some((_, instant)) = &self.status_message {
            if instant.elapsed().as_secs() > 3 {
                self.status_message = None;
            }
        }

        if self.is_editing() {
            self.handle_editing_key(key);
            return;
        }

        match key.code {
            // Global: load URL from anywhere
            KeyCode::Char('u') => {
                self.input_mode = InputMode::UrlInput;
                self.input_buffer.clear();
                self.set_status("Enter image URL...");
            }

            // Panel navigation
            KeyCode::Tab => {
                self.active_panel = match self.active_panel {
                    Panel::FileBrowser => Panel::Settings,
                    Panel::Settings => Panel::Preview,
                    Panel::Preview => Panel::FileBrowser,
                };
            }
            KeyCode::BackTab => {
                self.active_panel = match self.active_panel {
                    Panel::FileBrowser => Panel::Preview,
                    Panel::Settings => Panel::FileBrowser,
                    Panel::Preview => Panel::Settings,
                };
            }

            // Panel-specific keys
            _ => match self.active_panel {
                Panel::FileBrowser => self.handle_file_browser_key(key),
                Panel::Settings => self.handle_settings_key(key),
                Panel::Preview => self.handle_preview_key(key),
            },
        }
    }

    pub fn handle_mouse(&mut self, x: u16, y: u16) {
        // Ignore mouse clicks while editing
        if self.is_editing() {
            return;
        }

        // Check which panel was clicked
        if self.settings_area.contains((x, y).into()) {
            self.active_panel = Panel::Settings;

            // Calculate which setting was clicked (accounting for border)
            let inner_y = y.saturating_sub(self.settings_area.y + 1);
            let clicked_index = inner_y as usize;

            if clicked_index < SettingField::ALL.len() {
                let field = SettingField::ALL[clicked_index];

                if self.settings_index == clicked_index {
                    // Double-click behavior: toggle or edit
                    self.toggle_or_edit_setting();
                } else {
                    // First click: select the setting
                    self.settings_index = clicked_index;

                    // If it's a toggle, toggle it immediately on click
                    if field.is_toggle() {
                        self.toggle_bool_setting(field);
                        self.mark_preview_dirty();
                    }
                }
            }
        } else if self.file_browser_area.contains((x, y).into()) {
            self.active_panel = Panel::FileBrowser;

            // Calculate which file was clicked
            let inner_y = y.saturating_sub(self.file_browser_area.y + 1);
            let clicked_index = self.file_browser.scroll_offset + inner_y as usize;

            if clicked_index < self.file_browser.entries.len() {
                if self.file_browser.selected_index == clicked_index {
                    // Double-click: select file or enter directory
                    if let Some(path) = self.file_browser.select_current() {
                        self.image_source = Some(ImageSource::File(path));
                        self.mark_preview_dirty();
                        self.set_status("Image selected - preview updating...");
                    }
                } else {
                    self.file_browser.selected_index = clicked_index;
                }
            }
        } else if self.preview_area.contains((x, y).into()) {
            self.active_panel = Panel::Preview;
        }
    }

    fn handle_file_browser_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => self.file_browser.move_up(),
            KeyCode::Down | KeyCode::Char('j') => self.file_browser.move_down(),
            KeyCode::PageUp => self.file_browser.page_up(10),
            KeyCode::PageDown => self.file_browser.page_down(10),
            KeyCode::Home | KeyCode::Char('g') => {
                if key.modifiers.contains(KeyModifiers::SHIFT) || key.code == KeyCode::Home {
                    self.file_browser.selected_index = 0;
                }
            }
            KeyCode::End | KeyCode::Char('G') => {
                self.file_browser.selected_index =
                    self.file_browser.entries.len().saturating_sub(1);
            }
            KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => {
                if let Some(path) = self.file_browser.select_current() {
                    self.image_source = Some(ImageSource::File(path));
                    self.mark_preview_dirty();
                    self.set_status("Image selected - preview updating...");
                }
            }
            KeyCode::Left | KeyCode::Char('h') | KeyCode::Backspace => {
                if let Some(parent) = self.file_browser.current_dir.parent() {
                    self.file_browser.navigate_to(&parent.to_path_buf());
                }
            }
            KeyCode::Char('~') => self.file_browser.go_home(),
            KeyCode::Char('f') => {
                self.file_browser.toggle_filter();
                let msg = if self.file_browser.filter_images_only {
                    "Showing images only"
                } else {
                    "Showing all files"
                };
                self.set_status(msg);
            }
            KeyCode::Char('r') => {
                self.file_browser.refresh_entries();
                self.set_status("Refreshed");
            }
            _ => {}
        }
    }

    fn handle_settings_key(&mut self, key: KeyEvent) {
        let fields = SettingField::ALL;

        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                if self.settings_index > 0 {
                    self.settings_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if self.settings_index + 1 < fields.len() {
                    self.settings_index += 1;
                }
            }
            KeyCode::Enter | KeyCode::Char(' ') => {
                self.toggle_or_edit_setting();
            }
            KeyCode::Left | KeyCode::Char('h') => {
                self.adjust_setting(-1);
            }
            KeyCode::Right | KeyCode::Char('l') => {
                self.adjust_setting(1);
            }
            KeyCode::Char('r') => {
                self.settings = Settings::default();
                self.mark_preview_dirty();
                self.set_status("Settings reset to defaults");
            }
            _ => {}
        }
    }

    fn toggle_or_edit_setting(&mut self) {
        let field = SettingField::ALL[self.settings_index];

        if field.is_toggle() {
            self.toggle_bool_setting(field);
            self.mark_preview_dirty();
        } else if field.is_text() || field.is_numeric() {
            // Enter editing mode
            self.input_mode = InputMode::Editing;
            self.input_buffer = self.get_setting_value(field);
        } else if field.is_enum() {
            self.cycle_enum_setting(field, 1);
            self.mark_preview_dirty();
        }
    }

    fn toggle_bool_setting(&mut self, field: SettingField) {
        match field {
            SettingField::Color => {
                self.settings.color = !self.settings.color;
                if self.settings.color {
                    self.settings.grayscale = false;
                }
            }
            SettingField::Grayscale => {
                self.settings.grayscale = !self.settings.grayscale;
                if self.settings.grayscale {
                    self.settings.color = false;
                }
            }
            SettingField::Braille => self.settings.braille = !self.settings.braille,
            SettingField::Complex => self.settings.complex = !self.settings.complex,
            SettingField::Negative => self.settings.negative = !self.settings.negative,
            SettingField::ColorBg => self.settings.color_bg = !self.settings.color_bg,
            SettingField::Full => {
                self.settings.full = !self.settings.full;
                if self.settings.full {
                    self.settings.width = None;
                    self.settings.height = None;
                }
            }
            SettingField::Dither => self.settings.dither = !self.settings.dither,
            SettingField::FlipX => self.settings.flip_x = !self.settings.flip_x,
            SettingField::FlipY => self.settings.flip_y = !self.settings.flip_y,
            _ => {}
        }
    }

    fn adjust_setting(&mut self, delta: i32) {
        let field = SettingField::ALL[self.settings_index];

        match field {
            SettingField::Width => {
                let current = self.settings.width.unwrap_or(80) as i32;
                let new_val = (current + delta * 5).max(10) as u32;
                self.settings.width = Some(new_val);
                self.settings.full = false;
                self.mark_preview_dirty();
            }
            SettingField::Height => {
                let current = self.settings.height.unwrap_or(40) as i32;
                let new_val = (current + delta * 5).max(5) as u32;
                self.settings.height = Some(new_val);
                self.settings.full = false;
                self.mark_preview_dirty();
            }
            SettingField::Threshold => {
                let current = self.settings.threshold as i32;
                let new_val = (current + delta * 10).clamp(0, 255) as u8;
                self.settings.threshold = new_val;
                self.mark_preview_dirty();
            }
            SettingField::SaveFormat => {
                self.cycle_enum_setting(field, delta);
            }
            _ if field.is_toggle() => {
                self.toggle_bool_setting(field);
                self.mark_preview_dirty();
            }
            _ => {}
        }
    }

    fn cycle_enum_setting(&mut self, field: SettingField, delta: i32) {
        if field == SettingField::SaveFormat {
            let formats = [
                SaveFormat::None,
                SaveFormat::Ansi,
                SaveFormat::Png,
                SaveFormat::Txt,
                SaveFormat::Gif,
            ];
            let current_idx = formats
                .iter()
                .position(|&f| f == self.settings.save_format)
                .unwrap_or(0);
            let new_idx = if delta > 0 {
                (current_idx + 1) % formats.len()
            } else {
                (current_idx + formats.len() - 1) % formats.len()
            };
            self.settings.save_format = formats[new_idx];
        }
    }

    fn get_setting_value(&self, field: SettingField) -> String {
        match field {
            SettingField::Width => self
                .settings
                .width
                .map(|v| v.to_string())
                .unwrap_or_default(),
            SettingField::Height => self
                .settings
                .height
                .map(|v| v.to_string())
                .unwrap_or_default(),
            SettingField::Threshold => self.settings.threshold.to_string(),
            SettingField::CustomMap => self.settings.custom_map.clone(),
            SettingField::SavePath => self.settings.save_path.clone(),
            _ => String::new(),
        }
    }

    fn set_setting_value(&mut self, field: SettingField, value: &str) {
        match field {
            SettingField::Width => {
                self.settings.width = value.parse().ok();
                if self.settings.width.is_some() {
                    self.settings.full = false;
                }
            }
            SettingField::Height => {
                self.settings.height = value.parse().ok();
                if self.settings.height.is_some() {
                    self.settings.full = false;
                }
            }
            SettingField::Threshold => {
                if let Ok(v) = value.parse::<u8>() {
                    self.settings.threshold = v;
                }
            }
            SettingField::CustomMap => {
                self.settings.custom_map = value.to_string();
            }
            SettingField::SavePath => {
                self.settings.save_path = value.to_string();
            }
            _ => {}
        }
    }

    fn handle_editing_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                match self.input_mode {
                    InputMode::UrlInput => {
                        if !self.input_buffer.is_empty() {
                            let url = self.input_buffer.clone();
                            self.image_source = Some(ImageSource::Url(url));
                            self.mark_preview_dirty();
                            self.set_status("Loading image from URL...");
                        }
                        self.input_mode = InputMode::Normal;
                        self.input_buffer.clear();
                    }
                    InputMode::Editing => {
                        let field = SettingField::ALL[self.settings_index];
                        self.set_setting_value(field, &self.input_buffer.clone());
                        self.input_mode = InputMode::Normal;
                        self.input_buffer.clear();
                        self.mark_preview_dirty();
                    }
                    _ => {}
                }
            }
            KeyCode::Esc => {
                self.input_mode = InputMode::Normal;
                self.input_buffer.clear();
            }
            KeyCode::Char(c) => {
                self.input_buffer.push(c);
            }
            KeyCode::Backspace => {
                self.input_buffer.pop();
            }
            _ => {}
        }
    }

    fn handle_preview_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.preview_scroll = self.preview_scroll.saturating_sub(1);
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.preview_scroll = self.preview_scroll.saturating_add(1);
            }
            KeyCode::PageUp => {
                self.preview_scroll = self.preview_scroll.saturating_sub(10);
            }
            KeyCode::PageDown => {
                self.preview_scroll = self.preview_scroll.saturating_add(10);
            }
            KeyCode::Home | KeyCode::Char('g') => {
                self.preview_scroll = 0;
            }
            KeyCode::Char('r') => {
                self.mark_preview_dirty();
                self.set_status("Refreshing preview...");
            }
            KeyCode::Char('s') | KeyCode::Enter => {
                self.save_current();
            }
            _ => {}
        }
    }

    fn save_current(&mut self) {
        if self.settings.save_format == SaveFormat::None {
            self.set_status("Set a save format first (Tab to Settings, navigate to Save As)");
            return;
        }

        if let Some(path_str) = self.get_image_path() {
            let result = save_output(&path_str, &self.settings);
            if result.success {
                self.set_status(&format!(
                    "Saved to {} as {:?}!",
                    self.settings.save_path, self.settings.save_format
                ));
            } else {
                self.set_status(&format!(
                    "Save failed: {}",
                    result.error.unwrap_or_default()
                ));
            }
        } else {
            self.set_status("No image selected");
        }
    }

    pub fn get_bool_setting(&self, field: SettingField) -> bool {
        match field {
            SettingField::Color => self.settings.color,
            SettingField::Grayscale => self.settings.grayscale,
            SettingField::Braille => self.settings.braille,
            SettingField::Complex => self.settings.complex,
            SettingField::Negative => self.settings.negative,
            SettingField::ColorBg => self.settings.color_bg,
            SettingField::Full => self.settings.full,
            SettingField::Dither => self.settings.dither,
            SettingField::FlipX => self.settings.flip_x,
            SettingField::FlipY => self.settings.flip_y,
            _ => false,
        }
    }

    pub fn get_display_value(&self, field: SettingField) -> String {
        match field {
            f if f.is_toggle() => {
                if self.get_bool_setting(f) {
                    "ON".to_string()
                } else {
                    "OFF".to_string()
                }
            }
            SettingField::Width => self
                .settings
                .width
                .map(|v| v.to_string())
                .unwrap_or_else(|| "auto".to_string()),
            SettingField::Height => self
                .settings
                .height
                .map(|v| v.to_string())
                .unwrap_or_else(|| "auto".to_string()),
            SettingField::Threshold => self.settings.threshold.to_string(),
            SettingField::CustomMap => {
                if self.settings.custom_map.is_empty() {
                    "default".to_string()
                } else {
                    self.settings.custom_map.clone()
                }
            }
            SettingField::SaveFormat => self.settings.save_format.to_string(),
            SettingField::SavePath => self.settings.save_path.clone(),
            _ => String::new(),
        }
    }
}
