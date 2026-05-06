use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{Annotation, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Deserialize)]
pub struct CreateAnnotationRequest {
    viewpoint_id: String,
    mode: String,
    target_block_id: Option<String>,
    target_text: Option<String>,
    comment: String,
}

#[tauri::command]
pub fn list_annotations(
    state: State<'_, AppState>,
    token: String,
    viewpoint_id: Option<String>,
) -> Result<ApiResponse<Vec<Annotation>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut sql = "SELECT id, user_id, viewpoint_id, mode, target_block_id, target_text, comment, status, error_message, created_at, processed_at FROM annotations WHERE user_id = ?1".to_string();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(user_id.clone())];

    if let Some(vid) = &viewpoint_id {
        sql.push_str(" AND viewpoint_id = ?2");
        params.push(Box::new(vid.clone()));
    }

    sql.push_str(" ORDER BY created_at DESC");

    let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

    let annotations = stmt
        .query_map(param_refs.as_slice(), |row| {
            Ok(Annotation {
                id: row.get(0)?,
                user_id: row.get(1)?,
                viewpoint_id: row.get(2)?,
                mode: row.get(3)?,
                target_block_id: row.get(4).ok(),
                target_text: row.get(5).ok(),
                comment: row.get(6)?,
                status: row.get(7)?,
                error_message: row.get(8).ok(),
                created_at: row.get(9)?,
                processed_at: row.get(10).ok(),
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(annotations))
}

#[tauri::command]
pub fn create_annotation(
    state: State<'_, AppState>,
    token: String,
    request: CreateAnnotationRequest,
) -> Result<ApiResponse<Annotation>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO annotations (id, user_id, viewpoint_id, mode, target_block_id, target_text, comment, status, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'pending', ?8)",
        rusqlite::params![&id, &user_id, &request.viewpoint_id, &request.mode, &request.target_block_id, &request.target_text, &request.comment, &now],
    ).map_err(|e| e.to_string())?;

    let annotation = conn
        .query_row(
            "SELECT id, user_id, viewpoint_id, mode, target_block_id, target_text, comment, status, error_message, created_at, processed_at FROM annotations WHERE id = ?1",
            [&id],
            |row| {
                Ok(Annotation {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    viewpoint_id: row.get(2)?,
                    mode: row.get(3)?,
                    target_block_id: row.get(4).ok(),
                    target_text: row.get(5).ok(),
                    comment: row.get(6)?,
                    status: row.get(7)?,
                    error_message: row.get(8).ok(),
                    created_at: row.get(9)?,
                    processed_at: row.get(10).ok(),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(annotation))
}

#[tauri::command]
pub fn delete_annotation(
    state: State<'_, AppState>,
    token: String,
    annotation_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM annotations WHERE id = ?1 AND user_id = ?2",
        [&annotation_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}
