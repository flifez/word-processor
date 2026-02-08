use serde::Serialize;

#[derive(Debug, thiserror::Error)]
pub enum WpdocError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("XML error: {0}")]
    Xml(String),

    #[error("Bundle error: {0}")]
    Bundle(String),

    #[error("Image error: {0}")]
    Image(String),

    #[error("Base64 decode error: {0}")]
    Base64(#[from] base64::DecodeError),

    #[error("Font error: {0}")]
    Font(String),
}

impl Serialize for WpdocError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}
