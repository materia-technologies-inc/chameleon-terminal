//! The Tauri host: windows, commands and plugins. Glue only; the logic lives in `crates/`.

mod bridge;
mod terminal;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(terminal::Terminal::default())
        .invoke_handler(tauri::generate_handler![
            terminal::terminal_start,
            terminal::terminal_write,
            terminal::terminal_resize,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ChamTerm");
}
