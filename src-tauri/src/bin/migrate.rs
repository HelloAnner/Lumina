use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use lumina_lib::db::Database;
use serde_json::Value;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let json_path = args.get(1).map(|s| s.as_str()).unwrap_or("data/app/lumina.json");
    let db_path = args.get(2).map(|s| s.to_string()).unwrap_or_else(|| {
        let app_dir = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."))
            .join("app.lumina.desktop");
        app_dir.join("lumina.db").to_string_lossy().to_string()
    });

    println!("Migrating from {} to {}", json_path, db_path);

    let json_str = fs::read_to_string(json_path).expect("Failed to read JSON file");
    let data: Value = serde_json::from_str(&json_str).expect("Failed to parse JSON");

    let db = Arc::new(Database::new(&db_path).expect("Failed to open database"));
    db.migrate().expect("Failed to run migrations");

    migrate_users(&db, &data);
    migrate_books(&db, &data);
    migrate_highlights(&db, &data);
    migrate_viewpoints(&db, &data);
    migrate_highlight_viewpoints(&db, &data);
    migrate_model_configs(&db, &data);
    migrate_model_bindings(&db, &data);
    migrate_reader_settings(&db, &data);
    migrate_scout_sources(&db, &data);
    migrate_scout_tasks(&db, &data);
    migrate_scout_jobs(&db, &data);
    migrate_publish_targets(&db, &data);
    migrate_publish_tasks(&db, &data);
    migrate_publish_records(&db, &data);
    migrate_annotations(&db, &data);

    println!("Migration completed successfully!");
}

fn migrate_users(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let users = data.get("users").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for user in &users {
        let id = user.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let email = user.get("email").and_then(|v| v.as_str()).unwrap_or("");
        let password_hash = user.get("passwordHash").or_else(|| user.get("password_hash")).and_then(|v| v.as_str()).unwrap_or("");
        let name = user.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let created_at = user.get("createdAt").or_else(|| user.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");
        let aggregate_schedule = user.get("aggregateSchedule").or_else(|| user.get("aggregate_schedule")).and_then(|v| v.as_str()).unwrap_or("manual");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO users (id, email, password_hash, name, aggregate_schedule, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            [id, email, password_hash, name, aggregate_schedule, created_at],
        );
    }
    println!("Migrated {} users", users.len());
}

fn migrate_books(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let books = data.get("books").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for book in &books {
        let id = book.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = book.get("userId").or_else(|| book.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let title = book.get("title").and_then(|v| v.as_str()).unwrap_or("");
        let author = book.get("author").and_then(|v| v.as_str());
        let format = book.get("format").and_then(|v| v.as_str()).unwrap_or("PDF");
        let file_path = book.get("filePath").or_else(|| book.get("file_path")).and_then(|v| v.as_str()).unwrap_or("");
        let cover_path = book.get("coverPath").or_else(|| book.get("cover_path")).and_then(|v| v.as_str());
        let read_progress = book.get("readProgress").or_else(|| book.get("read_progress")).and_then(|v| v.as_f64()).unwrap_or(0.0);
        let tags = serde_json::to_string(&book.get("tags").unwrap_or(&Value::Array(vec![]))).unwrap_or_default();
        let status = book.get("status").and_then(|v| v.as_str()).unwrap_or("READY");
        let synopsis = book.get("synopsis").and_then(|v| v.as_str());
        let toc = serde_json::to_string(&book.get("toc").unwrap_or(&Value::Array(vec![]))).unwrap_or_default();
        let content = serde_json::to_string(&book.get("content").unwrap_or(&Value::Array(vec![]))).unwrap_or_default();
        let object_bucket = book.get("objectBucket").or_else(|| book.get("object_bucket")).and_then(|v| v.as_str());
        let object_key = book.get("objectKey").or_else(|| book.get("object_key")).and_then(|v| v.as_str());
        let created_at = book.get("createdAt").or_else(|| book.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO books (id, user_id, title, author, format, file_path, cover_path, read_progress, tags, status, synopsis, toc, content, object_bucket, object_key, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            rusqlite::params![
                id, user_id, title, author, format, file_path, cover_path, read_progress, tags, status, synopsis, toc, content, object_bucket, object_key, created_at
            ],
        );
    }
    println!("Migrated {} books", books.len());
}

fn migrate_highlights(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let highlights = data.get("highlights").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for h in &highlights {
        let id = h.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = h.get("userId").or_else(|| h.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let book_id = h.get("bookId").or_else(|| h.get("book_id")).and_then(|v| v.as_str());
        let content = h.get("content").and_then(|v| v.as_str()).unwrap_or("");
        let note = h.get("note").and_then(|v| v.as_str());
        let color = h.get("color").and_then(|v| v.as_str()).unwrap_or("yellow");
        let status = h.get("status").and_then(|v| v.as_str()).unwrap_or("PENDING");
        let page_index = h.get("pageIndex").or_else(|| h.get("page_index")).and_then(|v| v.as_i64());
        let para_offset_start = h.get("paraOffsetStart").or_else(|| h.get("para_offset_start")).and_then(|v| v.as_i64());
        let para_offset_end = h.get("paraOffsetEnd").or_else(|| h.get("para_offset_end")).and_then(|v| v.as_i64());
        let pdf_rects = serde_json::to_string(&h.get("pdfRects").or_else(|| h.get("pdf_rects")).unwrap_or(&Value::Null)).unwrap_or_default();
        let created_at = h.get("createdAt").or_else(|| h.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO highlights (id, user_id, book_id, content, note, color, status, page_index, para_offset_start, para_offset_end, pdf_rects, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            rusqlite::params![
                id, user_id, book_id, content, note, color, status, page_index, para_offset_start, para_offset_end, pdf_rects, created_at
            ],
        );
    }
    println!("Migrated {} highlights", highlights.len());
}

fn migrate_viewpoints(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let viewpoints = data.get("viewpoints").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for v in &viewpoints {
        let id = v.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = v.get("userId").or_else(|| v.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let title = v.get("title").and_then(|v| v.as_str()).unwrap_or("");
        let parent_id = v.get("parentId").or_else(|| v.get("parent_id")).and_then(|v| v.as_str());
        let is_folder = v.get("isFolder").or_else(|| v.get("is_folder")).and_then(|v| v.as_bool()).unwrap_or(false);
        let is_candidate = v.get("isCandidate").or_else(|| v.get("is_candidate")).and_then(|v| v.as_bool()).unwrap_or(false);
        let sort_order = v.get("sortOrder").or_else(|| v.get("sort_order")).and_then(|v| v.as_i64()).unwrap_or(0);
        let article_content = serde_json::to_string(&v.get("articleContent").or_else(|| v.get("article_content")).unwrap_or(&Value::Null)).unwrap_or_default();
        let created_at = v.get("createdAt").or_else(|| v.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO viewpoints (id, user_id, title, parent_id, is_folder, is_candidate, sort_order, article_content, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            rusqlite::params![id, user_id, title, parent_id, is_folder as i64, is_candidate as i64, sort_order, article_content, created_at],
        );
    }
    println!("Migrated {} viewpoints", viewpoints.len());
}

fn migrate_highlight_viewpoints(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let links = data.get("highlightViewpoints").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for link in &links {
        let highlight_id = link.get("highlightId").or_else(|| link.get("highlight_id")).and_then(|v| v.as_str()).unwrap_or("");
        let viewpoint_id = link.get("viewpointId").or_else(|| link.get("viewpoint_id")).and_then(|v| v.as_str()).unwrap_or("");
        let _ = conn.execute(
            "INSERT OR IGNORE INTO highlight_viewpoints (highlight_id, viewpoint_id) VALUES (?1, ?2)",
            [highlight_id, viewpoint_id],
        );
    }
    println!("Migrated {} highlight-viewpoint links", links.len());
}

fn migrate_model_configs(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let configs = data.get("modelConfigs").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for c in &configs {
        let id = c.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = c.get("userId").or_else(|| c.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let name = c.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let category = c.get("category").and_then(|v| v.as_str()).unwrap_or("language");
        let base_url = c.get("baseUrl").or_else(|| c.get("base_url")).and_then(|v| v.as_str()).unwrap_or("");
        let api_key = c.get("apiKey").or_else(|| c.get("api_key")).and_then(|v| v.as_str()).unwrap_or("");
        let features = serde_json::to_string(&c.get("features").unwrap_or(&Value::Array(vec![]))).unwrap_or_default();
        let created_at = c.get("createdAt").or_else(|| c.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO model_configs (id, user_id, name, category, base_url, api_key, features, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![id, user_id, name, category, base_url, api_key, features, created_at],
        );
    }
    println!("Migrated {} model configs", configs.len());
}

fn migrate_model_bindings(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let bindings = data.get("modelBindings").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for b in &bindings {
        let id = b.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = b.get("userId").or_else(|| b.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let feature = b.get("feature").and_then(|v| v.as_str()).unwrap_or("");
        let model_id = b.get("modelId").or_else(|| b.get("model_id")).and_then(|v| v.as_str()).unwrap_or("");
        let priority = b.get("priority").and_then(|v| v.as_i64()).unwrap_or(0);
        let created_at = b.get("createdAt").or_else(|| b.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO model_bindings (id, user_id, feature, model_id, priority, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![id, user_id, feature, model_id, priority, created_at],
        );
    }
    println!("Migrated {} model bindings", bindings.len());
}

fn migrate_reader_settings(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let settings = data.get("readerSettings").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for s in &settings {
        let id = s.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = s.get("userId").or_else(|| s.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let theme = s.get("theme").and_then(|v| v.as_str()).unwrap_or("day");
        let font_size = s.get("fontSize").or_else(|| s.get("font_size")).and_then(|v| v.as_i64()).unwrap_or(16);
        let font_family = s.get("fontFamily").or_else(|| s.get("font_family")).and_then(|v| v.as_str()).unwrap_or("Inter");
        let line_height = s.get("lineHeight").or_else(|| s.get("line_height")).and_then(|v| v.as_f64()).unwrap_or(1.65);
        let content_width = s.get("contentWidth").or_else(|| s.get("content_width")).and_then(|v| v.as_i64()).unwrap_or(720);
        let translation_mode = s.get("translationMode").or_else(|| s.get("translation_mode")).and_then(|v| v.as_str()).unwrap_or("original");
        let target_language = s.get("targetLanguage").or_else(|| s.get("target_language")).and_then(|v| v.as_str());
        let auto_translate = s.get("autoTranslate").or_else(|| s.get("auto_translate")).and_then(|v| v.as_bool()).unwrap_or(false);
        let keyboard_shortcuts = serde_json::to_string(&s.get("keyboardShortcuts").or_else(|| s.get("keyboard_shortcuts")).unwrap_or(&Value::Null)).unwrap_or_default();
        let created_at = s.get("createdAt").or_else(|| s.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO reader_settings (id, user_id, theme, font_size, font_family, line_height, content_width, translation_mode, target_language, auto_translate, keyboard_shortcuts, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            rusqlite::params![id, user_id, theme, font_size, font_family, line_height, content_width, translation_mode, target_language, auto_translate as i64, keyboard_shortcuts, created_at],
        );
    }
    println!("Migrated {} reader settings", settings.len());
}

fn migrate_scout_sources(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let sources = data.get("scoutSources").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for s in &sources {
        let id = s.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = s.get("userId").or_else(|| s.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let name = s.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let channel_id = s.get("channelId").or_else(|| s.get("channel_id")).and_then(|v| v.as_str()).unwrap_or("");
        let protocol = s.get("protocol").and_then(|v| v.as_str()).unwrap_or("rss");
        let endpoint = s.get("endpoint").and_then(|v| v.as_str()).unwrap_or("");
        let param_values = serde_json::to_string(&s.get("paramValues").or_else(|| s.get("param_values")).unwrap_or(&Value::Null)).unwrap_or_default();
        let status = s.get("status").and_then(|v| v.as_str()).unwrap_or("active");
        let include_keywords = serde_json::to_string(&s.get("includeKeywords").or_else(|| s.get("include_keywords")).unwrap_or(&Value::Array(vec![]))).unwrap_or_default();
        let exclude_keywords = serde_json::to_string(&s.get("excludeKeywords").or_else(|| s.get("exclude_keywords")).unwrap_or(&Value::Array(vec![]))).unwrap_or_default();
        let total_fetched = s.get("totalFetched").or_else(|| s.get("total_fetched")).and_then(|v| v.as_i64());
        let total_patches = s.get("totalPatches").or_else(|| s.get("total_patches")).and_then(|v| v.as_i64());
        let created_at = s.get("createdAt").or_else(|| s.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO scout_sources (id, user_id, name, channel_id, protocol, endpoint, param_values, status, include_keywords, exclude_keywords, total_fetched, total_patches, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            rusqlite::params![id, user_id, name, channel_id, protocol, endpoint, param_values, status, include_keywords, exclude_keywords, total_fetched, total_patches, created_at],
        );
    }
    println!("Migrated {} scout sources", sources.len());
}

fn migrate_scout_tasks(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let tasks = data.get("scoutTasks").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for t in &tasks {
        let id = t.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = t.get("userId").or_else(|| t.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let name = t.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let description = t.get("description").and_then(|v| v.as_str());
        let status = t.get("status").and_then(|v| v.as_str()).unwrap_or("active");
        let source_ids = serde_json::to_string(&t.get("sourceIds").or_else(|| t.get("source_ids")).unwrap_or(&Value::Array(vec![]))).unwrap_or_default();
        let schedule_cron = t.get("scheduleCron").or_else(|| t.get("schedule_cron")).and_then(|v| v.as_str());
        let scope_viewpoint_ids = serde_json::to_string(&t.get("scopeViewpointIds").or_else(|| t.get("scope_viewpoint_ids")).unwrap_or(&Value::Array(vec![]))).unwrap_or_default();
        let relevance_threshold = t.get("relevanceThreshold").or_else(|| t.get("relevance_threshold")).and_then(|v| v.as_f64()).unwrap_or(0.5);
        let max_patches_per_run = t.get("maxPatchesPerRun").or_else(|| t.get("max_patches_per_run")).and_then(|v| v.as_i64()).unwrap_or(10);
        let last_run_at = t.get("lastRunAt").or_else(|| t.get("last_run_at")).and_then(|v| v.as_str());
        let next_run_at = t.get("nextRunAt").or_else(|| t.get("next_run_at")).and_then(|v| v.as_str());
        let total_runs = t.get("totalRuns").or_else(|| t.get("total_runs")).and_then(|v| v.as_i64()).unwrap_or(0);
        let created_at = t.get("createdAt").or_else(|| t.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");
        let updated_at = t.get("updatedAt").or_else(|| t.get("updated_at")).and_then(|v| v.as_str()).unwrap_or(created_at);

        let _ = conn.execute(
            "INSERT OR IGNORE INTO scout_tasks (id, user_id, name, description, status, source_ids, schedule_cron, scope_viewpoint_ids, relevance_threshold, max_patches_per_run, last_run_at, next_run_at, total_runs, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            rusqlite::params![id, user_id, name, description, status, source_ids, schedule_cron, scope_viewpoint_ids, relevance_threshold, max_patches_per_run, last_run_at, next_run_at, total_runs, created_at, updated_at],
        );
    }
    println!("Migrated {} scout tasks", tasks.len());
}

fn migrate_scout_jobs(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let jobs = data.get("scoutJobs").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for j in &jobs {
        let id = j.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = j.get("userId").or_else(|| j.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let task_id = j.get("taskId").or_else(|| j.get("task_id")).and_then(|v| v.as_str()).unwrap_or("");
        let source_ids = serde_json::to_string(&j.get("sourceIds").or_else(|| j.get("source_ids")).unwrap_or(&Value::Array(vec![]))).unwrap_or_default();
        let triggered_by = j.get("triggeredBy").or_else(|| j.get("triggered_by")).and_then(|v| v.as_str()).unwrap_or("manual");
        let status = j.get("status").and_then(|v| v.as_str()).unwrap_or("completed");
        let stages = serde_json::to_string(&j.get("stages").unwrap_or(&Value::Null)).unwrap_or_default();
        let error_message = j.get("errorMessage").or_else(|| j.get("error_message")).and_then(|v| v.as_str());
        let started_at = j.get("startedAt").or_else(|| j.get("started_at")).and_then(|v| v.as_str()).unwrap_or("");
        let completed_at = j.get("completedAt").or_else(|| j.get("completed_at")).and_then(|v| v.as_str());

        let _ = conn.execute(
            "INSERT OR IGNORE INTO scout_jobs (id, user_id, task_id, source_ids, triggered_by, status, stages, error_message, started_at, completed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![id, user_id, task_id, source_ids, triggered_by, status, stages, error_message, started_at, completed_at],
        );
    }
    println!("Migrated {} scout jobs", jobs.len());
}

fn migrate_publish_targets(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let targets = data.get("publishTargets").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for t in &targets {
        let id = t.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = t.get("userId").or_else(|| t.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let name = t.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let type_ = t.get("type").and_then(|v| v.as_str()).unwrap_or("");
        let endpoint_url = t.get("endpointUrl").or_else(|| t.get("endpoint_url")).and_then(|v| v.as_str()).unwrap_or("");
        let auth_header = t.get("authHeader").or_else(|| t.get("auth_header")).and_then(|v| v.as_str());
        let created_at = t.get("createdAt").or_else(|| t.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO publish_targets (id, user_id, name, type, endpoint_url, auth_header, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![id, user_id, name, type_, endpoint_url, auth_header, created_at],
        );
    }
    println!("Migrated {} publish targets", targets.len());
}

fn migrate_publish_tasks(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let tasks = data.get("publishTasks").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for t in &tasks {
        let id = t.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = t.get("userId").or_else(|| t.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let target_id = t.get("targetId").or_else(|| t.get("target_id")).and_then(|v| v.as_str()).unwrap_or("");
        let viewpoint_id = t.get("viewpointId").or_else(|| t.get("viewpoint_id")).and_then(|v| v.as_str()).unwrap_or("");
        let status = t.get("status").and_then(|v| v.as_str()).unwrap_or("pending");
        let schedule = t.get("schedule").and_then(|v| v.as_str());
        let format = t.get("format").and_then(|v| v.as_str()).unwrap_or("markdown");
        let last_published_at = t.get("lastPublishedAt").or_else(|| t.get("last_published_at")).and_then(|v| v.as_str());
        let created_at = t.get("createdAt").or_else(|| t.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");
        let updated_at = t.get("updatedAt").or_else(|| t.get("updated_at")).and_then(|v| v.as_str()).unwrap_or(created_at);

        let _ = conn.execute(
            "INSERT OR IGNORE INTO publish_tasks (id, user_id, target_id, viewpoint_id, status, schedule, format, last_published_at, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            rusqlite::params![id, user_id, target_id, viewpoint_id, status, schedule, format, last_published_at, created_at, updated_at],
        );
    }
    println!("Migrated {} publish tasks", tasks.len());
}

fn migrate_publish_records(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let records = data.get("publishRecords").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for r in &records {
        let id = r.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = r.get("userId").or_else(|| r.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let task_id = r.get("taskId").or_else(|| r.get("task_id")).and_then(|v| v.as_str()).unwrap_or("");
        let status = r.get("status").and_then(|v| v.as_str()).unwrap_or("success");
        let published_url = r.get("publishedUrl").or_else(|| r.get("published_url")).and_then(|v| v.as_str());
        let error_message = r.get("errorMessage").or_else(|| r.get("error_message")).and_then(|v| v.as_str());
        let created_at = r.get("createdAt").or_else(|| r.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO publish_records (id, user_id, task_id, status, published_url, error_message, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![id, user_id, task_id, status, published_url, error_message, created_at],
        );
    }
    println!("Migrated {} publish records", records.len());
}

fn migrate_annotations(db: &Arc<Database>, data: &Value) {
    let conn = db.conn();
    let annotations = data.get("annotations").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    for a in &annotations {
        let id = a.get("id").and_then(|v| v.as_str()).unwrap_or("");
        let user_id = a.get("userId").or_else(|| a.get("user_id")).and_then(|v| v.as_str()).unwrap_or("");
        let viewpoint_id = a.get("viewpointId").or_else(|| a.get("viewpoint_id")).and_then(|v| v.as_str()).unwrap_or("");
        let block_id = a.get("blockId").or_else(|| a.get("block_id")).and_then(|v| v.as_str()).unwrap_or("");
        let mode = a.get("mode").and_then(|v| v.as_str()).unwrap_or("selection");
        let status = a.get("status").and_then(|v| v.as_str()).unwrap_or("pending");
        let content = a.get("content").and_then(|v| v.as_str());
        let created_at = a.get("createdAt").or_else(|| a.get("created_at")).and_then(|v| v.as_str()).unwrap_or("");

        let _ = conn.execute(
            "INSERT OR IGNORE INTO annotations (id, user_id, viewpoint_id, block_id, mode, status, content, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![id, user_id, viewpoint_id, block_id, mode, status, content, created_at],
        );
    }
    println!("Migrated {} annotations", annotations.len());
}
