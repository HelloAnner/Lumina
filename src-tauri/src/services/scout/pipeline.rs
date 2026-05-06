use std::sync::Arc;
use tracing::{info, warn};
use sha2::{Digest, Sha256};

use crate::db::Database;
use crate::models::{ScoutEntry, ScoutJobStages, ScoutSource, ScoutTask, StageStats, PatchStats};
use crate::utils::{generate_id, now_iso};

pub async fn run_pipeline(db: Arc<Database>, task: &ScoutTask, job_id: &str) {
    let result = run_pipeline_inner(db.clone(), task, job_id).await;
    let conn = db.conn();
    match result {
        Ok(stages) => {
            let _ = conn.execute(
                "UPDATE scout_jobs SET status = 'completed', stages = ?1, completed_at = ?2 WHERE id = ?3",
                [
                    &serde_json::to_string(&stages).unwrap_or_default(),
                    &now_iso(),
                    job_id,
                ],
            );
            let _ = conn.execute(
                "UPDATE scout_tasks SET last_run_at = ?1, total_runs = total_runs + 1 WHERE id = ?2",
                [&now_iso(), &task.id],
            );
        }
        Err(e) => {
            let _ = conn.execute(
                "UPDATE scout_jobs SET status = 'failed', error_message = ?1, completed_at = ?2 WHERE id = ?3",
                [&e, &now_iso(), job_id],
            );
        }
    }
}

async fn run_pipeline_inner(
    db: Arc<Database>,
    task: &ScoutTask,
    job_id: &str,
) -> Result<ScoutJobStages, String> {
    // Load sources
    let sources = load_sources(&db, &task.user_id, &task.source_ids)?;
    info!("Pipeline {}: loaded {} sources", job_id, sources.len());

    // Phase 1: Fetch RSS
    let mut raw_entries: Vec<RawEntry> = Vec::new();
    let mut fetch_errors = 0i64;

    for source in &sources {
        match fetch_rss(&source.endpoint).await {
            Ok(items) => {
                info!("Fetched {} items from {}", items.len(), source.endpoint);
                for item in items {
                    raw_entries.push(RawEntry { item, source: source.clone() });
                }
            }
            Err(e) => {
                warn!("Failed to fetch RSS from {}: {}", source.endpoint, e);
                fetch_errors += 1;
                let _ = db.conn().execute(
                    "UPDATE scout_sources SET status = 'error', last_error = ?1 WHERE id = ?2",
                    [&e, &source.id],
                );
            }
        }
    }

    update_job_stage(&db, job_id, "fetch", raw_entries.len() as i64, raw_entries.len() as i64, fetch_errors)?;

    // Phase 2: Clean (deduplicate & filter)
    let raw_count = raw_entries.len();
    let filtered = clean_entries(&db, &task.user_id, raw_entries, task)?;
    info!("Pipeline {}: {} entries after cleaning", job_id, filtered.len());

    // Phase 3: Extract & Create
    let mut extract_errors = 0i64;
    let mut created_count = 0i64;

    for raw in filtered {
        let normalized = normalize_url(&raw.item.url);
        let hash = content_hash(&raw.item.content);

        let entry_id = generate_id();
        let entry = ScoutEntry {
            id: entry_id.clone(),
            user_id: task.user_id.clone(),
            source_id: raw.source.id.clone(),
            task_id: task.id.clone(),
            source_url: raw.item.url.clone(),
            normalized_url: normalized.clone(),
            content_hash: hash.clone(),
            status: "raw".to_string(),
            title: Some(raw.item.title.clone()),
            content: raw.item.content.clone(),
            summary: None,
            author: raw.item.author.clone(),
            published_at: raw.item.published_at.clone(),
            extracted_tags: vec![],
            matched_viewpoints: vec![],
            article_id: None,
            fetched_at: now_iso(),
            analyzed_at: None,
        };

        if let Err(e) = save_entry(&db, &entry) {
            warn!("Failed to save entry: {}", e);
            extract_errors += 1;
            continue;
        }
        created_count += 1;

        // Try to extract content
        match fetch_and_extract(&raw.item.url).await {
            Ok(extracted) => {
                let _ = db.conn().execute(
                    "UPDATE scout_entries SET content = ?1, summary = ?2, author = ?3, title = ?4 WHERE id = ?5",
                    [
                        &extracted.content,
                        extracted.summary.as_ref().unwrap_or(&raw.item.content[..raw.item.content.len().min(200)].to_string()),
                        extracted.author.as_ref().or(raw.item.author.as_ref()).unwrap_or(&"".to_string()),
                        extracted.title.as_ref().unwrap_or(&raw.item.title),
                        &entry_id,
                    ],
                );
            }
            Err(e) => {
                warn!("Content extraction failed for {}: {}", raw.item.url, e);
                extract_errors += 1;
            }
        }

        // Update source stats
        let _ = db.conn().execute(
            "UPDATE scout_sources SET total_fetched = total_fetched + 1, last_fetched_at = ?1, last_error = NULL WHERE id = ?2",
            [&now_iso(), &raw.source.id],
        );
    }

    update_job_stage(&db, job_id, "analyze", created_count, created_count, extract_errors)?;

    // Phase 4: AI analysis is skipped in the simplified version
    let patch_generated = 0i64;
    update_job_stage(&db, job_id, "patch", created_count, created_count, 0)?;

    Ok(ScoutJobStages {
        fetch: StageStats { total: raw_count as i64, completed: raw_count as i64, errors: fetch_errors },
        analyze: StageStats { total: created_count, completed: created_count, errors: extract_errors },
        patch: PatchStats { total: created_count, generated: patch_generated },
    })
}

fn load_sources(db: &Arc<Database>, user_id: &str, source_ids: &[String]) -> Result<Vec<ScoutSource>, String> {
    let conn = db.conn();
    let ids_json = serde_json::to_string(source_ids).unwrap_or_default();
    let ids: Vec<String> = serde_json::from_str(&ids_json).unwrap_or_default();
    if ids.is_empty() {
        return Ok(vec![]);
    }
    let placeholders = ids.iter().map(|_| "?").collect::<Vec<_>>().join(",");
    let sql = format!(
        "SELECT id, user_id, name, channel_id, protocol, endpoint, param_values, status, include_keywords, exclude_keywords, language, last_fetched_at, last_error, total_fetched, total_patches, created_at FROM scout_sources WHERE user_id = ? AND id IN ({}) AND status = 'active'",
        placeholders
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let mut params: Vec<&dyn rusqlite::ToSql> = vec![&user_id];
    for id in &ids {
        params.push(id);
    }
    let sources = stmt.query_map(rusqlite::params_from_iter(params), |row| {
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
            total_fetched: row.get::<_, i64>(13).unwrap_or(0),
            total_patches: row.get::<_, i64>(14).unwrap_or(0),
            article_count: 0,
            last_article_at: None,
            created_at: row.get(15)?,
        })
    })
    .map_err(|e| e.to_string())?
    .collect::<Result<Vec<_>, _>>()
    .map_err(|e| e.to_string())?;
    Ok(sources)
}

#[derive(Clone)]
struct RssItem {
    url: String,
    title: String,
    content: String,
    author: Option<String>,
    published_at: Option<String>,
}

struct RawEntry {
    item: RssItem,
    source: ScoutSource,
}

async fn fetch_rss(endpoint: &str) -> Result<Vec<RssItem>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client.get(endpoint).send().await.map_err(|e| e.to_string())?;
    let body = response.text().await.map_err(|e| e.to_string())?;

    let channel = rss::Channel::read_from(body.as_bytes())
        .map_err(|e| format!("RSS parse error: {}", e))?;

    let mut items = Vec::new();
    for item in channel.items() {
        let url = item.link().unwrap_or("").to_string();
        let title = item.title().unwrap_or("Untitled").to_string();
        let content = item.description()
            .or(item.content())
            .unwrap_or("")
            .to_string();
        let author = item.author().map(|s| s.to_string());
        let published_at = item.pub_date().map(|s| s.to_string());

        if !url.is_empty() {
            items.push(RssItem { url, title, content, author, published_at });
        }
    }
    Ok(items)
}

fn normalize_url(url: &str) -> String {
    url.split('?').next().unwrap_or(url).to_string()
}

fn content_hash(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    hex::encode(hasher.finalize())[..32].to_string()
}

fn clean_entries(
    db: &Arc<Database>,
    user_id: &str,
    entries: Vec<RawEntry>,
    task: &ScoutTask,
) -> Result<Vec<RawEntry>, String> {
    let conn = db.conn();
    let mut seen_urls: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut result = Vec::new();

    for raw in entries {
        let normalized = normalize_url(&raw.item.url);
        if seen_urls.contains(&normalized) {
            continue;
        }
        seen_urls.insert(normalized.clone());

        // Check existing entries by URL
        let exists_by_url: bool = conn.query_row(
            "SELECT 1 FROM scout_entries WHERE user_id = ?1 AND normalized_url = ?2 LIMIT 1",
            [user_id, &normalized],
            |_row| Ok(true),
        ).unwrap_or(false);
        if exists_by_url {
            continue;
        }

        // Check existing entries by hash
        let hash = content_hash(&raw.item.content);
        let exists_by_hash: bool = conn.query_row(
            "SELECT 1 FROM scout_entries WHERE user_id = ?1 AND content_hash = ?2 LIMIT 1",
            [user_id, &hash],
            |_row| Ok(true),
        ).unwrap_or(false);
        if exists_by_hash {
            continue;
        }

        // Keyword filtering
        let text = format!("{} {}", raw.item.title, raw.item.content).to_lowercase();
        if !raw.source.include_keywords.is_empty() {
            if !raw.source.include_keywords.iter().any(|kw| text.contains(&kw.to_lowercase())) {
                continue;
            }
        }
        if !raw.source.exclude_keywords.is_empty() {
            if raw.source.exclude_keywords.iter().any(|kw| text.contains(&kw.to_lowercase())) {
                continue;
            }
        }

        result.push(raw);
    }

    Ok(result)
}

async fn fetch_and_extract(url: &str) -> Result<ExtractedContent, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client.get(url).send().await.map_err(|e| e.to_string())?;
    let html = response.text().await.map_err(|e| e.to_string())?;

    let document = scraper::Html::parse_document(&html);

    // Try to extract title
    let title_selector = scraper::Selector::parse("title").map_err(|_| "Invalid selector")?;
    let title = document.select(&title_selector).next()
        .map(|el| el.text().collect::<String>().trim().to_string());

    // Try to extract article content
    let content_selectors = [
        "article",
        "main",
        "[role='main']",
        ".content",
        ".post-content",
        ".entry-content",
        "#content",
    ];

    let mut content = String::new();
    for sel_str in &content_selectors {
        if let Ok(selector) = scraper::Selector::parse(sel_str) {
            if let Some(el) = document.select(&selector).next() {
                content = el.text().collect::<Vec<_>>().join(" ").trim().to_string();
                if content.len() > 100 {
                    break;
                }
            }
        }
    }

    if content.len() < 100 {
        // Fallback: extract all paragraphs
        let p_selector = scraper::Selector::parse("p").map_err(|_| "Invalid selector")?;
        content = document.select(&p_selector)
            .map(|el| el.text().collect::<String>())
            .collect::<Vec<_>>()
            .join("\n\n")
            .trim()
            .to_string();
    }

    let summary = if content.len() > 200 {
        Some(content[..200].to_string())
    } else {
        Some(content.clone())
    };

    Ok(ExtractedContent {
        title,
        content,
        summary,
        author: None,
        site_name: None,
        cover_image: None,
    })
}

struct ExtractedContent {
    title: Option<String>,
    content: String,
    summary: Option<String>,
    author: Option<String>,
    site_name: Option<String>,
    cover_image: Option<String>,
}

fn save_entry(db: &Arc<Database>, entry: &ScoutEntry) -> Result<(), String> {
    let conn = db.conn();
    conn.execute(
        "INSERT INTO scout_entries (id, user_id, source_id, task_id, source_url, normalized_url, content_hash, status, title, content, summary, author, published_at, extracted_tags, matched_viewpoints, article_id, fetched_at, analyzed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
        [
            &entry.id,
            &entry.user_id,
            &entry.source_id,
            &entry.task_id,
            &entry.source_url,
            &entry.normalized_url,
            &entry.content_hash,
            &entry.status,
            entry.title.as_ref().unwrap_or(&"".to_string()),
            &entry.content,
            entry.summary.as_ref().unwrap_or(&"".to_string()),
            entry.author.as_ref().unwrap_or(&"".to_string()),
            entry.published_at.as_ref().unwrap_or(&"".to_string()),
            &serde_json::to_string(&entry.extracted_tags).unwrap_or_default(),
            &serde_json::to_string(&entry.matched_viewpoints).unwrap_or_default(),
            entry.article_id.as_ref().unwrap_or(&"".to_string()),
            &entry.fetched_at,
            entry.analyzed_at.as_ref().unwrap_or(&"".to_string()),
        ],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

fn update_job_stage(
    db: &Arc<Database>,
    job_id: &str,
    stage_name: &str,
    total: i64,
    completed: i64,
    errors: i64,
) -> Result<(), String> {
    let conn = db.conn();
    let job: serde_json::Value = conn.query_row(
        "SELECT stages FROM scout_jobs WHERE id = ?1",
        [job_id],
        |row| {
            let stages_str: String = row.get(0)?;
            Ok(serde_json::from_str(&stages_str).unwrap_or(serde_json::json!({})))
        },
    ).map_err(|e| e.to_string())?;

    let mut stages = job;
    if let Some(stage) = stages.get_mut(stage_name) {
        stage["total"] = serde_json::json!(total);
        stage["completed"] = serde_json::json!(completed);
        stage["errors"] = serde_json::json!(errors);
    }

    conn.execute(
        "UPDATE scout_jobs SET stages = ?1 WHERE id = ?2",
        [
            &serde_json::to_string(&stages).unwrap_or_default(),
            job_id,
        ],
    ).map_err(|e| e.to_string())?;
    Ok(())
}
