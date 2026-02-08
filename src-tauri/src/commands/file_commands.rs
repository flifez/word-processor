use crate::error::WpdocError;
use crate::models::document::DocumentMetadata;
use crate::models::styles::{DocDefaults, StyleDef};
use crate::services::{bundle_service, image_service};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize)]
pub struct DocumentResponse {
    pub content: Value,
    pub metadata: DocumentMetadata,
    pub file_path: String,
    pub doc_defaults: DocDefaults,
    pub styles: Vec<StyleDef>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SaveRequest {
    pub content: Value,
    pub file_path: String,
    pub title: String,
    pub authors: Vec<String>,
    pub word_count: u64,
    pub character_count: u64,
    pub doc_defaults: DocDefaults,
    pub styles: Vec<StyleDef>,
}

#[tauri::command]
pub fn new_document() -> Result<DocumentResponse, WpdocError> {
    let content = serde_json::json!({
        "type": "doc",
        "content": [
            { "type": "paragraph" }
        ]
    });
    let metadata = DocumentMetadata::default();

    Ok(DocumentResponse {
        content,
        metadata,
        file_path: String::new(),
        doc_defaults: DocDefaults::default(),
        styles: Vec::new(),
    })
}

#[tauri::command]
pub fn open_document(file_path: String) -> Result<DocumentResponse, WpdocError> {
    let path = PathBuf::from(&file_path);
    let bundle = bundle_service::open_bundle(&path)?;

    let (mut content, doc_defaults) = bundle_service::read_document(&bundle)?;
    let styles = bundle_service::read_styles(&bundle)?;
    let metadata = bundle_service::read_metadata(&bundle)?;

    // Resolve image paths to asset:// URLs
    image_service::resolve_image_paths(&mut content, &file_path);

    Ok(DocumentResponse {
        content,
        metadata,
        file_path,
        doc_defaults,
        styles,
    })
}

#[tauri::command]
pub fn save_document(request: SaveRequest) -> Result<DocumentResponse, WpdocError> {
    let path = PathBuf::from(&request.file_path);
    let bundle = if path.exists() {
        bundle_service::open_bundle(&path)?
    } else {
        bundle_service::create_bundle(&path)?
    };

    // Process images: extract data URIs, unresolve asset URLs
    let mut content = request.content.clone();
    image_service::extract_images(&bundle, &mut content)?;
    image_service::unresolve_image_paths(&mut content);

    // Write document and styles separately
    bundle_service::write_document(&bundle, &content, &request.doc_defaults)?;
    bundle_service::write_styles(&bundle, &request.styles)?;

    // Update metadata
    let mut metadata = bundle_service::read_metadata(&bundle)?;
    metadata.title = request.title;
    metadata.authors = request.authors;
    metadata.modified_at = Utc::now();
    metadata.word_count = request.word_count;
    metadata.character_count = request.character_count;
    bundle_service::write_metadata(&bundle, &metadata)?;

    // Return the document with resolved image paths for display
    let mut display_content = content;
    image_service::resolve_image_paths(&mut display_content, &request.file_path);

    Ok(DocumentResponse {
        content: display_content,
        metadata,
        file_path: request.file_path,
        doc_defaults: request.doc_defaults,
        styles: request.styles,
    })
}
