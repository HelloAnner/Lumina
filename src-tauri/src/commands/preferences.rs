use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{ReaderSettings, ApiResponse};
use crate::commands::auth::verify_token;

#[derive(Debug, Deserialize)]
pub struct UpdateReaderSettingsRequest {
    font_size: Option<i64>,
    line_height: Option<f64>,
    font_family: Option<String>,
    theme: Option<String>,
    navigation_mode: Option<String>,
    translation_view: Option<String>,
    highlight_shortcuts: Option<serde_json::Value>,
    keyboard_shortcuts: Option<serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UiPreferences {
    sidebar_collapsed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    reader_layout: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_opened_book_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    last_opened_article_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    custom: Option<serde_json::Value>,
}

#[tauri::command]
pub fn get_reader_settings(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<ReaderSettings>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let settings = conn
        .query_row(
            "SELECT user_id, font_size, line_height, font_family, theme, navigation_mode, translation_view, highlight_shortcuts, keyboard_shortcuts FROM reader_settings WHERE user_id = ?1",
            [&user_id],
            |row| {
                let hs: Option<String> = row.get(7).ok();
                let ks: Option<String> = row.get(8).ok();
                Ok(ReaderSettings {
                    user_id: row.get(0)?,
                    font_size: row.get(1)?,
                    line_height: row.get(2)?,
                    font_family: row.get(3)?,
                    theme: row.get(4)?,
                    navigation_mode: row.get(5)?,
                    translation_view: row.get(6)?,
                    highlight_shortcuts: hs.and_then(|s| serde_json::from_str(&s).ok()),
                    keyboard_shortcuts: ks.and_then(|s| serde_json::from_str(&s).ok()),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(settings))
}

#[tauri::command]
pub fn set_reader_settings(
    state: State<'_, AppState>,
    token: String,
    request: UpdateReaderSettingsRequest,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let existing: bool = conn
        .query_row(
            "SELECT 1 FROM reader_settings WHERE user_id = ?1",
            [&user_id],
            |_| Ok(true),
        )
        .unwrap_or(false);

    if !existing {
        conn.execute(
            "INSERT INTO reader_settings (user_id, font_size, line_height, font_family, theme, navigation_mode, translation_view) VALUES (?1, 16, 1.6, 'system', 'day', 'horizontal', 'original')",
            [&user_id],
        ).map_err(|e| e.to_string())?;
    }

    if let Some(font_size) = request.font_size {
        conn.execute("UPDATE reader_settings SET font_size = ?1 WHERE user_id = ?2", rusqlite::params![font_size, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(line_height) = request.line_height {
        conn.execute("UPDATE reader_settings SET line_height = ?1 WHERE user_id = ?2", rusqlite::params![line_height, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(font_family) = &request.font_family {
        conn.execute("UPDATE reader_settings SET font_family = ?1 WHERE user_id = ?2", rusqlite::params![font_family, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(theme) = &request.theme {
        conn.execute("UPDATE reader_settings SET theme = ?1 WHERE user_id = ?2", rusqlite::params![theme, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(navigation_mode) = &request.navigation_mode {
        conn.execute("UPDATE reader_settings SET navigation_mode = ?1 WHERE user_id = ?2", rusqlite::params![navigation_mode, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(translation_view) = &request.translation_view {
        conn.execute("UPDATE reader_settings SET translation_view = ?1 WHERE user_id = ?2", rusqlite::params![translation_view, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(hs) = &request.highlight_shortcuts {
        conn.execute("UPDATE reader_settings SET highlight_shortcuts = ?1 WHERE user_id = ?2", rusqlite::params![serde_json::to_string(hs).unwrap(), &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(ks) = &request.keyboard_shortcuts {
        conn.execute("UPDATE reader_settings SET keyboard_shortcuts = ?1 WHERE user_id = ?2", rusqlite::params![serde_json::to_string(ks).unwrap(), &user_id])
            .map_err(|e| e.to_string())?;
    }

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn get_ui_preferences(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<UiPreferences>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let prefs = conn
        .query_row(
            "SELECT sidebar_collapsed, reader_layout, last_opened_book_id, last_opened_article_id, custom FROM ui_preferences WHERE user_id = ?1",
            [&user_id],
            |row| {
                let custom_str: Option<String> = row.get(4).ok();
                Ok(UiPreferences {
                    sidebar_collapsed: row.get::<_, i64>(0)? != 0,
                    reader_layout: row.get(1).ok(),
                    last_opened_book_id: row.get(2).ok(),
                    last_opened_article_id: row.get(3).ok(),
                    custom: custom_str.and_then(|s| serde_json::from_str(&s).ok()),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(prefs))
}

#[derive(Debug, Deserialize)]
pub struct UpdateUiPreferencesRequest {
    sidebar_collapsed: Option<bool>,
    reader_layout: Option<String>,
    last_opened_book_id: Option<String>,
    last_opened_article_id: Option<String>,
    custom: Option<serde_json::Value>,
}

#[tauri::command]
pub fn set_ui_preferences(
    state: State<'_, AppState>,
    token: String,
    request: UpdateUiPreferencesRequest,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let existing: bool = conn
        .query_row(
            "SELECT 1 FROM ui_preferences WHERE user_id = ?1",
            [&user_id],
            |_| Ok(true),
        )
        .unwrap_or(false);

    if !existing {
        conn.execute(
            "INSERT INTO ui_preferences (user_id, sidebar_collapsed) VALUES (?1, 0)",
            [&user_id],
        ).map_err(|e| e.to_string())?;
    }

    if let Some(collapsed) = request.sidebar_collapsed {
        conn.execute("UPDATE ui_preferences SET sidebar_collapsed = ?1 WHERE user_id = ?2", rusqlite::params![collapsed as i64, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(layout) = &request.reader_layout {
        conn.execute("UPDATE ui_preferences SET reader_layout = ?1 WHERE user_id = ?2", rusqlite::params![layout, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(book_id) = &request.last_opened_book_id {
        conn.execute("UPDATE ui_preferences SET last_opened_book_id = ?1 WHERE user_id = ?2", rusqlite::params![book_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(article_id) = &request.last_opened_article_id {
        conn.execute("UPDATE ui_preferences SET last_opened_article_id = ?1 WHERE user_id = ?2", rusqlite::params![article_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(custom) = &request.custom {
        conn.execute("UPDATE ui_preferences SET custom = ?1 WHERE user_id = ?2", rusqlite::params![serde_json::to_string(custom).unwrap(), &user_id])
            .map_err(|e| e.to_string())?;
    }

    Ok(ApiResponse::ok(true))
}
