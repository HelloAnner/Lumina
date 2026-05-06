use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{ScoutChannel, ScoutSource, ScoutTask, ScoutEntry, ScoutPatch, ScoutConfig, ScoutCredential, ScoutJob, ScoutJobStages, ScoutArticle, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

// ─── Channels ───

#[tauri::command]
pub fn list_channels(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<ScoutChannel>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, name, description, icon, protocol, origin, tags, endpoint_template, params, default_fetch_cron, requires_credential, credential_type, created_at FROM scout_channels WHERE user_id IS NULL OR user_id = ?1 ORDER BY created_at")
        .map_err(|e| e.to_string())?;

    let channels = stmt
        .query_map([&user_id], |row| {
            let tags_str: String = row.get(7)?;
            let params_str: String = row.get(9)?;
            Ok(ScoutChannel {
                id: row.get(0)?,
                user_id: row.get(1).ok(),
                name: row.get(2)?,
                description: row.get(3)?,
                icon: row.get(4)?,
                protocol: row.get(5)?,
                origin: row.get(6)?,
                tags: serde_json::from_str(&tags_str).unwrap_or_default(),
                endpoint_template: row.get(8)?,
                params: serde_json::from_str(&params_str).unwrap_or_default(),
                default_fetch_cron: row.get(10).ok(),
                requires_credential: row.get::<_, i64>(11)? != 0,
                credential_type: row.get(12).ok(),
                created_at: row.get(13)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(channels))
}

// ─── Sources ───

#[derive(Debug, Deserialize)]
pub struct CreateSourceRequest {
    name: String,
    channel_id: String,
    endpoint: String,
    param_values: Option<serde_json::Value>,
    include_keywords: Vec<String>,
    exclude_keywords: Vec<String>,
}

#[tauri::command]
pub fn list_sources(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<ScoutSource>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, name, channel_id, protocol, endpoint, param_values, status, include_keywords, exclude_keywords, language, last_fetched_at, last_error, total_fetched, total_patches, created_at FROM scout_sources WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let mut sources = stmt
        .query_map([&user_id], |row| {
            let param_values_str: String = row.get(6)?;
            let include_str: String = row.get(8)?;
            let exclude_str: String = row.get(9)?;
            Ok(ScoutSource {
                id: row.get(0)?,
                user_id: row.get(1)?,
                name: row.get(2)?,
                channel_id: row.get(3)?,
                protocol: row.get(4)?,
                endpoint: row.get(5)?,
                param_values: serde_json::from_str(&param_values_str).unwrap_or_default(),
                status: row.get(7)?,
                include_keywords: serde_json::from_str(&include_str).unwrap_or_default(),
                exclude_keywords: serde_json::from_str(&exclude_str).unwrap_or_default(),
                language: row.get(10).ok(),
                last_fetched_at: row.get(11).ok(),
                last_error: row.get(12).ok(),
                total_fetched: row.get(13)?,
                total_patches: row.get(14)?,
                article_count: 0,
                last_article_at: None,
                created_at: row.get(15)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    // 计算每个来源的文章统计
    let mut stats_stmt = conn
        .prepare("SELECT source_id, COUNT(*) as cnt, MAX(last_read_at) as last_at FROM scout_articles WHERE user_id = ?1 AND archived = 0 GROUP BY source_id")
        .map_err(|e| e.to_string())?;
    let stats = stats_stmt
        .query_map([&user_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get::<_, Option<String>>(2)?))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    for source in &mut sources {
        if let Some((_, cnt, last_at)) = stats.iter().find(|(id, _, _)| id == &source.id) {
            source.article_count = *cnt;
            source.last_article_at = last_at.clone();
        }
    }

    Ok(ApiResponse::ok(sources))
}

#[tauri::command]
pub fn create_source(
    state: State<'_, AppState>,
    token: String,
    request: CreateSourceRequest,
) -> Result<ApiResponse<ScoutSource>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    // Get channel protocol
    let protocol: String = conn
        .query_row(
            "SELECT protocol FROM scout_channels WHERE id = ?1",
            [&request.channel_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    let param_values = request.param_values.unwrap_or(serde_json::Value::Null);
    conn.execute(
        "INSERT INTO scout_sources (id, user_id, name, channel_id, protocol, endpoint, param_values, status, include_keywords, exclude_keywords, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'active', ?8, ?9, ?10)",
        rusqlite::params![
            &id, &user_id, &request.name, &request.channel_id, &protocol, &request.endpoint,
            serde_json::to_string(&param_values).unwrap(),
            serde_json::to_string(&request.include_keywords).unwrap(),
            serde_json::to_string(&request.exclude_keywords).unwrap(),
            &now,
        ],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(ScoutSource {
        id,
        user_id,
        name: request.name,
        channel_id: request.channel_id,
        protocol,
        endpoint: request.endpoint,
        param_values,
        status: "active".to_string(),
        include_keywords: request.include_keywords,
        exclude_keywords: request.exclude_keywords,
        language: None,
        last_fetched_at: None,
        last_error: None,
        total_fetched: 0,
        total_patches: 0,
        article_count: 0,
        last_article_at: None,
        created_at: now,
    }))
}

#[tauri::command]
pub fn update_source(
    state: State<'_, AppState>,
    token: String,
    source_id: String,
    name: Option<String>,
    endpoint: Option<String>,
    status: Option<String>,
    include_keywords: Option<Vec<String>>,
    exclude_keywords: Option<Vec<String>>,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    if let Some(name) = &name {
        conn.execute("UPDATE scout_sources SET name = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![name, &source_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(endpoint) = &endpoint {
        conn.execute("UPDATE scout_sources SET endpoint = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![endpoint, &source_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(status) = &status {
        conn.execute("UPDATE scout_sources SET status = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![status, &source_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(keywords) = &include_keywords {
        conn.execute("UPDATE scout_sources SET include_keywords = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![serde_json::to_string(keywords).unwrap(), &source_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(keywords) = &exclude_keywords {
        conn.execute("UPDATE scout_sources SET exclude_keywords = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![serde_json::to_string(keywords).unwrap(), &source_id, &user_id])
            .map_err(|e| e.to_string())?;
    }

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn delete_source(
    state: State<'_, AppState>,
    token: String,
    source_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM scout_sources WHERE id = ?1 AND user_id = ?2",
        [&source_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

// ─── Tasks ───

#[derive(Debug, Deserialize)]
pub struct CreateTaskRequest {
    name: String,
    description: Option<String>,
    source_ids: Vec<String>,
    schedule_cron: Option<String>,
    scope_viewpoint_ids: Vec<String>,
    relevance_threshold: Option<f64>,
    max_patches_per_run: Option<i64>,
}

#[tauri::command]
pub fn list_tasks(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<ScoutTask>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, name, description, status, source_ids, schedule_cron, scope_viewpoint_ids, relevance_threshold, max_patches_per_run, last_run_at, next_run_at, total_runs, created_at, updated_at FROM scout_tasks WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let tasks = stmt
        .query_map([&user_id], |row| {
            let source_ids_str: String = row.get(5)?;
            let scope_ids_str: String = row.get(7)?;
            Ok(ScoutTask {
                id: row.get(0)?,
                user_id: row.get(1)?,
                name: row.get(2)?,
                description: row.get(3).ok(),
                status: row.get(4)?,
                source_ids: serde_json::from_str(&source_ids_str).unwrap_or_default(),
                schedule_cron: row.get(6).ok(),
                scope_viewpoint_ids: serde_json::from_str(&scope_ids_str).unwrap_or_default(),
                relevance_threshold: row.get(8)?,
                max_patches_per_run: row.get(9)?,
                last_run_at: row.get(10).ok(),
                next_run_at: row.get(11).ok(),
                total_runs: row.get(12)?,
                created_at: row.get(13)?,
                updated_at: row.get(14)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(tasks))
}

#[tauri::command]
pub fn create_task(
    state: State<'_, AppState>,
    token: String,
    request: CreateTaskRequest,
) -> Result<ApiResponse<ScoutTask>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO scout_tasks (id, user_id, name, description, status, source_ids, schedule_cron, scope_viewpoint_ids, relevance_threshold, max_patches_per_run, total_runs, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 'active', ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11)",
        rusqlite::params![
            &id, &user_id, &request.name, &request.description,
            serde_json::to_string(&request.source_ids).unwrap(),
            &request.schedule_cron,
            serde_json::to_string(&request.scope_viewpoint_ids).unwrap(),
            request.relevance_threshold.unwrap_or(0.5),
            request.max_patches_per_run.unwrap_or(10),
            &now, &now,
        ],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(ScoutTask {
        id,
        user_id,
        name: request.name,
        description: request.description,
        status: "active".to_string(),
        source_ids: request.source_ids,
        schedule_cron: request.schedule_cron,
        scope_viewpoint_ids: request.scope_viewpoint_ids,
        relevance_threshold: request.relevance_threshold.unwrap_or(0.5),
        max_patches_per_run: request.max_patches_per_run.unwrap_or(10),
        last_run_at: None,
        next_run_at: None,
        total_runs: 0,
        created_at: now.clone(),
        updated_at: now,
    }))
}

#[tauri::command]
pub fn update_task(
    state: State<'_, AppState>,
    token: String,
    task_id: String,
    name: Option<String>,
    description: Option<String>,
    status: Option<String>,
    source_ids: Option<Vec<String>>,
    schedule_cron: Option<String>,
    relevance_threshold: Option<f64>,
    max_patches_per_run: Option<i64>,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let now = now_iso();

    if let Some(name) = &name {
        conn.execute("UPDATE scout_tasks SET name = ?1, updated_at = ?2 WHERE id = ?3 AND user_id = ?4", rusqlite::params![name, &now, &task_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(description) = &description {
        conn.execute("UPDATE scout_tasks SET description = ?1, updated_at = ?2 WHERE id = ?3 AND user_id = ?4", rusqlite::params![description, &now, &task_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(status) = &status {
        conn.execute("UPDATE scout_tasks SET status = ?1, updated_at = ?2 WHERE id = ?3 AND user_id = ?4", rusqlite::params![status, &now, &task_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(source_ids) = &source_ids {
        conn.execute("UPDATE scout_tasks SET source_ids = ?1, updated_at = ?2 WHERE id = ?3 AND user_id = ?4", rusqlite::params![serde_json::to_string(source_ids).unwrap(), &now, &task_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(schedule_cron) = &schedule_cron {
        conn.execute("UPDATE scout_tasks SET schedule_cron = ?1, updated_at = ?2 WHERE id = ?3 AND user_id = ?4", rusqlite::params![schedule_cron, &now, &task_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(threshold) = relevance_threshold {
        conn.execute("UPDATE scout_tasks SET relevance_threshold = ?1, updated_at = ?2 WHERE id = ?3 AND user_id = ?4", rusqlite::params![threshold, &now, &task_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(max_patches) = max_patches_per_run {
        conn.execute("UPDATE scout_tasks SET max_patches_per_run = ?1, updated_at = ?2 WHERE id = ?3 AND user_id = ?4", rusqlite::params![max_patches, &now, &task_id, &user_id])
            .map_err(|e| e.to_string())?;
    }

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn delete_task(
    state: State<'_, AppState>,
    token: String,
    task_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM scout_tasks WHERE id = ?1 AND user_id = ?2",
        [&task_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn run_task(
    state: State<'_, AppState>,
    token: String,
    task_id: String,
) -> Result<ApiResponse<String>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    // Load the task
    let task: ScoutTask = conn.query_row(
        "SELECT id, user_id, name, description, status, source_ids, schedule_cron, scope_viewpoint_ids, relevance_threshold, max_patches_per_run, last_run_at, next_run_at, total_runs, created_at, updated_at FROM scout_tasks WHERE id = ?1 AND user_id = ?2",
        [&task_id, &user_id],
        |row| {
            let source_ids_str: String = row.get(5)?;
            let scope_ids_str: String = row.get(7)?;
            Ok(ScoutTask {
                id: row.get(0)?,
                user_id: row.get(1)?,
                name: row.get(2)?,
                description: row.get(3).ok(),
                status: row.get(4)?,
                source_ids: serde_json::from_str(&source_ids_str).unwrap_or_default(),
                schedule_cron: row.get(6).ok(),
                scope_viewpoint_ids: serde_json::from_str(&scope_ids_str).unwrap_or_default(),
                relevance_threshold: row.get(8)?,
                max_patches_per_run: row.get(9)?,
                last_run_at: row.get(10).ok(),
                next_run_at: row.get(11).ok(),
                total_runs: row.get(12)?,
                created_at: row.get(13)?,
                updated_at: row.get(14)?,
            })
        },
    ).map_err(|e| format!("Task not found: {}", e))?;

    let job_id = state.scout_scheduler.run_task_now(task);
    Ok(ApiResponse::ok(job_id))
}

#[tauri::command]
pub fn get_scout_job_status(
    state: State<'_, AppState>,
    token: String,
    job_id: String,
) -> Result<ApiResponse<ScoutJob>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let job = conn.query_row(
        "SELECT id, user_id, task_id, source_ids, triggered_by, status, stages, error_message, started_at, completed_at FROM scout_jobs WHERE id = ?1 AND user_id = ?2",
        [&job_id, &user_id],
        |row| {
            let source_ids_str: String = row.get(3)?;
            let stages_str: String = row.get(6)?;
            Ok(ScoutJob {
                id: row.get(0)?,
                user_id: row.get(1)?,
                task_id: row.get(2)?,
                source_ids: serde_json::from_str(&source_ids_str).unwrap_or_default(),
                triggered_by: row.get(4)?,
                status: row.get(5)?,
                stages: serde_json::from_str(&stages_str).unwrap_or(ScoutJobStages {
                    fetch: crate::models::StageStats { total: 0, completed: 0, errors: 0 },
                    analyze: crate::models::StageStats { total: 0, completed: 0, errors: 0 },
                    patch: crate::models::PatchStats { total: 0, generated: 0 },
                }),
                error_message: row.get(7).ok(),
                started_at: row.get(8)?,
                completed_at: row.get(9).ok(),
            })
        },
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(job))
}

// ─── Entries ───

#[tauri::command]
pub fn list_entries(
    state: State<'_, AppState>,
    token: String,
    task_id: Option<String>,
    source_id: Option<String>,
) -> Result<ApiResponse<Vec<ScoutEntry>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut sql = "SELECT id, user_id, source_id, task_id, source_url, normalized_url, content_hash, status, title, content, summary, author, published_at, extracted_tags, matched_viewpoints, article_id, fetched_at, analyzed_at FROM scout_entries WHERE user_id = ?1".to_string();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(user_id.clone())];

    if let Some(tid) = &task_id {
        sql.push_str(" AND task_id = ?2");
        params.push(Box::new(tid.clone()));
    }
    if let Some(sid) = &source_id {
        sql.push_str(" AND source_id = ?3");
        params.push(Box::new(sid.clone()));
    }

    sql.push_str(" ORDER BY fetched_at DESC");

    let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

    let entries = stmt
        .query_map(param_refs.as_slice(), |row| {
            let tags_str: String = row.get(13)?;
            let matched_str: String = row.get(14)?;
            Ok(ScoutEntry {
                id: row.get(0)?,
                user_id: row.get(1)?,
                source_id: row.get(2)?,
                task_id: row.get(3)?,
                source_url: row.get(4)?,
                normalized_url: row.get(5)?,
                content_hash: row.get(6)?,
                status: row.get(7)?,
                title: row.get(8).ok(),
                content: row.get(9)?,
                summary: row.get(10).ok(),
                author: row.get(11).ok(),
                published_at: row.get(12).ok(),
                extracted_tags: serde_json::from_str(&tags_str).unwrap_or_default(),
                matched_viewpoints: serde_json::from_str(&matched_str).unwrap_or_default(),
                article_id: row.get(15).ok(),
                fetched_at: row.get(16)?,
                analyzed_at: row.get(17).ok(),
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(entries))
}

// ─── Patches ───

#[tauri::command]
pub fn list_patches(
    state: State<'_, AppState>,
    token: String,
    status: Option<String>,
) -> Result<ApiResponse<Vec<ScoutPatch>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut sql = "SELECT id, user_id, entry_id, source_id, task_id, target_viewpoint_id, target_viewpoint_title, status, relevance_score, title, rationale, suggested_blocks, insert_after_block_id, source_snapshot, thread, review_note, merged_at, created_at, updated_at FROM scout_patches WHERE user_id = ?1".to_string();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(user_id.clone())];

    if let Some(s) = &status {
        sql.push_str(" AND status = ?2");
        params.push(Box::new(s.clone()));
    }

    sql.push_str(" ORDER BY created_at DESC");

    let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

    let patches = stmt
        .query_map(param_refs.as_slice(), |row| {
            let blocks_str: String = row.get(11)?;
            let snapshot_str: String = row.get(13)?;
            let thread_str: String = row.get(14).unwrap_or_else(|_| "[]".to_string());
            Ok(ScoutPatch {
                id: row.get(0)?,
                user_id: row.get(1)?,
                entry_id: row.get(2)?,
                source_id: row.get(3)?,
                task_id: row.get(4)?,
                target_viewpoint_id: row.get(5)?,
                target_viewpoint_title: row.get(6)?,
                status: row.get(7)?,
                relevance_score: row.get(8)?,
                title: row.get(9)?,
                rationale: row.get(10)?,
                suggested_blocks: serde_json::from_str(&blocks_str).unwrap_or_default(),
                insert_after_block_id: row.get(12).ok(),
                source_snapshot: serde_json::from_str(&snapshot_str).unwrap_or_else(|_| crate::models::SourceSnapshot {
                    url: "".to_string(),
                    title: None,
                    author: None,
                    published_at: None,
                    excerpt: "".to_string(),
                }),
                thread: serde_json::from_str(&thread_str).ok(),
                review_note: row.get(15).ok(),
                merged_at: row.get(16).ok(),
                created_at: row.get(17)?,
                updated_at: row.get(18)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(patches))
}

#[tauri::command]
pub fn approve_patch(
    state: State<'_, AppState>,
    token: String,
    patch_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let now = now_iso();

    conn.execute(
        "UPDATE scout_patches SET status = 'approved', updated_at = ?1 WHERE id = ?2 AND user_id = ?3",
        [&now, &patch_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn reject_patch(
    state: State<'_, AppState>,
    token: String,
    patch_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let now = now_iso();

    conn.execute(
        "UPDATE scout_patches SET status = 'rejected', updated_at = ?1 WHERE id = ?2 AND user_id = ?3",
        [&now, &patch_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn expand_patch(
    _state: State<'_, AppState>,
    _token: String,
    _patch_id: String,
) -> Result<ApiResponse<bool>, String> {
    Ok(ApiResponse::ok(true))
}

// ─── Scout Articles ───

#[tauri::command]
pub fn list_scout_articles(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<ScoutArticle>>, String> {
    crate::commands::articles::list_articles(state, token, None, None, None, None)
}

// ─── Config ───

#[tauri::command]
pub fn get_config(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<ScoutConfig>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let config = conn
        .query_row(
            "SELECT user_id, enabled, sync_interval_minutes, default_relevance_threshold, daily_patch_limit, entry_retention_days, rsshub_base_url FROM scout_configs WHERE user_id = ?1",
            [&user_id],
            |row| {
                Ok(ScoutConfig {
                    user_id: row.get(0)?,
                    enabled: row.get::<_, i64>(1)? != 0,
                    sync_interval_minutes: row.get(2)?,
                    default_relevance_threshold: row.get(3)?,
                    daily_patch_limit: row.get(4)?,
                    entry_retention_days: row.get(5)?,
                    rsshub_base_url: row.get(6).ok(),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(config))
}

#[tauri::command]
pub fn update_config(
    state: State<'_, AppState>,
    token: String,
    config: ScoutConfig,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "INSERT INTO scout_configs (user_id, enabled, sync_interval_minutes, default_relevance_threshold, daily_patch_limit, entry_retention_days, rsshub_base_url)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(user_id) DO UPDATE SET
         enabled = excluded.enabled,
         sync_interval_minutes = excluded.sync_interval_minutes,
         default_relevance_threshold = excluded.default_relevance_threshold,
         daily_patch_limit = excluded.daily_patch_limit,
         entry_retention_days = excluded.entry_retention_days,
         rsshub_base_url = excluded.rsshub_base_url",
        rusqlite::params![
            &user_id,
            config.enabled as i64,
            config.sync_interval_minutes,
            config.default_relevance_threshold,
            config.daily_patch_limit,
            config.entry_retention_days,
            &config.rsshub_base_url,
        ],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

// ─── Credentials ───

#[tauri::command]
pub fn get_credentials(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<ScoutCredential>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, type, name, credentials, verified, last_verified_at, created_at FROM scout_credentials WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let credentials = stmt
        .query_map([&user_id], |row| {
            let creds_str: String = row.get(4)?;
            Ok(ScoutCredential {
                id: row.get(0)?,
                user_id: row.get(1)?,
                type_: row.get(2)?,
                name: row.get(3)?,
                credentials: serde_json::from_str(&creds_str).unwrap_or_default(),
                verified: row.get::<_, i64>(5)? != 0,
                last_verified_at: row.get(6).ok(),
                created_at: row.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(credentials))
}

#[derive(Debug, Deserialize)]
pub struct CreateCredentialRequest {
    type_: String,
    name: String,
    credentials: serde_json::Value,
}

#[tauri::command]
pub fn create_credential(
    state: State<'_, AppState>,
    token: String,
    request: CreateCredentialRequest,
) -> Result<ApiResponse<ScoutCredential>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO scout_credentials (id, user_id, type, name, credentials, verified, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
        rusqlite::params![&id, &user_id, &request.type_, &request.name, serde_json::to_string(&request.credentials).unwrap(), &now],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(ScoutCredential {
        id,
        user_id,
        type_: request.type_,
        name: request.name,
        credentials: request.credentials,
        verified: false,
        last_verified_at: None,
        created_at: now,
    }))
}

#[tauri::command]
pub fn delete_credential(
    state: State<'_, AppState>,
    token: String,
    credential_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM scout_credentials WHERE id = ?1 AND user_id = ?2",
        [&credential_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}
