use crate::error::WpdocError;
use crate::models::document::DocumentMetadata;
use crate::models::styles::{DocDefaults, StyleDef};
use crate::models::wpdoc::WpdocBundle;
use crate::services::xml_service;
use chrono::{DateTime, Utc};
use serde_json::Value;
use std::fs;
use std::path::Path;

/// Create a new .wpdoc bundle directory with default structure.
pub fn create_bundle(path: &Path) -> Result<WpdocBundle, WpdocError> {
    let bundle = WpdocBundle::new(path.to_path_buf());

    // Create directory structure
    fs::create_dir_all(bundle.images_dir())?;

    // Write default empty document
    let default_doc = serde_json::json!({
        "type": "doc",
        "content": [
            { "type": "paragraph" }
        ]
    });
    let doc_defaults = DocDefaults::default();
    write_document(&bundle, &default_doc, &doc_defaults)?;

    // Write empty styles
    write_styles(&bundle, &[])?;

    // Write default metadata
    let metadata = DocumentMetadata::default();
    write_metadata(&bundle, &metadata)?;

    Ok(bundle)
}

/// Open an existing .wpdoc bundle.
pub fn open_bundle(path: &Path) -> Result<WpdocBundle, WpdocError> {
    if !path.exists() {
        return Err(WpdocError::Bundle(format!(
            "Bundle does not exist: {}",
            path.display()
        )));
    }
    if !path.is_dir() {
        return Err(WpdocError::Bundle(format!(
            "Path is not a directory bundle: {}",
            path.display()
        )));
    }

    let bundle = WpdocBundle::new(path.to_path_buf());

    if !bundle.document_xml_path().exists() {
        return Err(WpdocError::Bundle(
            "Bundle missing Document.xml".to_string(),
        ));
    }

    Ok(bundle)
}

/// Read Document.xml and convert to TipTap JSON, returning doc defaults.
pub fn read_document(bundle: &WpdocBundle) -> Result<(Value, DocDefaults), WpdocError> {
    let xml = fs::read_to_string(bundle.document_xml_path())?;
    xml_service::xml_to_tiptap_json(&xml)
}

/// Convert TipTap JSON to XML and write to Document.xml.
pub fn write_document(
    bundle: &WpdocBundle,
    json: &Value,
    doc_defaults: &DocDefaults,
) -> Result<(), WpdocError> {
    let xml = xml_service::tiptap_json_to_xml(json, doc_defaults)?;
    fs::write(bundle.document_xml_path(), xml)?;
    Ok(())
}

/// Read Styles.xml and parse into StyleDef list.
pub fn read_styles(bundle: &WpdocBundle) -> Result<Vec<StyleDef>, WpdocError> {
    let path = bundle.styles_xml_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let xml = fs::read_to_string(path)?;
    xml_service::xml_to_styles(&xml)
}

/// Write styles to Styles.xml.
pub fn write_styles(bundle: &WpdocBundle, styles: &[StyleDef]) -> Result<(), WpdocError> {
    let xml = xml_service::styles_to_xml(styles)?;
    fs::write(bundle.styles_xml_path(), xml)?;
    Ok(())
}

/// Read Info.plist metadata.
pub fn read_metadata(bundle: &WpdocBundle) -> Result<DocumentMetadata, WpdocError> {
    let path = bundle.info_plist_path();
    if !path.exists() {
        return Ok(DocumentMetadata::default());
    }

    let dict: plist::Dictionary = plist::from_file(&path)
        .map_err(|e| WpdocError::Bundle(format!("Failed to read Info.plist: {}", e)))?;

    let title = dict
        .get("kMDItemTitle")
        .and_then(|v| v.as_string())
        .unwrap_or("Untitled")
        .to_string();

    let authors = dict
        .get("kMDItemAuthors")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_string().map(String::from))
                .collect()
        })
        .unwrap_or_default();

    let creator = dict
        .get("kMDItemCreator")
        .and_then(|v| v.as_string())
        .unwrap_or("WordProcessor")
        .to_string();

    let created_at = dict
        .get("kMDItemContentCreationDate")
        .and_then(|v| v.as_date())
        .map(|d| {
            let st: std::time::SystemTime = d.into();
            DateTime::<Utc>::from(st)
        })
        .unwrap_or_else(Utc::now);

    let modified_at = dict
        .get("kMDItemContentModificationDate")
        .and_then(|v| v.as_date())
        .map(|d| {
            let st: std::time::SystemTime = d.into();
            DateTime::<Utc>::from(st)
        })
        .unwrap_or_else(Utc::now);

    let word_count = dict
        .get("WordCount")
        .and_then(|v| v.as_unsigned_integer())
        .unwrap_or(0);

    let character_count = dict
        .get("CharacterCount")
        .and_then(|v| v.as_unsigned_integer())
        .unwrap_or(0);

    Ok(DocumentMetadata {
        title,
        authors,
        creator,
        created_at,
        modified_at,
        word_count,
        character_count,
    })
}

/// Write metadata as Info.plist with kMDItem keys.
pub fn write_metadata(
    bundle: &WpdocBundle,
    metadata: &DocumentMetadata,
) -> Result<(), WpdocError> {
    let mut dict = plist::Dictionary::new();

    dict.insert(
        "kMDItemTitle".to_string(),
        plist::Value::String(metadata.title.clone()),
    );

    let authors_array: Vec<plist::Value> = metadata
        .authors
        .iter()
        .map(|a| plist::Value::String(a.clone()))
        .collect();
    dict.insert(
        "kMDItemAuthors".to_string(),
        plist::Value::Array(authors_array),
    );

    dict.insert(
        "kMDItemCreator".to_string(),
        plist::Value::String(metadata.creator.clone()),
    );

    let created_st: std::time::SystemTime = metadata.created_at.into();
    dict.insert(
        "kMDItemContentCreationDate".to_string(),
        plist::Value::Date(created_st.into()),
    );

    let modified_st: std::time::SystemTime = metadata.modified_at.into();
    dict.insert(
        "kMDItemContentModificationDate".to_string(),
        plist::Value::Date(modified_st.into()),
    );

    dict.insert(
        "WordCount".to_string(),
        plist::Value::Integer(metadata.word_count.into()),
    );

    dict.insert(
        "CharacterCount".to_string(),
        plist::Value::Integer(metadata.character_count.into()),
    );

    plist::to_file_xml(bundle.info_plist_path(), &dict)
        .map_err(|e| WpdocError::Bundle(format!("Failed to write Info.plist: {}", e)))?;

    Ok(())
}

/// Add an image file to the bundle's Assets/Images/ directory.
pub fn add_image(bundle: &WpdocBundle, filename: &str, data: &[u8]) -> Result<String, WpdocError> {
    let images_dir = bundle.images_dir();
    fs::create_dir_all(&images_dir)?;
    let image_path = images_dir.join(filename);
    fs::write(&image_path, data)?;
    Ok(format!("assets/images/{}", filename))
}

/// Get image data from the bundle.
pub fn get_image(bundle: &WpdocBundle, filename: &str) -> Result<Vec<u8>, WpdocError> {
    let image_path = bundle.images_dir().join(filename);
    if !image_path.exists() {
        return Err(WpdocError::Image(format!(
            "Image not found: {}",
            filename
        )));
    }
    Ok(fs::read(image_path)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_plist_metadata_roundtrip() {
        let dir = TempDir::new().unwrap();
        let bundle_path = dir.path().join("test.wpdoc");
        fs::create_dir_all(&bundle_path).unwrap();

        let bundle = WpdocBundle::new(bundle_path);

        let metadata = DocumentMetadata {
            title: "Test Doc".to_string(),
            authors: vec!["Alice".to_string(), "Bob".to_string()],
            creator: "WordProcessor".to_string(),
            created_at: Utc::now(),
            modified_at: Utc::now(),
            word_count: 42,
            character_count: 256,
        };

        write_metadata(&bundle, &metadata).unwrap();
        let loaded = read_metadata(&bundle).unwrap();

        assert_eq!(loaded.title, "Test Doc");
        assert_eq!(loaded.authors, vec!["Alice", "Bob"]);
        assert_eq!(loaded.creator, "WordProcessor");
        assert_eq!(loaded.word_count, 42);
        assert_eq!(loaded.character_count, 256);
    }
}
