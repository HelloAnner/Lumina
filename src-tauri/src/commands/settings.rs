use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{ModelConfig, ModelBinding, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Deserialize)]
pub struct CreateModelRequest {
    category: String,
    name: String,
    base_url: String,
    api_key: String,
    model_name: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateModelRequest {
    name: Option<String>,
    base_url: Option<String>,
    api_key: Option<String>,
    model_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TestModelConfigRequest {
    base_url: String,
    api_key: String,
    model_name: String,
}

#[derive(Debug, Deserialize)]
pub struct SetModelBindingRequest {
    feature: String,
    model_id: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScheduleSettings {
    aggregate_schedule: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    aggregate_cron: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ArchiveSettings {
    archive_retention_days: i64,
    auto_archive_after_days: i64,
}

#[tauri::command]
pub fn list_models(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<ModelConfig>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, category, name, base_url, api_key, model_name FROM model_configs WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let models = stmt
        .query_map([&user_id], |row| {
            Ok(ModelConfig {
                id: row.get(0)?,
                user_id: row.get(1)?,
                category: row.get(2)?,
                name: row.get(3)?,
                base_url: row.get(4)?,
                api_key: row.get(5)?,
                model_name: row.get(6)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(models))
}

#[tauri::command]
pub fn create_model(
    state: State<'_, AppState>,
    token: String,
    request: CreateModelRequest,
) -> Result<ApiResponse<ModelConfig>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();

    conn.execute(
        "INSERT INTO model_configs (id, user_id, category, name, base_url, api_key, model_name) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![&id, &user_id, &request.category, &request.name, &request.base_url, &request.api_key, &request.model_name],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(ModelConfig {
        id,
        user_id,
        category: request.category,
        name: request.name,
        base_url: request.base_url,
        api_key: request.api_key,
        model_name: request.model_name,
    }))
}

#[tauri::command]
pub fn update_model(
    state: State<'_, AppState>,
    token: String,
    model_id: String,
    request: UpdateModelRequest,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    if let Some(name) = &request.name {
        conn.execute("UPDATE model_configs SET name = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![name, &model_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(base_url) = &request.base_url {
        conn.execute("UPDATE model_configs SET base_url = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![base_url, &model_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(api_key) = &request.api_key {
        conn.execute("UPDATE model_configs SET api_key = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![api_key, &model_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(model_name) = &request.model_name {
        conn.execute("UPDATE model_configs SET model_name = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![model_name, &model_id, &user_id])
            .map_err(|e| e.to_string())?;
    }

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn delete_model(
    state: State<'_, AppState>,
    token: String,
    model_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM model_configs WHERE id = ?1 AND user_id = ?2",
        [&model_id, &user_id],
    ).map_err(|e| e.to_string())?;

    // Also delete bindings
    conn.execute(
        "DELETE FROM model_bindings WHERE model_id = ?1 AND user_id = ?2",
        [&model_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub async fn test_model(
    state: State<'_, AppState>,
    token: String,
    model_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let model: Option<(String, String, String)> = {
        let conn = state.db.conn();
        conn
            .query_row(
                "SELECT base_url, api_key, model_name FROM model_configs WHERE id = ?1 AND user_id = ?2",
                [&model_id, &user_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .ok()
    };

    match model {
        Some((base_url, api_key, model_name)) => {
            test_model_endpoint(&base_url, &api_key, &model_name).await
        }
        None => Ok(ApiResponse::err("Model not found".to_string())),
    }
}

#[tauri::command]
pub async fn test_model_config(
    token: String,
    request: TestModelConfigRequest,
) -> Result<ApiResponse<bool>, String> {
    verify_token(&token)?;
    test_model_endpoint(&request.base_url, &request.api_key, &request.model_name).await
}

async fn test_model_endpoint(base_url: &str, api_key: &str, model_name: &str) -> Result<ApiResponse<bool>, String> {
    if base_url.trim().is_empty() || api_key.trim().is_empty() || model_name.trim().is_empty() {
        return Ok(ApiResponse::err("请填写 Base URL、API Key 和模型名".to_string()));
    }

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| e.to_string())?;
    let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
    let response = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .json(&serde_json::json!({
            "model": model_name,
            "messages": [{"role": "user", "content": "请只回复 OK"}],
            "max_tokens": 8,
            "stream": false
        }))
        .send()
        .await
        .map_err(|e| format!("模型连接失败：{}", e))?;

    let status = response.status();
    if status.is_success() {
        Ok(ApiResponse::ok(true))
    } else {
        let message = response.text().await.unwrap_or_default();
        let detail = message.chars().take(180).collect::<String>();
        Ok(ApiResponse::err(if detail.trim().is_empty() {
            format!("模型测试失败：{}", status)
        } else {
            format!("模型测试失败：{} {}", status, detail)
        }))
    }
}

#[tauri::command]
pub fn get_model_bindings(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<ModelBinding>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, feature, model_id FROM model_bindings WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let bindings = stmt
        .query_map([&user_id], |row| {
            Ok(ModelBinding {
                id: row.get(0)?,
                user_id: row.get(1)?,
                feature: row.get(2)?,
                model_id: row.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(bindings))
}

#[tauri::command]
pub fn set_model_binding(
    state: State<'_, AppState>,
    token: String,
    request: SetModelBindingRequest,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();

    conn.execute(
        "INSERT INTO model_bindings (id, user_id, feature, model_id) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(user_id, feature) DO UPDATE SET model_id = excluded.model_id",
        rusqlite::params![&id, &user_id, &request.feature, &request.model_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn get_schedule(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<ScheduleSettings>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let settings = conn
        .query_row(
            "SELECT aggregate_schedule, aggregate_cron FROM users WHERE id = ?1",
            [&user_id],
            |row| {
                Ok(ScheduleSettings {
                    aggregate_schedule: row.get(0).unwrap_or_else(|_| "manual".to_string()),
                    aggregate_cron: row.get(1).ok(),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(settings))
}

#[tauri::command]
pub fn set_schedule(
    state: State<'_, AppState>,
    token: String,
    schedule: ScheduleSettings,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "UPDATE users SET aggregate_schedule = ?1, aggregate_cron = ?2 WHERE id = ?3",
        rusqlite::params![&schedule.aggregate_schedule, &schedule.aggregate_cron, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn get_archive_settings(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<ArchiveSettings>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let settings = conn
        .query_row(
            "SELECT archive_retention_days, auto_archive_after_days FROM users WHERE id = ?1",
            [&user_id],
            |row| {
                Ok(ArchiveSettings {
                    archive_retention_days: row.get(0).unwrap_or(0),
                    auto_archive_after_days: row.get(1).unwrap_or(0),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(settings))
}

#[tauri::command]
pub fn set_archive_settings(
    state: State<'_, AppState>,
    token: String,
    settings: ArchiveSettings,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "UPDATE users SET archive_retention_days = ?1, auto_archive_after_days = ?2 WHERE id = ?3",
        rusqlite::params![settings.archive_retention_days, settings.auto_archive_after_days, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}
