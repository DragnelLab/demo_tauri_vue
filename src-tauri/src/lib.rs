#[tauri::command]
fn saludar(nombre: &str) -> String {
    format!("¡Hola, {}! Respuesta generada desde el backend de Rust.", nombre)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![saludar])
        .run(tauri::generate_context!())
        .expect("error al ejecutar la aplicación Tauri");
}