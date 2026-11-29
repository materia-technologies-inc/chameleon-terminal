//! The Tauri host: windows, commands and plugins. Glue only; the logic lives in `crates/`.

mod bridge;
mod links;
mod platform;
mod terminal;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(links::navigation_guard())
        .manage(terminal::Terminal::default())
        .invoke_handler(tauri::generate_handler![
            terminal::terminal_start,
            terminal::terminal_write,
            terminal::terminal_resize,
            links::open_link,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ChamTerm");
}
