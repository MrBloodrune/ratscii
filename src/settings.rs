use std::fmt;

#[derive(Debug, Clone)]
pub struct Settings {
    // Display mode
    pub color: bool,
    pub grayscale: bool,
    pub braille: bool,
    pub complex: bool,
    pub negative: bool,
    pub color_bg: bool,

    // Dimensions
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub full: bool,

    // Braille specific
    pub threshold: u8,
    pub dither: bool,

    // Character mapping
    pub custom_map: String,

    // Transformations
    pub flip_x: bool,
    pub flip_y: bool,

    // Save options
    pub save_path: String,
    pub save_format: SaveFormat,
    pub font_color: (u8, u8, u8),
    pub save_bg: (u8, u8, u8, u8),
    pub only_save: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SaveFormat {
    #[default]
    None,
    Ansi,
    Png,
    Txt,
    Gif,
}

impl fmt::Display for SaveFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SaveFormat::None => write!(f, "None"),
            SaveFormat::Ansi => write!(f, "ANSI (ratatui)"),
            SaveFormat::Png => write!(f, "PNG (image)"),
            SaveFormat::Txt => write!(f, "TXT (plain)"),
            SaveFormat::Gif => write!(f, "GIF (animated)"),
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            color: true,
            grayscale: false,
            braille: false,
            complex: false,
            negative: false,
            color_bg: false,
            width: None,
            height: None,
            full: false,
            threshold: 128,
            dither: false,
            custom_map: String::new(),
            flip_x: false,
            flip_y: false,
            save_path: ".".to_string(),
            save_format: SaveFormat::None,
            font_color: (255, 255, 255),
            save_bg: (0, 0, 0, 100),
            only_save: false,
        }
    }
}

impl Settings {
    pub fn to_args(&self) -> Vec<String> {
        let mut args = Vec::new();

        // Color modes (mutually exclusive priorities)
        if self.color {
            args.push("-C".to_string());
        } else if self.grayscale {
            args.push("-g".to_string());
        }

        if self.color_bg {
            args.push("--color-bg".to_string());
        }

        // Character set
        if self.braille {
            args.push("-b".to_string());
            args.push("--threshold".to_string());
            args.push(self.threshold.to_string());
            if self.dither {
                args.push("--dither".to_string());
            }
        } else if !self.custom_map.is_empty() {
            args.push("-m".to_string());
            args.push(self.custom_map.clone());
        } else if self.complex {
            args.push("-c".to_string());
        }

        // Dimensions
        if self.full {
            args.push("-f".to_string());
        } else if let (Some(w), Some(h)) = (self.width, self.height) {
            args.push("-d".to_string());
            args.push(format!("{},{}", w, h));
        } else if let Some(w) = self.width {
            args.push("-W".to_string());
            args.push(w.to_string());
        } else if let Some(h) = self.height {
            args.push("-H".to_string());
            args.push(h.to_string());
        }

        // Transformations
        if self.negative {
            args.push("-n".to_string());
        }
        if self.flip_x {
            args.push("-x".to_string());
        }
        if self.flip_y {
            args.push("-y".to_string());
        }

        // Save options (Ansi format is handled separately - just captures stdout)
        match self.save_format {
            SaveFormat::Png => {
                args.push("-s".to_string());
                args.push(self.save_path.clone());
            }
            SaveFormat::Txt => {
                args.push("--save-txt".to_string());
                args.push(self.save_path.clone());
            }
            SaveFormat::Gif => {
                args.push("--save-gif".to_string());
                args.push(self.save_path.clone());
            }
            SaveFormat::Ansi | SaveFormat::None => {}
        }

        if matches!(self.save_format, SaveFormat::Png | SaveFormat::Txt | SaveFormat::Gif) {
            let (r, g, b, a) = self.save_bg;
            args.push("--save-bg".to_string());
            args.push(format!("{},{},{},{}", r, g, b, a));

            let (r, g, b) = self.font_color;
            args.push("--font-color".to_string());
            args.push(format!("{},{},{}", r, g, b));

            if self.only_save {
                args.push("--only-save".to_string());
            }
        }

        args
    }

    pub fn get_command_preview(&self, image_path: &str) -> String {
        let args = self.to_args();
        if args.is_empty() {
            format!("ascii-image-converter \"{}\"", image_path)
        } else {
            format!("ascii-image-converter \"{}\" {}", image_path, args.join(" "))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingField {
    Color,
    Grayscale,
    Braille,
    Complex,
    Negative,
    ColorBg,
    Width,
    Height,
    Full,
    Threshold,
    Dither,
    CustomMap,
    FlipX,
    FlipY,
    SaveFormat,
    SavePath,
}

impl SettingField {
    pub const ALL: &'static [SettingField] = &[
        SettingField::Color,
        SettingField::Grayscale,
        SettingField::Braille,
        SettingField::Complex,
        SettingField::Negative,
        SettingField::ColorBg,
        SettingField::Full,
        SettingField::Width,
        SettingField::Height,
        SettingField::Threshold,
        SettingField::Dither,
        SettingField::CustomMap,
        SettingField::FlipX,
        SettingField::FlipY,
        SettingField::SaveFormat,
        SettingField::SavePath,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            SettingField::Color => "Color",
            SettingField::Grayscale => "Grayscale",
            SettingField::Braille => "Braille",
            SettingField::Complex => "Complex",
            SettingField::Negative => "Negative",
            SettingField::ColorBg => "Color BG",
            SettingField::Width => "Width",
            SettingField::Height => "Height",
            SettingField::Full => "Full Width",
            SettingField::Threshold => "Threshold",
            SettingField::Dither => "Dither",
            SettingField::CustomMap => "Char Map",
            SettingField::FlipX => "Flip X",
            SettingField::FlipY => "Flip Y",
            SettingField::SaveFormat => "Save As",
            SettingField::SavePath => "Save Path",
        }
    }

    pub fn is_toggle(&self) -> bool {
        matches!(
            self,
            SettingField::Color
                | SettingField::Grayscale
                | SettingField::Braille
                | SettingField::Complex
                | SettingField::Negative
                | SettingField::ColorBg
                | SettingField::Full
                | SettingField::Dither
                | SettingField::FlipX
                | SettingField::FlipY
        )
    }

    pub fn is_numeric(&self) -> bool {
        matches!(
            self,
            SettingField::Width | SettingField::Height | SettingField::Threshold
        )
    }

    pub fn is_text(&self) -> bool {
        matches!(self, SettingField::CustomMap | SettingField::SavePath)
    }

    pub fn is_enum(&self) -> bool {
        matches!(self, SettingField::SaveFormat)
    }
}
