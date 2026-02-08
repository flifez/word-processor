mod commands;
mod error;
mod models;
mod services;

use commands::{file_commands, font_commands, image_commands};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            file_commands::new_document,
            file_commands::open_document,
            file_commands::save_document,
            image_commands::embed_image,
            image_commands::get_image,
            font_commands::get_system_fonts,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
