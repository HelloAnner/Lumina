use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{Viewpoint, NoteBlock, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Deserialize)]
pub struct CreateViewpointRequest {
    title: String,
    parent_id: Option<String>,
    is_folder: bool,
    is_candidate: bool,
    sort_order: i64,
}

#[derive(Debug, Deserialize)]
pub struct UpdateViewpointRequest {
    title: Option<String>,
    parent_id: Option<String>,
    is_folder: Option<bool>,
    is_candidate: Option<bool>,
    sort_order: Option<i64>,
    related_book_ids: Option<Vec<String>>,
    article_content: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ViewpointBlocksResponse {
    blocks: Vec<NoteBlock>,
}

#[tauri::command]
pub fn list_viewpoints(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<Viewpoint>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, title, parent_id, is_folder, is_candidate, sort_order, highlight_count, article_content, related_book_ids, last_synthesized_at, created_at FROM viewpoints WHERE user_id = ?1 ORDER BY sort_order, created_at DESC")
        .map_err(|e| e.to_string())?;

    let viewpoints = stmt
        .query_map([&user_id], |row| {
            let related_ids_str: String = row.get(9)?;
            Ok(Viewpoint {
                id: row.get(0)?,
                user_id: row.get(1)?,
                title: row.get(2)?,
                parent_id: row.get(3).ok(),
                is_folder: row.get::<_, i64>(4)? != 0,
                is_candidate: row.get::<_, i64>(5)? != 0,
                sort_order: row.get(6)?,
                highlight_count: row.get(7)?,
                article_content: row.get(8)?,
                article_blocks: None,
                related_book_ids: serde_json::from_str(&related_ids_str).unwrap_or_default(),
                last_synthesized_at: row.get(10).ok(),
                created_at: row.get(11)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(viewpoints))
}

#[tauri::command]
pub fn get_viewpoint(
    state: State<'_, AppState>,
    token: String,
    viewpoint_id: String,
) -> Result<ApiResponse<Viewpoint>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let viewpoint = conn
        .query_row(
            "SELECT id, user_id, title, parent_id, is_folder, is_candidate, sort_order, highlight_count, article_content, related_book_ids, last_synthesized_at, created_at FROM viewpoints WHERE id = ?1 AND user_id = ?2",
            [&viewpoint_id, &user_id],
            |row| {
                let related_ids_str: String = row.get(9)?;
                Ok(Viewpoint {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    title: row.get(2)?,
                    parent_id: row.get(3).ok(),
                    is_folder: row.get::<_, i64>(4)? != 0,
                    is_candidate: row.get::<_, i64>(5)? != 0,
                    sort_order: row.get(6)?,
                    highlight_count: row.get(7)?,
                    article_content: row.get(8)?,
                    article_blocks: None,
                    related_book_ids: serde_json::from_str(&related_ids_str).unwrap_or_default(),
                    last_synthesized_at: row.get(10).ok(),
                    created_at: row.get(11)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(viewpoint))
}

#[tauri::command]
pub fn create_viewpoint(
    state: State<'_, AppState>,
    token: String,
    request: CreateViewpointRequest,
) -> Result<ApiResponse<Viewpoint>, String> {
    let user_id = verify_token(&token)?;
    let id = generate_id();
    let now = now_iso();
    {
        let conn = state.db.conn();
        conn.execute(
            "INSERT INTO viewpoints (id, user_id, title, parent_id, is_folder, is_candidate, sort_order, highlight_count, article_content, related_book_ids, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, '', '[]', ?8)",
            rusqlite::params![
                &id, &user_id, &request.title, &request.parent_id, request.is_folder as i64, request.is_candidate as i64, request.sort_order, &now,
            ],
        ).map_err(|e| e.to_string())?;
    }

    get_viewpoint(state, token, id)
}

#[tauri::command]
pub fn update_viewpoint(
    state: State<'_, AppState>,
    token: String,
    viewpoint_id: String,
    request: UpdateViewpointRequest,
) -> Result<ApiResponse<Viewpoint>, String> {
    let user_id = verify_token(&token)?;
    {
        let conn = state.db.conn();
        if let Some(title) = &request.title {
            conn.execute("UPDATE viewpoints SET title = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![title, &viewpoint_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(parent_id) = &request.parent_id {
            conn.execute("UPDATE viewpoints SET parent_id = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![parent_id, &viewpoint_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(is_folder) = request.is_folder {
            conn.execute("UPDATE viewpoints SET is_folder = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![is_folder as i64, &viewpoint_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(is_candidate) = request.is_candidate {
            conn.execute("UPDATE viewpoints SET is_candidate = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![is_candidate as i64, &viewpoint_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(sort_order) = request.sort_order {
            conn.execute("UPDATE viewpoints SET sort_order = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![sort_order, &viewpoint_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(related_book_ids) = &request.related_book_ids {
            conn.execute("UPDATE viewpoints SET related_book_ids = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![serde_json::to_string(related_book_ids).unwrap(), &viewpoint_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(article_content) = &request.article_content {
            conn.execute("UPDATE viewpoints SET article_content = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![article_content, &viewpoint_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
    }

    get_viewpoint(state, token, viewpoint_id)
}

#[tauri::command]
pub fn delete_viewpoint(
    state: State<'_, AppState>,
    token: String,
    viewpoint_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM viewpoints WHERE id = ?1 AND user_id = ?2",
        [&viewpoint_id, &user_id],
    ).map_err(|e| e.to_string())?;

    // Also delete blocks
    conn.execute(
        "DELETE FROM viewpoint_blocks WHERE viewpoint_id = ?1 AND user_id = ?2",
        [&viewpoint_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn get_viewpoint_blocks(
    state: State<'_, AppState>,
    token: String,
    viewpoint_id: String,
) -> Result<ApiResponse<Vec<NoteBlock>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let blocks_str: Option<String> = conn
        .query_row(
            "SELECT blocks FROM viewpoint_blocks WHERE viewpoint_id = ?1 AND user_id = ?2",
            [&viewpoint_id, &user_id],
            |row| row.get(0),
        )
        .ok();

    let blocks = match blocks_str {
        Some(s) => serde_json::from_str(&s).unwrap_or_default(),
        None => {
            // Fallback to inline blocks from viewpoints table (legacy)
            conn.query_row(
                "SELECT article_blocks FROM viewpoints WHERE id = ?1 AND user_id = ?2",
                [&viewpoint_id, &user_id],
                |row| {
                    let s: Option<String> = row.get(0).ok();
                    Ok(s.and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default())
                },
            )
            .unwrap_or_default()
        }
    };

    Ok(ApiResponse::ok(blocks))
}

#[tauri::command]
pub fn update_viewpoint_blocks(
    state: State<'_, AppState>,
    token: String,
    viewpoint_id: String,
    blocks: Vec<NoteBlock>,
) -> Result<ApiResponse<Vec<NoteBlock>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let blocks_json = serde_json::to_string(&blocks).map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO viewpoint_blocks (user_id, viewpoint_id, blocks) VALUES (?1, ?2, ?3)
         ON CONFLICT(user_id, viewpoint_id) DO UPDATE SET blocks = excluded.blocks",
        rusqlite::params![&user_id, &viewpoint_id, &blocks_json],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(blocks))
}
