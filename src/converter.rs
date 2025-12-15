use crate::settings::{SaveFormat, Settings};
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct ConversionResult {
    pub output: String,
    pub success: bool,
    pub error: Option<String>,
}

pub fn run_conversion(image_path: &str, settings: &Settings, preview_dims: Option<(u16, u16)>) -> ConversionResult {
    let mut args = settings.to_args();

    // For preview, override dimensions to fit the preview pane
    if let Some((width, height)) = preview_dims {
        // Remove any existing dimension args for preview
        args.retain(|arg| {
            !matches!(arg.as_str(), "-f" | "-d" | "-W" | "-H")
                && !arg.starts_with("-d")
        });

        // Add preview dimensions
        args.push("-d".to_string());
        args.push(format!("{},{}", width, height));
    }

    let result = Command::new("ascii-image-converter")
        .arg(image_path)
        .args(&args)
        .output();

    match result {
        Ok(output) => {
            if output.status.success() {
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                ConversionResult {
                    output: stdout,
                    success: true,
                    error: None,
                }
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                ConversionResult {
                    output: String::new(),
                    success: false,
                    error: Some(stderr),
                }
            }
        }
        Err(e) => ConversionResult {
            output: String::new(),
            success: false,
            error: Some(format!("Failed to execute command: {}", e)),
        },
    }
}

pub fn save_output(image_path: &str, settings: &Settings) -> ConversionResult {
    // For ANSI format, we capture stdout and save it ourselves
    if settings.save_format == SaveFormat::Ansi {
        return save_ansi_output(image_path, settings);
    }

    let args = settings.to_args();

    let result = Command::new("ascii-image-converter")
        .arg(image_path)
        .args(&args)
        .output();

    match result {
        Ok(output) => {
            if output.status.success() {
                ConversionResult {
                    output: "File saved successfully!".to_string(),
                    success: true,
                    error: None,
                }
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                ConversionResult {
                    output: String::new(),
                    success: false,
                    error: Some(stderr),
                }
            }
        }
        Err(e) => ConversionResult {
            output: String::new(),
            success: false,
            error: Some(format!("Failed to execute command: {}", e)),
        },
    }
}

fn save_ansi_output(image_path: &str, settings: &Settings) -> ConversionResult {
    // Build args without save flags (we want the terminal output)
    let mut args = Vec::new();

    // Color modes
    if settings.color {
        args.push("-C".to_string());
    } else if settings.grayscale {
        args.push("-g".to_string());
    }

    if settings.color_bg {
        args.push("--color-bg".to_string());
    }

    // Character set
    if settings.braille {
        args.push("-b".to_string());
        args.push("--threshold".to_string());
        args.push(settings.threshold.to_string());
        if settings.dither {
            args.push("--dither".to_string());
        }
    } else if !settings.custom_map.is_empty() {
        args.push("-m".to_string());
        args.push(settings.custom_map.clone());
    } else if settings.complex {
        args.push("-c".to_string());
    }

    // Dimensions
    if settings.full {
        args.push("-f".to_string());
    } else if let (Some(w), Some(h)) = (settings.width, settings.height) {
        args.push("-d".to_string());
        args.push(format!("{},{}", w, h));
    } else if let Some(w) = settings.width {
        args.push("-W".to_string());
        args.push(w.to_string());
    } else if let Some(h) = settings.height {
        args.push("-H".to_string());
        args.push(h.to_string());
    }

    // Transformations
    if settings.negative {
        args.push("-n".to_string());
    }
    if settings.flip_x {
        args.push("-x".to_string());
    }
    if settings.flip_y {
        args.push("-y".to_string());
    }

    let result = Command::new("ascii-image-converter")
        .arg(image_path)
        .args(&args)
        .output();

    match result {
        Ok(output) => {
            if output.status.success() {
                let ansi_content = String::from_utf8_lossy(&output.stdout).to_string();

                // Generate filename from image path
                let image_name = Path::new(image_path)
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("output");

                let save_dir = &settings.save_path;
                let filename = format!("{}/{}-ascii-art.ansi", save_dir, image_name);

                match fs::write(&filename, &ansi_content) {
                    Ok(_) => ConversionResult {
                        output: format!("Saved to {}", filename),
                        success: true,
                        error: None,
                    },
                    Err(e) => ConversionResult {
                        output: String::new(),
                        success: false,
                        error: Some(format!("Failed to write file: {}", e)),
                    },
                }
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                ConversionResult {
                    output: String::new(),
                    success: false,
                    error: Some(stderr),
                }
            }
        }
        Err(e) => ConversionResult {
            output: String::new(),
            success: false,
            error: Some(format!("Failed to execute command: {}", e)),
        },
    }
}
