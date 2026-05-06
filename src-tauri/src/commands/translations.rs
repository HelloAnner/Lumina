use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::State;

use crate::commands::auth::verify_token;
use crate::models::{ApiResponse, ArticleSection};
use crate::utils::{generate_id, now_iso};
use crate::AppState;

#[derive(Debug, Serialize)]
pub struct TranslationResult {
    id: String,
    content: String,
    blocks: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
pub struct TranslateBookSectionRequest {
    book_id: String,
    section_id: String,
    section_index: i64,
    page_index: i64,
    chapter_href: Option<String>,
    source_hash: String,
    target_language: String,
    content: String,
    model_id: Option<String>,
}

#[derive(Debug, Clone)]
struct TranslationModel {
    id: String,
    base_url: String,
    api_key: String,
    model_name: String,
}

#[tauri::command]
pub async fn translate_book_section(
    state: State<'_, AppState>,
    token: String,
    request: TranslateBookSectionRequest,
) -> Result<ApiResponse<TranslationResult>, String> {
    let user_id = verify_token(&token)?;
    let existing = {
        let conn = state.db.conn();
        conn.query_row(
            "SELECT id, content, blocks FROM translations WHERE user_id = ?1 AND book_id = ?2 AND section_id = ?3 AND source_hash = ?4 AND target_language = ?5",
            rusqlite::params![&user_id, &request.book_id, &request.section_id, &request.source_hash, &request.target_language],
            |row| {
                let blocks_str: Option<String> = row.get(2).ok();
                Ok(TranslationResult {
                    id: row.get(0)?,
                    content: row.get(1)?,
                    blocks: blocks_str.and_then(|s| serde_json::from_str(&s).ok()),
                })
            },
        ).ok()
    };
    if let Some(result) = existing {
        return Ok(ApiResponse::ok(result));
    }

    let model = resolve_model(&state, &user_id, request.model_id.as_deref(), "section_translate")?;
    let translated = translate_plain_text(&model, &request.content, &request.target_language).await?;
    let existing_id: Option<String> = {
        let conn = state.db.conn();
        conn.query_row(
            "SELECT id FROM translations WHERE user_id = ?1 AND book_id = ?2 AND section_id = ?3 AND target_language = ?4",
            rusqlite::params![&user_id, &request.book_id, &request.section_id, &request.target_language],
            |row| row.get(0),
        ).ok()
    };
    let id = existing_id.clone().unwrap_or_else(generate_id);
    let now = now_iso();

    {
        let conn = state.db.conn();
        if existing_id.is_none() {
            conn.execute(
                "INSERT INTO translations (id, user_id, book_id, section_id, section_index, page_index, chapter_href, source_hash, target_language, content, model_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                rusqlite::params![&id, &user_id, &request.book_id, &request.section_id, request.section_index, request.page_index, &request.chapter_href, &request.source_hash, &request.target_language, &translated, &model.id, &now, &now],
            ).map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "UPDATE translations SET source_hash = ?1, content = ?2, blocks = NULL, model_id = ?3, updated_at = ?4 WHERE id = ?5",
                rusqlite::params![&request.source_hash, &translated, &model.id, &now, &id],
            ).map_err(|e| e.to_string())?;
        }
    }

    Ok(ApiResponse::ok(TranslationResult {
        id,
        content: translated,
        blocks: None,
    }))
}

#[tauri::command]
pub fn get_translation(
    state: State<'_, AppState>,
    token: String,
    book_id: String,
    section_id: String,
    target_language: String,
) -> Result<ApiResponse<TranslationResult>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let result = conn
        .query_row(
            "SELECT id, content, blocks FROM translations WHERE user_id = ?1 AND book_id = ?2 AND section_id = ?3 AND target_language = ?4",
            rusqlite::params![&user_id, &book_id, &section_id, &target_language],
            |row| {
                let blocks_str: Option<String> = row.get(2).ok();
                Ok(TranslationResult {
                    id: row.get(0)?,
                    content: row.get(1)?,
                    blocks: blocks_str.and_then(|s| serde_json::from_str(&s).ok()),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(result))
}

#[derive(Debug, Deserialize)]
pub struct TranslateArticleRequest {
    article_id: String,
    source_hash: String,
    target_language: String,
    content: Vec<ArticleSection>,
    model_id: Option<String>,
    title: Option<String>,
}

#[tauri::command]
pub async fn translate_article(
    state: State<'_, AppState>,
    token: String,
    request: TranslateArticleRequest,
) -> Result<ApiResponse<TranslationResult>, String> {
    let user_id = verify_token(&token)?;
    let source_hash = if request.source_hash.trim().is_empty() {
        hash_value(&request.content)?
    } else {
        request.source_hash.clone()
    };
    let existing: Option<(String, String)> = {
        let conn = state.db.conn();
        conn.query_row(
            "SELECT id, content FROM article_translations WHERE user_id = ?1 AND article_id = ?2 AND source_hash = ?3 AND target_language = ?4",
            rusqlite::params![&user_id, &request.article_id, &source_hash, &request.target_language],
            |row| Ok((row.get(0)?, row.get(1)?)),
        ).ok()
    };
    if let Some((id, content)) = existing {
        return Ok(ApiResponse::ok(TranslationResult { id, content, blocks: None }));
    }

    let model = resolve_model(&state, &user_id, request.model_id.as_deref(), "section_translate")?;
    let mut texts = Vec::new();
    let translate_title = request.title.as_ref().is_some_and(|value| !value.trim().is_empty());
    if translate_title {
        texts.push(request.title.clone().unwrap());
    }
    texts.extend(collect_article_texts(&request.content));
    let translated_texts = request_translated_paragraphs(&model, &texts, &request.target_language).await?;
    let body_offset = usize::from(translate_title);
    let translated_title = if translate_title { translated_texts.first().cloned() } else { None };
    let translated_sections = fill_article_translations(&request.content, &translated_texts[body_offset..]);
    let content_json = serde_json::to_string(&translated_sections).map_err(|e| e.to_string())?;

    let existing_id: Option<String> = {
        let conn = state.db.conn();
        conn.query_row(
            "SELECT id FROM article_translations WHERE user_id = ?1 AND article_id = ?2 AND target_language = ?3",
            rusqlite::params![&user_id, &request.article_id, &request.target_language],
            |row| row.get(0),
        ).ok()
    };
    let id = existing_id.clone().unwrap_or_else(generate_id);
    let now = now_iso();

    {
        let conn = state.db.conn();
        if existing_id.is_none() {
            conn.execute(
                "INSERT INTO article_translations (id, user_id, article_id, source_hash, target_language, content, model_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                rusqlite::params![&id, &user_id, &request.article_id, &source_hash, &request.target_language, &content_json, &model.id, &now, &now],
            ).map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "UPDATE article_translations SET source_hash = ?1, content = ?2, model_id = ?3, updated_at = ?4 WHERE id = ?5",
                rusqlite::params![&source_hash, &content_json, &model.id, &now, &id],
            ).map_err(|e| e.to_string())?;
        }
        if let Some(title) = &translated_title {
            conn.execute(
                "UPDATE scout_articles SET translated_title = ?1 WHERE id = ?2 AND user_id = ?3",
                rusqlite::params![title, &request.article_id, &user_id],
            ).map_err(|e| e.to_string())?;
        }
    }

    Ok(ApiResponse::ok(TranslationResult {
        id,
        content: content_json,
        blocks: None,
    }))
}

fn resolve_model(
    state: &State<'_, AppState>,
    user_id: &str,
    model_id: Option<&str>,
    feature: &str,
) -> Result<TranslationModel, String> {
    let conn = state.db.conn();
    let model = if let Some(model_id) = model_id {
        conn.query_row(
            "SELECT id, base_url, api_key, model_name FROM model_configs WHERE id = ?1 AND user_id = ?2",
            [model_id, user_id],
            |row| {
                Ok(TranslationModel {
                    id: row.get(0)?,
                    base_url: row.get(1)?,
                    api_key: row.get(2)?,
                    model_name: row.get(3)?,
                })
            },
        ).ok()
    } else {
        conn.query_row(
            "SELECT mc.id, mc.base_url, mc.api_key, mc.model_name
             FROM model_configs mc
             JOIN model_bindings mb ON mc.id = mb.model_id
             WHERE mb.user_id = ?1 AND mb.feature = ?2",
            [user_id, feature],
            |row| {
                Ok(TranslationModel {
                    id: row.get(0)?,
                    base_url: row.get(1)?,
                    api_key: row.get(2)?,
                    model_name: row.get(3)?,
                })
            },
        ).ok()
    };

    let Some(model) = model else {
        return Err("请先在设置中为阅读翻译分配语言模型".to_string());
    };
    if model.base_url.trim().is_empty()
        || model.api_key.trim().is_empty()
        || model.model_name.trim().is_empty()
        || model.model_name == "未配置"
    {
        return Err("请先在设置中为阅读翻译分配语言模型".to_string());
    }
    Ok(model)
}

async fn translate_plain_text(model: &TranslationModel, content: &str, target_language: &str) -> Result<String, String> {
    let paragraphs = content
        .split("\n\n")
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    if paragraphs.is_empty() {
        return Ok(String::new());
    }
    Ok(request_translated_paragraphs(model, &paragraphs, target_language).await?.join("\n\n"))
}

async fn request_translated_paragraphs(
    model: &TranslationModel,
    paragraphs: &[String],
    target_language: &str,
) -> Result<Vec<String>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(90))
        .build()
        .map_err(|e| e.to_string())?;
    let mut translated = Vec::new();

    for chunk in paragraphs.chunks(8) {
        let items = chunk
            .iter()
            .enumerate()
            .map(|(index, text)| serde_json::json!({ "index": index, "text": text }))
            .collect::<Vec<_>>();
        let response = client
            .post(format!("{}/chat/completions", model.base_url.trim_end_matches('/')))
            .header("Authorization", format!("Bearer {}", model.api_key))
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "model": model.model_name,
                "messages": [
                    {
                        "role": "system",
                        "content": format!("你是专业图书翻译助手。请把输入数组逐段翻译为 {}，保持一一对应，不要合并、删减、解释或补充。只输出 JSON，格式为 {{\"items\":[{{\"index\":0,\"translation\":\"...\"}}]}}。", target_language)
                    },
                    {
                        "role": "user",
                        "content": serde_json::json!({ "targetLanguage": target_language, "items": items }).to_string()
                    }
                ],
                "stream": false
            }))
            .send()
            .await
            .map_err(|e| format!("翻译模型调用失败：{}", e))?;
        if !response.status().is_success() {
            return Err(format!("翻译模型调用失败：{}", response.status()));
        }
        let data: serde_json::Value = response.json().await.map_err(|_| "翻译模型返回内容无法解析".to_string())?;
        let content = data["choices"][0]["message"]["content"]
            .as_str()
            .ok_or_else(|| "翻译模型未返回有效内容".to_string())?;
        translated.extend(parse_translated_items(content, chunk.len())?);
    }

    Ok(translated)
}

fn parse_translated_items(content: &str, expected_count: usize) -> Result<Vec<String>, String> {
    let text = extract_json_text(content);
    let parsed: serde_json::Value = serde_json::from_str(&text).map_err(|_| "翻译模型返回内容无法解析".to_string())?;
    let items = parsed["items"].as_array().ok_or_else(|| "模型未返回完整翻译结果".to_string())?;
    if items.len() != expected_count {
        return Err("模型未返回完整翻译结果".to_string());
    }
    let mut values = items
        .iter()
        .map(|item| {
            let index = item["index"].as_u64().unwrap_or(u64::MAX) as usize;
            let translation = item["translation"].as_str().unwrap_or("").trim().to_string();
            (index, translation)
        })
        .collect::<Vec<_>>();
    values.sort_by_key(|(index, _)| *index);
    values
        .into_iter()
        .enumerate()
        .map(|(expected_index, (index, translation))| {
            if index != expected_index || translation.is_empty() {
                Err("模型返回的翻译结果顺序或内容无效".to_string())
            } else {
                Ok(translation)
            }
        })
        .collect()
}

fn extract_json_text(content: &str) -> String {
    let trimmed = content.trim();
    match (trimmed.find('{'), trimmed.rfind('}')) {
        (Some(start), Some(end)) if start <= end => trimmed[start..=end].to_string(),
        _ => trimmed.to_string(),
    }
}

fn hash_value<T: Serialize>(value: &T) -> Result<String, String> {
    let mut hasher = Sha256::new();
    hasher.update(serde_json::to_vec(value).map_err(|e| e.to_string())?);
    Ok(hex::encode(hasher.finalize())[..32].to_string())
}

fn collect_article_texts(content: &[ArticleSection]) -> Vec<String> {
    content.iter().flat_map(article_section_texts).collect()
}

fn article_section_texts(section: &ArticleSection) -> Vec<String> {
    match section {
        ArticleSection::Heading { text, .. }
        | ArticleSection::Paragraph { text, .. }
        | ArticleSection::Blockquote { text, .. } => text.clone().into_iter().collect(),
        ArticleSection::List { items, .. } => items.clone().unwrap_or_default(),
        ArticleSection::CodeSection { .. } | ArticleSection::ArticleImage { .. } => Vec::new(),
    }
}

fn fill_article_translations(original: &[ArticleSection], translated: &[String]) -> Vec<ArticleSection> {
    let mut cursor = 0usize;
    original
        .iter()
        .cloned()
        .map(|section| match section {
            ArticleSection::Heading { id, level, text } => ArticleSection::Heading {
                id,
                level,
                text: text.map(|fallback| next_translation(translated, &mut cursor, fallback)),
            },
            ArticleSection::Paragraph { id, text } => ArticleSection::Paragraph {
                id,
                text: text.map(|fallback| next_translation(translated, &mut cursor, fallback)),
            },
            ArticleSection::Blockquote { id, text } => ArticleSection::Blockquote {
                id,
                text: text.map(|fallback| next_translation(translated, &mut cursor, fallback)),
            },
            ArticleSection::List { id, items } => ArticleSection::List {
                id,
                items: items.map(|items| {
                    items
                        .into_iter()
                        .map(|fallback| next_translation(translated, &mut cursor, fallback))
                        .collect()
                }),
            },
            other => other,
        })
        .collect()
}

fn next_translation(translated: &[String], cursor: &mut usize, fallback: String) -> String {
    let value = translated.get(*cursor).cloned().unwrap_or(fallback);
    *cursor += 1;
    value
}
