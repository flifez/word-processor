use crate::error::WpdocError;
use crate::services::{bundle_service, image_service};
use base64::Engine;
use std::path::PathBuf;

#[tauri::command]
pub fn embed_image(file_path: String, image_path: String) -> Result<String, WpdocError> {
    let bundle_path = PathBuf::from(&file_path);
    let bundle = bundle_service::open_bundle(&bundle_path)?;

    let image_data = std::fs::read(&image_path)?;
    let source = std::path::Path::new(&image_path);
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let ext = source
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png");

    let filename = image_service::find_unique_name(&bundle.images_dir(), stem, ext);
    let relative_path = bundle_service::add_image(&bundle, &filename, &image_data)?;

    // Return asset:// URL for display
    let abs_path = format!("{}/{}", file_path, relative_path);
    let asset_url = format!("asset://localhost/{}", abs_path.replace(' ', "%20"));

    Ok(asset_url)
}

#[tauri::command]
pub fn get_image(file_path: String, image_name: String) -> Result<String, WpdocError> {
    let bundle_path = PathBuf::from(&file_path);
    let bundle = bundle_service::open_bundle(&bundle_path)?;

    let data = bundle_service::get_image(&bundle, &image_name)?;
    let base64 = base64::engine::general_purpose::STANDARD.encode(&data);

    let ext = std::path::Path::new(&image_name)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png");
    let mime = match ext {
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        _ => "image/png",
    };

    Ok(format!("data:{};base64,{}", mime, base64))
}
