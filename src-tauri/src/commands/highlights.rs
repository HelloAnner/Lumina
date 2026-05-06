use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{Highlight, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Deserialize)]
pub struct CreateHighlightRequest {
    book_id: Option<String>,
    format: Option<String>,
    asset_type: Option<String>,
    source_type: Option<String>,
    article_id: Option<String>,
    source_title: Option<String>,
    source_section_title: Option<String>,
    content_mode: Option<String>,
    target_language: Option<String>,
    counterpart_content: Option<String>,
    counterpart_para_offset_start: Option<i64>,
    counterpart_para_offset_end: Option<i64>,
    page_index: Option<i64>,
    para_offset_start: Option<i64>,
    para_offset_end: Option<i64>,
    cfi_range: Option<String>,
    chapter_href: Option<String>,
    image_url: Option<String>,
    image_object_key: Option<String>,
    image_alt: Option<String>,
    content: String,
    note: Option<String>,
    color: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateHighlightRequest {
    content: Option<String>,
    note: Option<String>,
    color: Option<String>,
    status: Option<String>,
    counterpart_content: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HighlightReference {
    id: String,
    content: String,
    book_title: String,
}

#[tauri::command]
pub fn list_highlights(
    state: State<'_, AppState>,
    token: String,
    book_id: Option<String>,
    article_id: Option<String>,
) -> Result<ApiResponse<Vec<Highlight>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut sql = "SELECT id, user_id, book_id, format, asset_type, source_type, article_id, source_title, source_section_title, content_mode, target_language, counterpart_content, counterpart_para_offset_start, counterpart_para_offset_end, page_index, pdf_rects, para_offset_start, para_offset_end, cfi_range, chapter_href, image_url, image_object_key, image_alt, content, note, color, status, created_at FROM highlights WHERE user_id = ?1".to_string();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = vec![Box::new(user_id.clone())];

    if let Some(bid) = &book_id {
        sql.push_str(" AND book_id = ?2");
        params.push(Box::new(bid.clone()));
    }
    if let Some(aid) = &article_id {
        sql.push_str(" AND article_id = ?2");
        params.push(Box::new(aid.clone()));
    }

    sql.push_str(" ORDER BY created_at DESC");

    let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

    let highlights = stmt
        .query_map(param_refs.as_slice(), |row| {
            Ok(Highlight {
                id: row.get(0)?,
                user_id: row.get(1)?,
                book_id: row.get(2).ok(),
                format: row.get(3).ok(),
                asset_type: row.get(4).ok(),
                source_type: row.get(5).ok(),
                article_id: row.get(6).ok(),
                source_title: row.get(7).ok(),
                source_section_title: row.get(8).ok(),
                content_mode: row.get(9).ok(),
                target_language: row.get(10).ok(),
                counterpart_content: row.get(11).ok(),
                counterpart_para_offset_start: row.get(12).ok(),
                counterpart_para_offset_end: row.get(13).ok(),
                page_index: row.get(14).ok(),
                pdf_rects: None,
                para_offset_start: row.get(16).ok(),
                para_offset_end: row.get(17).ok(),
                cfi_range: row.get(18).ok(),
                chapter_href: row.get(19).ok(),
                image_url: row.get(20).ok(),
                image_object_key: row.get(21).ok(),
                image_alt: row.get(22).ok(),
                content: row.get(23)?,
                note: row.get(24).ok(),
                color: row.get(25)?,
                status: row.get(26)?,
                created_at: row.get(27)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(highlights))
}

#[tauri::command]
pub fn create_highlight(
    state: State<'_, AppState>,
    token: String,
    request: CreateHighlightRequest,
) -> Result<ApiResponse<Highlight>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let now = now_iso();

    conn.execute(
        "INSERT INTO highlights (id, user_id, book_id, format, asset_type, source_type, article_id, source_title, source_section_title, content_mode, target_language, counterpart_content, counterpart_para_offset_start, counterpart_para_offset_end, page_index, para_offset_start, para_offset_end, cfi_range, chapter_href, image_url, image_object_key, image_alt, content, note, color, status, created_at)
        VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, 'PENDING', ?26)",
        rusqlite::params![
            &id, &user_id, &request.book_id, &request.format, &request.asset_type, &request.source_type, &request.article_id,
            &request.source_title, &request.source_section_title, &request.content_mode, &request.target_language,
            &request.counterpart_content, &request.counterpart_para_offset_start, &request.counterpart_para_offset_end,
            &request.page_index, &request.para_offset_start, &request.para_offset_end, &request.cfi_range,
            &request.chapter_href, &request.image_url, &request.image_object_key, &request.image_alt,
            &request.content, &request.note, &request.color, &now,
        ],
    ).map_err(|e| e.to_string())?;

    let highlight = conn
        .query_row(
            "SELECT id, user_id, book_id, format, asset_type, source_type, article_id, source_title, source_section_title, content_mode, target_language, counterpart_content, counterpart_para_offset_start, counterpart_para_offset_end, page_index, para_offset_start, para_offset_end, cfi_range, chapter_href, image_url, image_object_key, image_alt, content, note, color, status, created_at FROM highlights WHERE id = ?1",
            [&id],
            |row| {
                Ok(Highlight {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    book_id: row.get(2).ok(),
                    format: row.get(3).ok(),
                    asset_type: row.get(4).ok(),
                    source_type: row.get(5).ok(),
                    article_id: row.get(6).ok(),
                    source_title: row.get(7).ok(),
                    source_section_title: row.get(8).ok(),
                    content_mode: row.get(9).ok(),
                    target_language: row.get(10).ok(),
                    counterpart_content: row.get(11).ok(),
                    counterpart_para_offset_start: row.get(12).ok(),
                    counterpart_para_offset_end: row.get(13).ok(),
                    page_index: row.get(14).ok(),
                    pdf_rects: None,
                    para_offset_start: row.get(15).ok(),
                    para_offset_end: row.get(16).ok(),
                    cfi_range: row.get(17).ok(),
                    chapter_href: row.get(18).ok(),
                    image_url: row.get(19).ok(),
                    image_object_key: row.get(20).ok(),
                    image_alt: row.get(21).ok(),
                    content: row.get(22)?,
                    note: row.get(23).ok(),
                    color: row.get(24)?,
                    status: row.get(25)?,
                    created_at: row.get(26)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(highlight))
}

#[tauri::command]
pub fn update_highlight(
    state: State<'_, AppState>,
    token: String,
    highlight_id: String,
    request: UpdateHighlightRequest,
) -> Result<ApiResponse<Highlight>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    if let Some(content) = &request.content {
        conn.execute("UPDATE highlights SET content = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![content, &highlight_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(note) = &request.note {
        conn.execute("UPDATE highlights SET note = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![note, &highlight_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(color) = &request.color {
        conn.execute("UPDATE highlights SET color = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![color, &highlight_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(status) = &request.status {
        conn.execute("UPDATE highlights SET status = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![status, &highlight_id, &user_id])
            .map_err(|e| e.to_string())?;
    }
    if let Some(counterpart) = &request.counterpart_content {
        conn.execute("UPDATE highlights SET counterpart_content = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![counterpart, &highlight_id, &user_id])
            .map_err(|e| e.to_string())?;
    }

    let highlight = conn
        .query_row(
            "SELECT id, user_id, book_id, format, asset_type, source_type, article_id, source_title, source_section_title, content_mode, target_language, counterpart_content, counterpart_para_offset_start, counterpart_para_offset_end, page_index, para_offset_start, para_offset_end, cfi_range, chapter_href, image_url, image_object_key, image_alt, content, note, color, status, created_at FROM highlights WHERE id = ?1 AND user_id = ?2",
            [&highlight_id, &user_id],
            |row| {
                Ok(Highlight {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    book_id: row.get(2).ok(),
                    format: row.get(3).ok(),
                    asset_type: row.get(4).ok(),
                    source_type: row.get(5).ok(),
                    article_id: row.get(6).ok(),
                    source_title: row.get(7).ok(),
                    source_section_title: row.get(8).ok(),
                    content_mode: row.get(9).ok(),
                    target_language: row.get(10).ok(),
                    counterpart_content: row.get(11).ok(),
                    counterpart_para_offset_start: row.get(12).ok(),
                    counterpart_para_offset_end: row.get(13).ok(),
                    page_index: row.get(14).ok(),
                    pdf_rects: None,
                    para_offset_start: row.get(15).ok(),
                    para_offset_end: row.get(16).ok(),
                    cfi_range: row.get(17).ok(),
                    chapter_href: row.get(18).ok(),
                    image_url: row.get(19).ok(),
                    image_object_key: row.get(20).ok(),
                    image_alt: row.get(21).ok(),
                    content: row.get(22)?,
                    note: row.get(23).ok(),
                    color: row.get(24)?,
                    status: row.get(25)?,
                    created_at: row.get(26)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(highlight))
}

#[tauri::command]
pub fn delete_highlight(
    state: State<'_, AppState>,
    token: String,
    highlight_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    conn.execute(
        "DELETE FROM highlights WHERE id = ?1 AND user_id = ?2",
        [&highlight_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub fn get_highlight_references(
    state: State<'_, AppState>,
    token: String,
    highlight_id: String,
) -> Result<ApiResponse<Vec<HighlightReference>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    // Get the highlight content to search for similar ones
    let highlight: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT content, book_id FROM highlights WHERE id = ?1 AND user_id = ?2",
            [&highlight_id, &user_id],
            |row| Ok((row.get(0)?, row.get(1).ok())),
        )
        .ok();

    let mut references = vec![];
    if let Some((content, book_id)) = highlight {
        let content_preview = if content.len() > 50 { &content[..50] } else { &content };
        let mut stmt = conn
            .prepare("SELECT h.id, h.content, b.title FROM highlights h LEFT JOIN books b ON h.book_id = b.id WHERE h.user_id = ?1 AND h.id != ?2 AND h.content LIKE ?3 LIMIT 10")
            .map_err(|e| e.to_string())?;

        let like_pattern = format!("%{}%", content_preview);
        let refs = stmt
            .query_map(rusqlite::params![&user_id, &highlight_id, &like_pattern], |row| {
                Ok(HighlightReference {
                    id: row.get(0)?,
                    content: row.get(1)?,
                    book_title: row.get(2).unwrap_or_default(),
                })
            })
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;

        references = refs;
    }

    Ok(ApiResponse::ok(references))
}
