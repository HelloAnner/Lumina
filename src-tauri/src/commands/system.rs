use tauri::State;
use serde::{Serialize, Deserialize};
use std::fs;
use std::path::PathBuf;

use crate::AppState;
use crate::models::ApiResponse;
use crate::commands::auth::verify_token;
use crate::utils::{app_data_dir, app_documents_dir};

#[derive(Debug, Serialize)]
pub struct SystemInfo {
    version: String,
    database_path: String,
    storage_path: String,
    platform: String,
}

#[tauri::command]
pub fn get_system_info(
    app_handle: tauri::AppHandle,
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<SystemInfo>, String> {
    let _user_id = verify_token(&token)?;
    let app_dir = app_data_dir(&app_handle);
    let docs_dir = app_documents_dir(&app_handle);

    Ok(ApiResponse::ok(SystemInfo {
        version: env!("CARGO_PKG_VERSION").to_string(),
        database_path: app_dir.join("lumina.db").to_string_lossy().to_string(),
        storage_path: docs_dir.join("storage").to_string_lossy().to_string(),
        platform: std::env::consts::OS.to_string(),
    }))
}

#[tauri::command]
pub async fn export_data(
    app_handle: tauri::AppHandle,
    state: State<'_, AppState>,
    token: String,
    export_path: String,
) -> Result<ApiResponse<String>, String> {
    let user_id = verify_token(&token)?;
    let db = state.db.clone();

    let export_path_result = crate::utils::run_blocking(move || {
        let conn = db.conn();

        // Export all user data to a JSON file
        let mut export = serde_json::Map::new();

        // Users
        let user_json: String = conn
            .query_row(
                "SELECT json_object('id', id, 'email', email, 'name', name, 'aggregate_schedule', aggregate_schedule, 'aggregate_cron', aggregate_cron, 'archive_retention_days', archive_retention_days, 'auto_archive_after_days', auto_archive_after_days, 'created_at', created_at) FROM users WHERE id = ?1",
                [&user_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        export.insert("user".to_string(), serde_json::from_str(&user_json).unwrap_or(serde_json::Value::Null));

        // Books
        let books_json: String = conn
            .query_row(
                "SELECT json_group_array(json_object('id', id, 'title', title, 'author', author, 'format', format, 'tags', tags, 'status', status, 'synopsis', synopsis, 'read_progress', read_progress, 'created_at', created_at)) FROM books WHERE user_id = ?1",
                [&user_id],
                |row| row.get(0),
            )
            .unwrap_or_else(|_| "[]".to_string());
        export.insert("books".to_string(), serde_json::from_str(&books_json).unwrap_or(serde_json::Value::Null));

        // Viewpoints
        let viewpoints_json: String = conn
            .query_row(
                "SELECT json_group_array(json_object('id', id, 'title', title, 'parent_id', parent_id, 'is_folder', is_folder, 'is_candidate', is_candidate, 'sort_order', sort_order, 'article_content', article_content, 'created_at', created_at)) FROM viewpoints WHERE user_id = ?1",
                [&user_id],
                |row| row.get(0),
            )
            .unwrap_or_else(|_| "[]".to_string());
        export.insert("viewpoints".to_string(), serde_json::from_str(&viewpoints_json).unwrap_or(serde_json::Value::Null));

        // Highlights
        let highlights_json: String = conn
            .query_row(
                "SELECT json_group_array(json_object('id', id, 'book_id', book_id, 'content', content, 'note', note, 'color', color, 'status', status, 'created_at', created_at)) FROM highlights WHERE user_id = ?1",
                [&user_id],
                |row| row.get(0),
            )
            .unwrap_or_else(|_| "[]".to_string());
        export.insert("highlights".to_string(), serde_json::from_str(&highlights_json).unwrap_or(serde_json::Value::Null));

        let export_data = serde_json::Value::Object(export);
        let json_str = serde_json::to_string_pretty(&export_data).map_err(|e| e.to_string())?;

        fs::write(&export_path, json_str).map_err(|e| e.to_string())?;

        Ok::<String, String>(export_path)
    })
    .await??;

    Ok(ApiResponse::ok(export_path_result))
}

#[tauri::command]
pub async fn import_data(
    state: State<'_, AppState>,
    token: String,
    import_path: String,
) -> Result<ApiResponse<bool>, String> {
    let _user_id = verify_token(&token)?;
    let db = state.db.clone();

    crate::utils::run_blocking(move || {
        let _conn = db.conn();

        let data = fs::read_to_string(&import_path).map_err(|e| e.to_string())?;
        let _import: serde_json::Value = serde_json::from_str(&data).map_err(|e| e.to_string())?;

        // TODO: Implement full data import
        // For now, return success

        Ok::<bool, String>(true)
    })
    .await??;

    Ok(ApiResponse::ok(true))
}
