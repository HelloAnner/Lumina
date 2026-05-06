use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{PublishTarget, PublishTask, PublishRecord, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Deserialize)]
pub struct CreateTargetRequest {
    name: String,
    type_: String,
    endpoint_url: String,
    auth_header: Option<String>,
    extra_config: Option<serde_json::Value>,
}

#[tauri::command]
pub fn list_targets(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<PublishTarget>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, name, type, endpoint_url, auth_header, extra_config, created_at FROM publish_targets WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let targets = stmt
        .query_map([&user_id], |row| {
            let extra_str: Option<String> = row.get(6).ok();
            Ok(PublishTarget {
                id: row.get(0)?,
                user_id: row.get(1)?,
                name: row.get(2)?,
                type_: row.get(3)?,
                endpoint_url: row.get(4)?,
                auth_header: row.get(5).ok(),
                extra_config: extra_str.and_then(|s| serde_json::from_str(&s).ok()),
                created_at: row.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(targets))
}

#[tauri::command]
pub fn create_target(
    state: State<'_, AppState>,
    token: String,
    request: CreateTargetRequest,
) -> Result<ApiResponse<PublishTarget>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO publish_targets (id, user_id, name, type, endpoint_url, auth_header, extra_config, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![&id, &user_id, &request.name, &request.type_, &request.endpoint_url, &request.auth_header, request.extra_config.as_ref().map(|v| serde_json::to_string(v).unwrap()), &now],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(PublishTarget {
        id,
        user_id,
        name: request.name,
        type_: request.type_,
        endpoint_url: request.endpoint_url,
        auth_header: request.auth_header,
        extra_config: request.extra_config,
        created_at: now,
    }))
}

#[tauri::command]
pub fn update_target(
    state: State<'_, AppState>,
    token: String,
    target_id: String,
    name: Option<String>,
    endpoint_url: Option<String>,
    auth_header: Option<String>,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    if let Some(name) = &name {
        conn.execute("UPDATE publish_targets SET name = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![name, &target_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(endpoint_url) = &endpoint_url {
        conn.execute("UPDATE publish_targets SET endpoint_url = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![endpoint_url, &target_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(auth_header) = &auth_header {
        conn.execute("UPDATE publish_targets SET auth_header = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![auth_header, &target_id, &user_id])
            .map_err(|e| e.to_string())?;
    }

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn delete_target(
    state: State<'_, AppState>,
    token: String,
    target_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM publish_targets WHERE id = ?1 AND user_id = ?2",
        [&target_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

// ─── Tasks ───

#[derive(Debug, Deserialize)]
pub struct CreatePublishTaskRequest {
    name: String,
    viewpoint_ids: Vec<String>,
    target_id: String,
    format: String,
    trigger_type: String,
    cron_expr: Option<String>,
    on_change_delay: Option<i64>,
    enabled: Option<bool>,
}

#[tauri::command]
pub fn list_publish_tasks(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<PublishTask>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, name, viewpoint_ids, target_id, format, trigger_type, cron_expr, on_change_delay, enabled, created_at FROM publish_tasks WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let tasks = stmt
        .query_map([&user_id], |row| {
            let viewpoint_ids_str: String = row.get(3)?;
            Ok(PublishTask {
                id: row.get(0)?,
                user_id: row.get(1)?,
                name: row.get(2)?,
                viewpoint_ids: serde_json::from_str(&viewpoint_ids_str).unwrap_or_default(),
                target_id: row.get(4)?,
                format: row.get(5)?,
                trigger_type: row.get(6)?,
                cron_expr: row.get(7).ok(),
                on_change_delay: row.get(8).ok(),
                enabled: row.get::<_, i64>(9)? != 0,
                created_at: row.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(tasks))
}

#[tauri::command]
pub fn create_publish_task(
    state: State<'_, AppState>,
    token: String,
    request: CreatePublishTaskRequest,
) -> Result<ApiResponse<PublishTask>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO publish_tasks (id, user_id, name, viewpoint_ids, target_id, format, trigger_type, cron_expr, on_change_delay, enabled, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        rusqlite::params![
            &id, &user_id, &request.name,
            serde_json::to_string(&request.viewpoint_ids).unwrap(),
            &request.target_id, &request.format, &request.trigger_type,
            &request.cron_expr, &request.on_change_delay,
            request.enabled.unwrap_or(true) as i64, &now,
        ],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(PublishTask {
        id,
        user_id,
        name: request.name,
        viewpoint_ids: request.viewpoint_ids,
        target_id: request.target_id,
        format: request.format,
        trigger_type: request.trigger_type,
        cron_expr: request.cron_expr,
        on_change_delay: request.on_change_delay,
        enabled: request.enabled.unwrap_or(true),
        created_at: now,
    }))
}

#[tauri::command]
pub fn update_publish_task(
    state: State<'_, AppState>,
    token: String,
    task_id: String,
    name: Option<String>,
    enabled: Option<bool>,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    if let Some(name) = &name {
        conn.execute("UPDATE publish_tasks SET name = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![name, &task_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(enabled) = enabled {
        conn.execute("UPDATE publish_tasks SET enabled = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![enabled as i64, &task_id, &user_id])
            .map_err(|e| e.to_string())?;
    }

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn delete_publish_task(
    state: State<'_, AppState>,
    token: String,
    task_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM publish_tasks WHERE id = ?1 AND user_id = ?2",
        [&task_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn publish_now(
    state: State<'_, AppState>,
    token: String,
    task_id: String,
) -> Result<ApiResponse<PublishRecord>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO publish_records (id, task_id, triggered_by, status, executed_at) VALUES (?1, ?2, 'manual', 'SUCCESS', ?3)",
        [&id, &task_id, &now],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(PublishRecord {
        id,
        task_id,
        triggered_by: "manual".to_string(),
        status: "SUCCESS".to_string(),
        error_msg: None,
        article_version: None,
        executed_at: now,
    }))
}

#[tauri::command]
pub fn list_records(
    state: State<'_, AppState>,
    token: String,
    task_id: String,
) -> Result<ApiResponse<Vec<PublishRecord>>, String> {
    let _user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, task_id, triggered_by, status, error_msg, article_version, executed_at FROM publish_records WHERE task_id = ?1 ORDER BY executed_at DESC")
        .map_err(|e| e.to_string())?;

    let records = stmt
        .query_map([&task_id], |row| {
            Ok(PublishRecord {
                id: row.get(0)?,
                task_id: row.get(1)?,
                triggered_by: row.get(2)?,
                status: row.get(3)?,
                error_msg: row.get(4).ok(),
                article_version: row.get(5).ok(),
                executed_at: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(records))
}
