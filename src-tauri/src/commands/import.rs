use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{ImportSource, ImportJob, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Deserialize)]
pub struct CreateImportSourceRequest {
    type_: String,
    name: String,
    path: String,
    exclude_patterns: Vec<String>,
}

#[tauri::command]
pub fn list_import_sources(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<ImportSource>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, type, name, path, exclude_patterns, last_sync_at, created_at FROM import_sources WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let mut sources = stmt
        .query_map([&user_id], |row| {
            let patterns_str: String = row.get(5)?;
            Ok(ImportSource {
                id: row.get(0)?,
                user_id: row.get(1)?,
                type_: row.get(2)?,
                name: row.get(3)?,
                path: row.get(4)?,
                exclude_patterns: serde_json::from_str(&patterns_str).unwrap_or_default(),
                last_sync_at: row.get(6).ok(),
                created_at: row.get(7)?,
                stats: None,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    // 计算每个导入来源的统计
    for source in &mut sources {
        let note_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM imported_notes WHERE user_id = ?1 AND source_id = ?2",
                rusqlite::params![&user_id, &source.id],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let image_count: i64 = conn
            .query_row(
                "SELECT COALESCE(SUM(LENGTH(image_keys) - LENGTH(REPLACE(image_keys, ',', '')) + 1), 0) FROM imported_notes WHERE user_id = ?1 AND source_id = ?2",
                rusqlite::params![&user_id, &source.id],
                |row| row.get(0),
            )
            .unwrap_or(0);

        let viewpoint_count: i64 = conn
            .query_row(
                "SELECT COUNT(DISTINCT viewpoint_id) FROM note_viewpoint_links WHERE note_id IN (SELECT id FROM imported_notes WHERE user_id = ?1 AND source_id = ?2)",
                rusqlite::params![&user_id, &source.id],
                |row| row.get(0),
            )
            .unwrap_or(0);

        source.stats = Some(crate::models::ImportSourceStats {
            note_count,
            image_count,
            viewpoint_count,
        });
    }

    Ok(ApiResponse::ok(sources))
}

#[tauri::command]
pub fn create_import_source(
    state: State<'_, AppState>,
    token: String,
    request: CreateImportSourceRequest,
) -> Result<ApiResponse<ImportSource>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO import_sources (id, user_id, type, name, path, exclude_patterns, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![&id, &user_id, &request.type_, &request.name, &request.path, serde_json::to_string(&request.exclude_patterns).unwrap(), &now],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(ImportSource {
        id,
        user_id,
        type_: request.type_,
        name: request.name,
        path: request.path,
        exclude_patterns: request.exclude_patterns,
        last_sync_at: None,
        created_at: now,
        stats: Some(crate::models::ImportSourceStats {
            note_count: 0,
            image_count: 0,
            viewpoint_count: 0,
        }),
    }))
}

#[tauri::command]
pub fn delete_import_source(
    state: State<'_, AppState>,
    token: String,
    source_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM import_sources WHERE id = ?1 AND user_id = ?2",
        [&source_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn start_import(
    state: State<'_, AppState>,
    token: String,
    source_id: String,
) -> Result<ApiResponse<ImportJob>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO import_jobs (id, user_id, source_id, status, stage, started_at) VALUES (?1, ?2, ?3, 'running', 'scanning', ?4)",
        [&id, &user_id, &source_id, &now],
    ).map_err(|e| e.to_string())?;

    // TODO: Spawn background import task
    // For now, mark as done
    conn.execute(
        "UPDATE import_jobs SET status = 'done', stage = 'linking', finished_at = ?1 WHERE id = ?2",
        [&now, &id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(ImportJob {
        id,
        user_id,
        source_id,
        status: "done".to_string(),
        stage: "linking".to_string(),
        progress: crate::models::ImportProgress::default(),
        result: Some(crate::models::ImportResult {
            imported_notes: 0,
            imported_images: 0,
            new_viewpoints: 0,
            linked_viewpoints: 0,
        }),
        error_message: None,
        started_at: now.clone(),
        finished_at: Some(now),
    }))
}

#[tauri::command]
pub fn get_job_status(
    state: State<'_, AppState>,
    token: String,
    job_id: String,
) -> Result<ApiResponse<ImportJob>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let job = conn
        .query_row(
            "SELECT id, user_id, source_id, status, stage, progress_total_files, progress_total_images, progress_processed, progress_total, progress_current_file, result_imported_notes, result_imported_images, result_new_viewpoints, result_linked_viewpoints, error_message, started_at, finished_at FROM import_jobs WHERE id = ?1 AND user_id = ?2",
            [&job_id, &user_id],
            |row| {
                let result = if let Ok(notes) = row.get::<_, i64>(10) {
                    Some(crate::models::ImportResult {
                        imported_notes: notes,
                        imported_images: row.get(11).unwrap_or(0),
                        new_viewpoints: row.get(12).unwrap_or(0),
                        linked_viewpoints: row.get(13).unwrap_or(0),
                    })
                } else {
                    None
                };
                Ok(ImportJob {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    source_id: row.get(2)?,
                    status: row.get(3)?,
                    stage: row.get(4)?,
                    progress: crate::models::ImportProgress {
                        total_files: row.get(5).unwrap_or(0),
                        total_images: row.get(6).unwrap_or(0),
                        processed: row.get(7).unwrap_or(0),
                        total: row.get(8).unwrap_or(0),
                        current_file: row.get(9).ok(),
                    },
                    result,
                    error_message: row.get(14).ok(),
                    started_at: row.get(15)?,
                    finished_at: row.get(16).ok(),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(job))
}
