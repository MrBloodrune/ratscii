use std::fs;
use std::path::{Path, PathBuf};

const IMAGE_EXTENSIONS: &[&str] = &[
    "jpg", "jpeg", "png", "bmp", "webp", "tiff", "tif", "gif",
];

#[derive(Debug, Clone)]
pub struct FileBrowser {
    pub current_dir: PathBuf,
    pub entries: Vec<FileEntry>,
    pub selected_index: usize,
    pub selected_file: Option<PathBuf>,
    pub scroll_offset: usize,
    pub filter_images_only: bool,
}

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub name: String,
    pub path: PathBuf,
    pub is_dir: bool,
    pub is_image: bool,
}

impl FileBrowser {
    pub fn new() -> Self {
        let current_dir = std::env::current_dir().unwrap_or_else(|_| {
            dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"))
        });

        let mut browser = Self {
            current_dir: current_dir.clone(),
            entries: Vec::new(),
            selected_index: 0,
            selected_file: None,
            scroll_offset: 0,
            filter_images_only: false,
        };
        browser.refresh_entries();
        browser
    }

    pub fn refresh_entries(&mut self) {
        self.entries.clear();

        // Add parent directory entry if not at root
        if let Some(parent) = self.current_dir.parent() {
            self.entries.push(FileEntry {
                name: "..".to_string(),
                path: parent.to_path_buf(),
                is_dir: true,
                is_image: false,
            });
        }

        // Read directory entries
        if let Ok(read_dir) = fs::read_dir(&self.current_dir) {
            let mut entries: Vec<FileEntry> = read_dir
                .filter_map(|e| e.ok())
                .filter_map(|entry| {
                    let path = entry.path();
                    let name = entry.file_name().to_string_lossy().to_string();

                    // Skip hidden files
                    if name.starts_with('.') {
                        return None;
                    }

                    let is_dir = path.is_dir();
                    let is_image = is_image_file(&path);

                    // Filter if enabled
                    if self.filter_images_only && !is_dir && !is_image {
                        return None;
                    }

                    Some(FileEntry {
                        name,
                        path,
                        is_dir,
                        is_image,
                    })
                })
                .collect();

            // Sort: directories first, then alphabetically
            entries.sort_by(|a, b| {
                match (a.is_dir, b.is_dir) {
                    (true, false) => std::cmp::Ordering::Less,
                    (false, true) => std::cmp::Ordering::Greater,
                    _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
                }
            });

            self.entries.extend(entries);
        }

        // Reset selection if out of bounds
        if self.selected_index >= self.entries.len() {
            self.selected_index = 0;
        }
        self.scroll_offset = 0;
    }

    pub fn navigate_to(&mut self, path: &Path) {
        if path.is_dir() {
            self.current_dir = path.to_path_buf();
            self.selected_index = 0;
            self.refresh_entries();
        }
    }

    pub fn select_current(&mut self) -> Option<PathBuf> {
        if let Some(entry) = self.entries.get(self.selected_index) {
            if entry.is_dir {
                self.navigate_to(&entry.path.clone());
                None
            } else if entry.is_image {
                self.selected_file = Some(entry.path.clone());
                Some(entry.path.clone())
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn move_up(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
        }
    }

    pub fn move_down(&mut self) {
        if self.selected_index + 1 < self.entries.len() {
            self.selected_index += 1;
        }
    }

    pub fn page_up(&mut self, page_size: usize) {
        self.selected_index = self.selected_index.saturating_sub(page_size);
    }

    pub fn page_down(&mut self, page_size: usize) {
        self.selected_index = (self.selected_index + page_size).min(self.entries.len().saturating_sub(1));
    }

    pub fn go_home(&mut self) {
        if let Some(home) = dirs::home_dir() {
            self.navigate_to(&home);
        }
    }

    pub fn toggle_filter(&mut self) {
        self.filter_images_only = !self.filter_images_only;
        self.refresh_entries();
    }

    pub fn adjust_scroll(&mut self, visible_height: usize) {
        if self.selected_index < self.scroll_offset {
            self.scroll_offset = self.selected_index;
        } else if self.selected_index >= self.scroll_offset + visible_height {
            self.scroll_offset = self.selected_index - visible_height + 1;
        }
    }
}

fn is_image_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| IMAGE_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn get_file_icon(entry: &FileEntry) -> &'static str {
    if entry.is_dir {
        "📁"
    } else if entry.is_image {
        "🖼️"
    } else {
        "📄"
    }
}
