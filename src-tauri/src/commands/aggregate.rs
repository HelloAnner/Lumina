use tauri::State;
use serde::{Serialize, Deserialize};

use crate::AppState;
use crate::models::{AggregateJob, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Serialize)]
pub struct AggregateStatus {
    job: Option<AggregateJob>,
    can_run: bool,
}

#[tauri::command]
pub fn get_aggregate_status(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<AggregateStatus>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let job: Option<AggregateJob> = conn
        .query_row(
            "SELECT id, user_id, status, stage, processed, total, updated_at FROM aggregate_jobs WHERE user_id = ?1 ORDER BY updated_at DESC LIMIT 1",
            [&user_id],
            |row| {
                Ok(AggregateJob {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    status: row.get(2)?,
                    stage: row.get(3)?,
                    processed: row.get(4)?,
                    total: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            },
        )
        .ok();

    let can_run = match &job {
        Some(j) => j.status != "RUNNING",
        None => true,
    };

    Ok(ApiResponse::ok(AggregateStatus { job, can_run }))
}

#[tauri::command]
pub fn run_aggregate(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<AggregateJob>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO aggregate_jobs (id, user_id, status, stage, processed, total, updated_at) VALUES (?1, ?2, 'RUNNING', 'starting', 0, 0, ?3)",
        [&id, &user_id, &now],
    ).map_err(|e| e.to_string())?;

    // TODO: Spawn background task for actual aggregation
    // For now, mark as done after creation
    conn.execute(
        "UPDATE aggregate_jobs SET status = 'DONE', stage = 'completed', updated_at = ?1 WHERE id = ?2",
        [&now, &id],
    ).map_err(|e| e.to_string())?;

    let job = conn
        .query_row(
            "SELECT id, user_id, status, stage, processed, total, updated_at FROM aggregate_jobs WHERE id = ?1",
            [&id],
            |row| {
                Ok(AggregateJob {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    status: row.get(2)?,
                    stage: row.get(3)?,
                    processed: row.get(4)?,
                    total: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(job))
}
