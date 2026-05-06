use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{ScoutArticle, ArticleSection, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Deserialize)]
pub struct CreateArticleRequest {
    title: String,
    author: Option<String>,
    source_url: String,
    channel_name: Option<String>,
    summary: Option<String>,
    content: Vec<ArticleSection>,
    topics: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct ManualArticleImportRequest {
    url: String,
}

#[derive(Debug, Serialize)]
pub struct ManualArticleImportResult {
    status: String,
    item: ScoutArticle,
}

struct ExtractedArticle {
    title: String,
    content: Vec<ArticleSection>,
    summary: String,
    author: Option<String>,
    site_name: Option<String>,
    cover_image: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateArticleRequest {
    title: Option<String>,
    author: Option<String>,
    summary: Option<String>,
    content: Option<Vec<ArticleSection>>,
    topics: Option<Vec<String>>,
    read_progress: Option<f64>,
    reading: Option<bool>,
    favorite: Option<bool>,
    archived: Option<bool>,
    translation_view: Option<String>,
    translated_title: Option<String>,
}

#[tauri::command]
pub fn list_articles(
    state: State<'_, AppState>,
    token: String,
    archived: Option<bool>,
    favorite: Option<bool>,
    reading: Option<bool>,
    topic_id: Option<String>,
) -> Result<ApiResponse<Vec<ScoutArticle>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut sql = "SELECT id, user_id, entry_id, source_id, title, author, source_url, channel_name, channel_icon, published_at, topics, summary, content, read_progress, last_read_position, last_read_at, highlight_count, language, site_name, cover_image, reading, favorite, favorited_at, archived, archived_at, translation_view, translated_title, status, created_at FROM scout_articles WHERE user_id = ?1".to_string();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(user_id.clone())];

    if let Some(a) = archived {
        sql.push_str(&format!(" AND archived = {}", if a { 1 } else { 0 }));
    }
    if let Some(f) = favorite {
        sql.push_str(&format!(" AND favorite = {}", if f { 1 } else { 0 }));
    }
    if let Some(r) = reading {
        sql.push_str(&format!(" AND reading = {}", if r { 1 } else { 0 }));
    }
    if let Some(tid) = &topic_id {
        sql.push_str(" AND EXISTS (SELECT 1 FROM json_each(topics) WHERE value = ?2)");
        params.push(Box::new(tid.clone()));
    }

    sql.push_str(" ORDER BY created_at DESC");

    let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

    let articles = stmt
        .query_map(param_refs.as_slice(), |row| {
            let topics_str: String = row.get(10)?;
            let content_str: String = row.get(12)?;
            Ok(ScoutArticle {
                id: row.get(0)?,
                user_id: row.get(1)?,
                entry_id: row.get(2).ok(),
                source_id: row.get(3)?,
                title: row.get(4)?,
                author: row.get(5).ok(),
                source_url: row.get(6)?,
                channel_name: row.get(7)?,
                channel_icon: row.get(8).ok(),
                published_at: row.get(9).ok(),
                topics: serde_json::from_str(&topics_str).unwrap_or_default(),
                summary: row.get(11)?,
                content: serde_json::from_str(&content_str).unwrap_or_default(),
                read_progress: row.get(13)?,
                last_read_position: row.get(14).ok(),
                last_read_at: row.get(15).ok(),
                highlight_count: row.get(16)?,
                language: row.get(17).ok(),
                site_name: row.get(18).ok(),
                cover_image: row.get(19).ok(),
                reading: row.get::<_, i64>(20)? != 0,
                favorite: row.get::<_, i64>(21)? != 0,
                favorited_at: row.get(22).ok(),
                archived: row.get::<_, i64>(23)? != 0,
                archived_at: row.get(24).ok(),
                translation_view: row.get(25).ok(),
                translated_title: row.get(26).ok(),
                status: row.get(27)?,
                created_at: row.get(28)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(articles))
}

#[tauri::command]
pub fn get_article(
    state: State<'_, AppState>,
    token: String,
    article_id: String,
) -> Result<ApiResponse<ScoutArticle>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let article = conn
        .query_row(
            "SELECT id, user_id, entry_id, source_id, title, author, source_url, channel_name, channel_icon, published_at, topics, summary, content, read_progress, last_read_position, last_read_at, highlight_count, language, site_name, cover_image, reading, favorite, favorited_at, archived, archived_at, translation_view, translated_title, status, created_at FROM scout_articles WHERE id = ?1 AND user_id = ?2",
            [&article_id, &user_id],
            |row| {
                let topics_str: String = row.get(10)?;
                let content_str: String = row.get(12)?;
                Ok(ScoutArticle {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    entry_id: row.get(2).ok(),
                    source_id: row.get(3)?,
                    title: row.get(4)?,
                    author: row.get(5).ok(),
                    source_url: row.get(6)?,
                    channel_name: row.get(7)?,
                    channel_icon: row.get(8).ok(),
                    published_at: row.get(9).ok(),
                    topics: serde_json::from_str(&topics_str).unwrap_or_default(),
                    summary: row.get(11)?,
                    content: serde_json::from_str(&content_str).unwrap_or_default(),
                    read_progress: row.get(13)?,
                    last_read_position: row.get(14).ok(),
                    last_read_at: row.get(15).ok(),
                    highlight_count: row.get(16)?,
                    language: row.get(17).ok(),
                    site_name: row.get(18).ok(),
                    cover_image: row.get(19).ok(),
                    reading: row.get::<_, i64>(20)? != 0,
                    favorite: row.get::<_, i64>(21)? != 0,
                    favorited_at: row.get(22).ok(),
                    archived: row.get::<_, i64>(23)? != 0,
                    archived_at: row.get(24).ok(),
                    translation_view: row.get(25).ok(),
                    translated_title: row.get(26).ok(),
                    status: row.get(27)?,
                    created_at: row.get(28)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(article))
}

#[tauri::command]
pub fn create_article(
    state: State<'_, AppState>,
    token: String,
    request: CreateArticleRequest,
) -> Result<ApiResponse<ScoutArticle>, String> {
    let user_id = verify_token(&token)?;
    let id = generate_id();
    let now = now_iso();
    {
        let conn = state.db.conn();
        conn.execute(
            "INSERT INTO scout_articles (id, user_id, source_id, title, author, source_url, channel_name, topics, summary, content, read_progress, highlight_count, reading, favorite, archived, status, created_at)
            VALUES (?1, ?2, '', ?3, ?4, ?5, ?6, ?7, ?8, ?9, 0, 0, 0, 0, 0, 'ready', ?10)",
            rusqlite::params![
                &id, &user_id, &request.title, &request.author, &request.source_url,
                &request.channel_name.unwrap_or_default(),
                serde_json::to_string(&request.topics).unwrap(),
                &request.summary.unwrap_or_default(),
                serde_json::to_string(&request.content).unwrap(),
                &now,
            ],
        ).map_err(|e| e.to_string())?;
    }

    get_article(state, token, id)
}

#[tauri::command]
pub async fn import_article_from_url(
    state: State<'_, AppState>,
    token: String,
    request: ManualArticleImportRequest,
) -> Result<ApiResponse<ManualArticleImportResult>, String> {
    let user_id = verify_token(&token)?;
    let normalized_url = normalize_import_url(&request.url)?;

    let existing_id: Option<String> = {
        let conn = state.db.conn();
        conn.query_row(
            "SELECT id FROM scout_articles WHERE user_id = ?1 AND source_url = ?2 LIMIT 1",
            [&user_id, &normalized_url],
            |row| row.get(0),
        )
        .ok()
    };

    if let Some(article_id) = existing_id {
        let item = get_article(state, token, article_id)?.data.ok_or_else(|| "文章不存在".to_string())?;
        return Ok(ApiResponse::ok(ManualArticleImportResult {
            status: "existing".to_string(),
            item,
        }));
    }

    let extracted = fetch_article(&normalized_url).await?;
    if extracted.content.is_empty() {
        return Ok(ApiResponse::err("未能解析该链接的正文".to_string()));
    }

    let id = generate_id();
    let entry_id = format!("manual-{}", generate_id());
    let now = now_iso();
    let channel_name = extracted
        .site_name
        .clone()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| host_label(&normalized_url));

    {
        let conn = state.db.conn();
        conn.execute(
            "INSERT INTO scout_articles (id, user_id, entry_id, source_id, title, author, source_url, channel_name, channel_icon, topics, summary, content, read_progress, highlight_count, language, site_name, cover_image, reading, favorite, archived, translation_view, status, created_at)
            VALUES (?1, ?2, ?3, 'manual', ?4, ?5, ?6, ?7, '', '[]', ?8, ?9, 0, 0, 'zh-CN', ?10, ?11, 0, 0, 0, 'original', 'ready', ?12)",
            rusqlite::params![
                &id,
                &user_id,
                &entry_id,
                &extracted.title,
                &extracted.author,
                &normalized_url,
                &channel_name,
                &extracted.summary,
                serde_json::to_string(&extracted.content).map_err(|e| e.to_string())?,
                &extracted.site_name,
                &extracted.cover_image,
                &now,
            ],
        )
        .map_err(|e| e.to_string())?;
    }

    let item = get_article(state, token, id)?.data.ok_or_else(|| "文章保存失败".to_string())?;
    Ok(ApiResponse::ok(ManualArticleImportResult {
        status: "created".to_string(),
        item,
    }))
}

fn normalize_import_url(raw_url: &str) -> Result<String, String> {
    let trimmed = raw_url.trim();
    let mut url = reqwest::Url::parse(trimmed).map_err(|_| "请输入有效的文章链接".to_string())?;
    if url.scheme() != "http" && url.scheme() != "https" {
        return Err("请输入有效的文章链接".to_string());
    }
    url.set_fragment(None);
    Ok(url.to_string())
}

fn host_label(source_url: &str) -> String {
    reqwest::Url::parse(source_url)
        .ok()
        .and_then(|url| url.host_str().map(|host| host.trim_start_matches("www.").to_string()))
        .filter(|host| !host.is_empty())
        .unwrap_or_else(|| "手动导入".to_string())
}

async fn fetch_article(source_url: &str) -> Result<ExtractedArticle, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .user_agent("Lumina/0.1 local article importer")
        .build()
        .map_err(|e| e.to_string())?;
    let response = client.get(source_url).send().await.map_err(|e| format!("文章请求失败：{}", e))?;
    if !response.status().is_success() {
        return Err(format!("文章请求失败：{}", response.status()));
    }
    let html = response.text().await.map_err(|e| e.to_string())?;
    let document = scraper::Html::parse_document(&html);

    let title = select_meta_content(&document, "meta[property='og:title'], meta[name='twitter:title']")
        .or_else(|| select_text(&document, "title"))
        .map(|value| clean_text(&value))
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| host_label(source_url));
    let site_name = select_meta_content(&document, "meta[property='og:site_name']")
        .map(|value| clean_text(&value))
        .filter(|value| !value.is_empty());
    let author = select_meta_content(&document, "meta[name='author'], meta[property='article:author']")
        .map(|value| clean_text(&value))
        .filter(|value| !value.is_empty());
    let cover_image = select_meta_content(&document, "meta[property='og:image'], meta[name='twitter:image']")
        .map(|value| clean_text(&value))
        .filter(|value| !value.is_empty());

    let root_selector = [
        "article",
        "main",
        "[role='main']",
        ".post-content",
        ".entry-content",
        ".article-content",
        ".content",
        "#content",
    ]
    .iter()
    .find_map(|selector| {
        let selector = scraper::Selector::parse(selector).ok()?;
        document.select(&selector).next()
    });

    let mut sections = Vec::new();
    let block_selector = scraper::Selector::parse("h1, h2, h3, p, blockquote, pre").map_err(|_| "文章解析失败".to_string())?;
    if let Some(root) = root_selector {
        for node in root.select(&block_selector) {
            push_article_block(&mut sections, node.value().name(), clean_text(node.text().collect::<Vec<_>>().join(" ").as_str()));
        }
    }

    if sections.is_empty() {
        let paragraph_selector = scraper::Selector::parse("p").map_err(|_| "文章解析失败".to_string())?;
        for node in document.select(&paragraph_selector) {
            push_article_block(&mut sections, "p", clean_text(node.text().collect::<Vec<_>>().join(" ").as_str()));
        }
    }

    let plain = sections
        .iter()
        .filter_map(article_section_text)
        .collect::<Vec<_>>()
        .join("\n\n");
    if plain.trim().len() < 80 {
        return Err("未能解析该链接的正文".to_string());
    }
    let summary = plain.chars().take(220).collect::<String>();

    Ok(ExtractedArticle {
        title,
        content: sections,
        summary,
        author,
        site_name,
        cover_image,
    })
}

fn select_meta_content(document: &scraper::Html, selector: &str) -> Option<String> {
    let selector = scraper::Selector::parse(selector).ok()?;
    document
        .select(&selector)
        .next()
        .and_then(|node| node.value().attr("content"))
        .map(|value| value.to_string())
}

fn select_text(document: &scraper::Html, selector: &str) -> Option<String> {
    let selector = scraper::Selector::parse(selector).ok()?;
    document
        .select(&selector)
        .next()
        .map(|node| node.text().collect::<Vec<_>>().join(" "))
}

fn clean_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn push_article_block(sections: &mut Vec<ArticleSection>, tag: &str, text: String) {
    if text.len() < 2 {
        return;
    }
    let id = generate_id();
    match tag {
        "h1" => sections.push(ArticleSection::Heading { id, level: Some(1), text: Some(text) }),
        "h2" => sections.push(ArticleSection::Heading { id, level: Some(2), text: Some(text) }),
        "h3" => sections.push(ArticleSection::Heading { id, level: Some(3), text: Some(text) }),
        "blockquote" => sections.push(ArticleSection::Blockquote { id, text: Some(text) }),
        "pre" => sections.push(ArticleSection::CodeSection { id, language: None, text: Some(text) }),
        _ => sections.push(ArticleSection::Paragraph { id, text: Some(text) }),
    }
}

fn article_section_text(section: &ArticleSection) -> Option<String> {
    match section {
        ArticleSection::Heading { text, .. }
        | ArticleSection::Paragraph { text, .. }
        | ArticleSection::Blockquote { text, .. }
        | ArticleSection::CodeSection { text, .. } => text.clone(),
        ArticleSection::List { items, .. } => items.as_ref().map(|values| values.join("\n")),
        ArticleSection::ArticleImage { .. } => None,
    }
}

#[tauri::command]
pub fn update_article(
    state: State<'_, AppState>,
    token: String,
    article_id: String,
    request: UpdateArticleRequest,
) -> Result<ApiResponse<ScoutArticle>, String> {
    let user_id = verify_token(&token)?;
    {
        let conn = state.db.conn();
        if let Some(title) = &request.title {
            conn.execute("UPDATE scout_articles SET title = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![title, &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(author) = &request.author {
            conn.execute("UPDATE scout_articles SET author = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![author, &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(summary) = &request.summary {
            conn.execute("UPDATE scout_articles SET summary = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![summary, &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(content) = &request.content {
            conn.execute("UPDATE scout_articles SET content = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![serde_json::to_string(content).unwrap(), &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(topics) = &request.topics {
            conn.execute("UPDATE scout_articles SET topics = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![serde_json::to_string(topics).unwrap(), &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(read_progress) = request.read_progress {
            conn.execute("UPDATE scout_articles SET read_progress = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![read_progress, &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(reading) = request.reading {
            conn.execute("UPDATE scout_articles SET reading = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![reading as i64, &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(favorite) = request.favorite {
            let favorited_at = if favorite { Some(now_iso()) } else { None };
            conn.execute("UPDATE scout_articles SET favorite = ?1, favorited_at = ?2 WHERE id = ?3 AND user_id = ?4", rusqlite::params![favorite as i64, &favorited_at, &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(archived) = request.archived {
            let archived_at = if archived { Some(now_iso()) } else { None };
            conn.execute("UPDATE scout_articles SET archived = ?1, archived_at = ?2 WHERE id = ?3 AND user_id = ?4", rusqlite::params![archived as i64, &archived_at, &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(translation_view) = &request.translation_view {
            conn.execute("UPDATE scout_articles SET translation_view = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![translation_view, &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(translated_title) = &request.translated_title {
            conn.execute("UPDATE scout_articles SET translated_title = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![translated_title, &article_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
    }

    get_article(state, token, article_id)
}

#[tauri::command]
pub fn delete_article(
    state: State<'_, AppState>,
    token: String,
    article_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM scout_articles WHERE id = ?1 AND user_id = ?2",
        [&article_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn update_article_progress(
    state: State<'_, AppState>,
    token: String,
    article_id: String,
    progress: f64,
    last_position: Option<String>,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let now = now_iso();

    conn.execute(
        "UPDATE scout_articles SET read_progress = ?1, last_read_position = ?2, last_read_at = ?3 WHERE id = ?4 AND user_id = ?5",
        rusqlite::params![progress, &last_position, &now, &article_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}
