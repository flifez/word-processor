use crate::error::WpdocError;
use crate::models::wpdoc::WpdocBundle;
use base64::Engine;
use serde_json::Value;
use std::collections::HashSet;

/// Scan TipTap JSON for data-URI images, extract them to the bundle's Assets/Images/,
/// and replace the src with relative paths. Uses original filenames with collision handling.
pub fn extract_images(bundle: &WpdocBundle, json: &mut Value) -> Result<(), WpdocError> {
    // Collect existing filenames to avoid collisions
    let mut used_names = HashSet::new();
    if bundle.images_dir().exists() {
        if let Ok(entries) = std::fs::read_dir(bundle.images_dir()) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    used_names.insert(name.to_string());
                }
            }
        }
    }
    extract_images_recursive(bundle, json, &mut used_names)
}

fn extract_images_recursive(
    bundle: &WpdocBundle,
    node: &mut Value,
    used_names: &mut HashSet<String>,
) -> Result<(), WpdocError> {
    if let Some(obj) = node.as_object_mut() {
        let is_image = obj
            .get("type")
            .and_then(|v| v.as_str())
            .is_some_and(|t| t == "image");

        if is_image {
            if let Some(attrs) = obj.get_mut("attrs").and_then(|v| v.as_object_mut()) {
                if let Some(src) = attrs.get("src").and_then(|v| v.as_str()).map(String::from) {
                    if src.starts_with("data:") {
                        let (ext, data) = parse_data_uri(&src)?;
                        let filename = unique_filename("image", &ext, used_names);

                        let images_dir = bundle.images_dir();
                        std::fs::create_dir_all(&images_dir)?;
                        std::fs::write(images_dir.join(&filename), &data)?;
                        used_names.insert(filename.clone());

                        attrs.insert(
                            "src".to_string(),
                            Value::String(format!("assets/images/{}", filename)),
                        );
                    }
                }
            }
        }

        // Recurse into content
        if let Some(content) = obj.get_mut("content").and_then(|v| v.as_array_mut()) {
            for child in content.iter_mut() {
                extract_images_recursive(bundle, child, used_names)?;
            }
        }
    }

    Ok(())
}

/// On load, convert relative image paths back to asset:// URLs for the webview.
pub fn resolve_image_paths(json: &mut Value, bundle_path: &str) {
    resolve_paths_recursive(json, bundle_path);
}

fn resolve_paths_recursive(node: &mut Value, bundle_path: &str) {
    if let Some(obj) = node.as_object_mut() {
        let is_image = obj
            .get("type")
            .and_then(|v| v.as_str())
            .is_some_and(|t| t == "image");

        if is_image {
            if let Some(attrs) = obj.get_mut("attrs").and_then(|v| v.as_object_mut()) {
                if let Some(src) = attrs.get("src").and_then(|v| v.as_str()).map(String::from) {
                    if src.starts_with("assets/images/") {
                        let abs_path = format!("{}/{}", bundle_path, src);
                        let asset_url =
                            format!("asset://localhost/{}", urlencoded_path(&abs_path));
                        attrs.insert("src".to_string(), Value::String(asset_url));
                    }
                }
            }
        }

        if let Some(content) = obj.get_mut("content").and_then(|v| v.as_array_mut()) {
            for child in content.iter_mut() {
                resolve_paths_recursive(child, bundle_path);
            }
        }
    }
}

/// Convert asset:// URLs back to relative paths for saving.
pub fn unresolve_image_paths(json: &mut Value) {
    unresolve_paths_recursive(json);
}

fn unresolve_paths_recursive(node: &mut Value) {
    if let Some(obj) = node.as_object_mut() {
        let is_image = obj
            .get("type")
            .and_then(|v| v.as_str())
            .is_some_and(|t| t == "image");

        if is_image {
            if let Some(attrs) = obj.get_mut("attrs").and_then(|v| v.as_object_mut()) {
                if let Some(src) = attrs.get("src").and_then(|v| v.as_str()).map(String::from) {
                    if src.starts_with("asset://") {
                        if let Some(idx) = src.find("assets/images/") {
                            let relative = &src[idx..];
                            let decoded = urldecoded_path(relative);
                            attrs.insert("src".to_string(), Value::String(decoded));
                        }
                    }
                }
            }
        }

        if let Some(content) = obj.get_mut("content").and_then(|v| v.as_array_mut()) {
            for child in content.iter_mut() {
                unresolve_paths_recursive(child);
            }
        }
    }
}

/// Generate a unique filename: "image.png", "image-2.png", "image-3.png", etc.
fn unique_filename(stem: &str, ext: &str, used: &HashSet<String>) -> String {
    let candidate = format!("{}.{}", stem, ext);
    if !used.contains(&candidate) {
        return candidate;
    }
    let mut counter = 2;
    loop {
        let candidate = format!("{}-{}.{}", stem, counter, ext);
        if !used.contains(&candidate) {
            return candidate;
        }
        counter += 1;
    }
}

/// Find a unique name for an embedded image file, preserving the original stem.
pub fn find_unique_name(
    dir: &std::path::Path,
    stem: &str,
    ext: &str,
) -> String {
    let candidate = format!("{}.{}", stem, ext);
    if !dir.join(&candidate).exists() {
        return candidate;
    }
    let mut counter = 2;
    loop {
        let candidate = format!("{}-{}.{}", stem, counter, ext);
        if !dir.join(&candidate).exists() {
            return candidate;
        }
        counter += 1;
    }
}

fn parse_data_uri(uri: &str) -> Result<(String, Vec<u8>), WpdocError> {
    let rest = uri
        .strip_prefix("data:")
        .ok_or_else(|| WpdocError::Image("Invalid data URI".to_string()))?;

    let (mime_part, data_part) = rest
        .split_once(",")
        .ok_or_else(|| WpdocError::Image("Invalid data URI: no comma".to_string()))?;

    let ext = if mime_part.contains("png") {
        "png"
    } else if mime_part.contains("jpeg") || mime_part.contains("jpg") {
        "jpg"
    } else if mime_part.contains("gif") {
        "gif"
    } else if mime_part.contains("webp") {
        "webp"
    } else if mime_part.contains("svg") {
        "svg"
    } else {
        "png" // default
    };

    let data = base64::engine::general_purpose::STANDARD
        .decode(data_part)
        .map_err(|e| WpdocError::Image(format!("Base64 decode error: {}", e)))?;

    Ok((ext.to_string(), data))
}

fn urlencoded_path(path: &str) -> String {
    path.replace(' ', "%20")
}

fn urldecoded_path(path: &str) -> String {
    path.replace("%20", " ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unique_filename() {
        let mut used = HashSet::new();
        assert_eq!(unique_filename("image", "png", &used), "image.png");

        used.insert("image.png".to_string());
        assert_eq!(unique_filename("image", "png", &used), "image-2.png");

        used.insert("image-2.png".to_string());
        assert_eq!(unique_filename("image", "png", &used), "image-3.png");
    }

    #[test]
    fn test_unique_filename_different_ext() {
        let mut used = HashSet::new();
        used.insert("image.png".to_string());
        assert_eq!(unique_filename("image", "jpg", &used), "image.jpg");
    }
}
