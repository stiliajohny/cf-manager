use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/**
 * Get the app data directory for storing tunnel configs and settings
 */
pub fn get_app_data_dir(app: &AppHandle) -> anyhow::Result<PathBuf> {
    // In Tauri v2, we use the app data directory
    use tauri::path::BaseDirectory;
    let app_data = app.path()
        .resolve("", BaseDirectory::AppData)
        .map_err(|e| anyhow::anyhow!("Failed to get app data directory: {}", e))?;
    std::fs::create_dir_all(&app_data)?;
    Ok(app_data)
}

/**
 * Get the tunnels directory path
 */
pub fn get_tunnels_dir(app: &AppHandle) -> anyhow::Result<PathBuf> {
    let app_data = get_app_data_dir(app)?;
    let tunnels_dir = app_data.join("tunnels");
    std::fs::create_dir_all(&tunnels_dir)?;
    Ok(tunnels_dir)
}

