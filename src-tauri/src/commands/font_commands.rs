use std::collections::BTreeSet;
use std::sync::OnceLock;

use font_kit::source::SystemSource;

use crate::error::WpdocError;

static FONT_CACHE: OnceLock<Vec<String>> = OnceLock::new();

#[tauri::command]
pub async fn get_system_fonts() -> Result<Vec<String>, WpdocError> {
    if let Some(cached) = FONT_CACHE.get() {
        return Ok(cached.clone());
    }

    let fonts = tauri::async_runtime::spawn_blocking(|| {
        let source = SystemSource::new();
        let families = source
            .all_families()
            .map_err(|e| WpdocError::Font(e.to_string()))?;

        let fonts: BTreeSet<String> = families
            .into_iter()
            .filter(|name| !name.starts_with('.'))
            .collect();

        Ok::<Vec<String>, WpdocError>(fonts.into_iter().collect())
    })
    .await
    .map_err(|e| WpdocError::Font(e.to_string()))??;

    Ok(FONT_CACHE.get_or_init(|| fonts).clone())
}
