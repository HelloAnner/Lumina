use tauri::State;
use crate::AppState;
use crate::models::ApiResponse;
use crate::commands::auth::verify_token;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize)]
pub struct AccountInfo {
    id: String,
    email: String,
    name: String,
    aggregate_schedule: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    aggregate_cron: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    archive_retention_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    auto_archive_after_days: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    share_host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    share_port: Option<i64>,
    created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateAccountRequest {
    name: Option<String>,
    aggregate_schedule: Option<String>,
    aggregate_cron: Option<String>,
    archive_retention_days: Option<i64>,
    auto_archive_after_days: Option<i64>,
    share_host: Option<String>,
    share_port: Option<i64>,
}

#[tauri::command]
pub fn get_account(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<AccountInfo>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let account = conn
        .query_row(
            "SELECT id, email, name, aggregate_schedule, aggregate_cron, archive_retention_days, auto_archive_after_days, share_host, share_port, created_at FROM users WHERE id = ?1 AND deleted_at IS NULL",
            [&user_id],
            |row| {
                Ok(AccountInfo {
                    id: row.get(0)?,
                    email: row.get(1)?,
                    name: row.get(2)?,
                    aggregate_schedule: row.get(3).unwrap_or_else(|_| "manual".to_string()),
                    aggregate_cron: row.get(4).ok(),
                    archive_retention_days: row.get(5).ok(),
                    auto_archive_after_days: row.get(6).ok(),
                    share_host: row.get(7).ok(),
                    share_port: row.get(8).ok(),
                    created_at: row.get(9)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(account))
}

#[tauri::command]
pub fn update_account(
    state: State<'_, AppState>,
    token: String,
    request: UpdateAccountRequest,
) -> Result<ApiResponse<AccountInfo>, String> {
    let user_id = verify_token(&token)?;
    {
        let conn = state.db.conn();
        if let Some(name) = &request.name {
            conn.execute("UPDATE users SET name = ?1 WHERE id = ?2", [name, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(schedule) = &request.aggregate_schedule {
            conn.execute("UPDATE users SET aggregate_schedule = ?1 WHERE id = ?2", [schedule, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(cron) = &request.aggregate_cron {
            conn.execute("UPDATE users SET aggregate_cron = ?1 WHERE id = ?2", [cron, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(days) = request.archive_retention_days {
            conn.execute("UPDATE users SET archive_retention_days = ?1 WHERE id = ?2", [days.to_string(), user_id.clone()])
                .map_err(|e| e.to_string())?;
        }
        if let Some(days) = request.auto_archive_after_days {
            conn.execute("UPDATE users SET auto_archive_after_days = ?1 WHERE id = ?2", [days.to_string(), user_id.clone()])
                .map_err(|e| e.to_string())?;
        }
        if let Some(host) = &request.share_host {
            conn.execute("UPDATE users SET share_host = ?1 WHERE id = ?2", [host, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(port) = request.share_port {
            conn.execute("UPDATE users SET share_port = ?1 WHERE id = ?2", [port.to_string(), user_id.clone()])
                .map_err(|e| e.to_string())?;
        }
    }

    get_account(state, token)
}

#[tauri::command]
pub fn delete_account(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let now = crate::utils::now_iso();

    conn.execute(
        "UPDATE users SET deleted_at = ?1 WHERE id = ?2",
        [&now, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}
