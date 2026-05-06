use tauri::{State, Manager};
use std::fs;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{Book, TocItem, ReaderSection, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

fn get_storage_dir(app_handle: &tauri::AppHandle) -> PathBuf {
    let dir = crate::utils::app_data_dir(app_handle).join("storage");
    fs::create_dir_all(&dir).ok();
    dir
}

#[derive(Debug, Deserialize)]
pub struct CreateBookRequest {
    title: String,
    author: Option<String>,
    format: String,
    tags: Option<Vec<String>>,
    synopsis: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateBookRequest {
    title: Option<String>,
    author: Option<String>,
    tags: Option<Vec<String>>,
    status: Option<String>,
    synopsis: Option<String>,
    total_pages: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct BookProgress {
    read_progress: f64,
    last_read_at: Option<String>,
}

#[tauri::command]
pub fn list_books(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<Book>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, user_id, title, author, format, file_path, cover_path, cover_variant, total_pages, read_progress, last_read_at, tags, status, synopsis, toc, content, object_bucket, object_key, created_at FROM books WHERE user_id = ?1 ORDER BY created_at DESC")
        .map_err(|e| e.to_string())?;

    let books = stmt
        .query_map([&user_id], |row| {
            let tags_str: String = row.get(11)?;
            let toc_str: String = row.get(14)?;
            let content_str: String = row.get(15)?;
            Ok(Book {
                id: row.get(0)?,
                user_id: row.get(1)?,
                title: row.get(2)?,
                author: row.get(3).ok(),
                format: row.get(4)?,
                file_path: row.get(5)?,
                cover_path: row.get(6).ok(),
                cover_variant: row.get(7).ok(),
                total_pages: row.get(8).ok(),
                read_progress: row.get(9)?,
                last_read_at: row.get(10).ok(),
                tags: serde_json::from_str(&tags_str).unwrap_or_default(),
                status: row.get(12)?,
                synopsis: row.get(13).ok(),
                toc: serde_json::from_str(&toc_str).unwrap_or_default(),
                content: serde_json::from_str(&content_str).unwrap_or_default(),
                object_bucket: row.get(16).ok(),
                object_key: row.get(17).ok(),
                created_at: row.get(18)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(books))
}

#[tauri::command]
pub fn get_book(
    state: State<'_, AppState>,
    token: String,
    book_id: String,
) -> Result<ApiResponse<Book>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let book = conn
        .query_row(
            "SELECT id, user_id, title, author, format, file_path, cover_path, cover_variant, total_pages, read_progress, last_read_at, tags, status, synopsis, toc, content, object_bucket, object_key, created_at FROM books WHERE id = ?1 AND user_id = ?2",
            [&book_id, &user_id],
            |row| {
                let tags_str: String = row.get(11)?;
                let toc_str: String = row.get(14)?;
                let content_str: String = row.get(15)?;
                Ok(Book {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    title: row.get(2)?,
                    author: row.get(3).ok(),
                    format: row.get(4)?,
                    file_path: row.get(5)?,
                    cover_path: row.get(6).ok(),
                    cover_variant: row.get(7).ok(),
                    total_pages: row.get(8).ok(),
                    read_progress: row.get(9)?,
                    last_read_at: row.get(10).ok(),
                    tags: serde_json::from_str(&tags_str).unwrap_or_default(),
                    status: row.get(12)?,
                    synopsis: row.get(13).ok(),
                    toc: serde_json::from_str(&toc_str).unwrap_or_default(),
                    content: serde_json::from_str(&content_str).unwrap_or_default(),
                    object_bucket: row.get(16).ok(),
                    object_key: row.get(17).ok(),
                    created_at: row.get(18)?,
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(book))
}

#[tauri::command]
pub fn create_book(
    state: State<'_, AppState>,
    token: String,
    request: CreateBookRequest,
) -> Result<ApiResponse<Book>, String> {
    let user_id = verify_token(&token)?;
    let id = generate_id();
    let now = now_iso();
    {
        let conn = state.db.conn();
        conn.execute(
            "INSERT INTO books (id, user_id, title, author, format, file_path, tags, status, synopsis, read_progress, toc, content, created_at) VALUES (?1, ?2, ?3, ?4, ?5, '', ?6, 'READY', ?7, 0, '[]', '[]', ?8)",
            rusqlite::params![
                &id,
                &user_id,
                &request.title,
                &request.author,
                &request.format,
                serde_json::to_string(&request.tags.unwrap_or_default()).unwrap(),
                &request.synopsis,
                &now,
            ],
        ).map_err(|e| e.to_string())?;
    }

    get_book(state, token, id)
}

#[tauri::command]
pub fn update_book(
    state: State<'_, AppState>,
    token: String,
    book_id: String,
    request: UpdateBookRequest,
) -> Result<ApiResponse<Book>, String> {
    let user_id = verify_token(&token)?;
    {
        let conn = state.db.conn();
        if let Some(title) = &request.title {
            conn.execute("UPDATE books SET title = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![title, &book_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(author) = &request.author {
            conn.execute("UPDATE books SET author = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![author, &book_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(tags) = &request.tags {
            conn.execute("UPDATE books SET tags = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![serde_json::to_string(tags).unwrap(), &book_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(status) = &request.status {
            conn.execute("UPDATE books SET status = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![status, &book_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(synopsis) = &request.synopsis {
            conn.execute("UPDATE books SET synopsis = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![synopsis, &book_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(total_pages) = request.total_pages {
            conn.execute("UPDATE books SET total_pages = ?1 WHERE id = ?2 AND user_id = ?3", rusqlite::params![total_pages, &book_id, &user_id])
                .map_err(|e| e.to_string())?;
        }
    }

    get_book(state, token, book_id)
}

#[tauri::command]
pub fn delete_book(
    state: State<'_, AppState>,
    token: String,
    book_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    // Delete associated file if exists
    let file_path: Option<String> = conn
        .query_row(
            "SELECT file_path FROM books WHERE id = ?1 AND user_id = ?2",
            [&book_id, &user_id],
            |row| row.get(0),
        )
        .ok();

    if let Some(path) = file_path {
        if !path.is_empty() && std::path::Path::new(&path).exists() {
            let _ = fs::remove_file(&path);
        }
    }

    conn.execute(
        "DELETE FROM books WHERE id = ?1 AND user_id = ?2",
        [&book_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}

#[tauri::command]
pub async fn upload_book_file(
    app_handle: tauri::AppHandle,
    state: State<'_, AppState>,
    token: String,
    book_id: String,
    file_name: String,
    file_data: Vec<u8>,
) -> Result<ApiResponse<Book>, String> {
    let user_id = verify_token(&token)?;
    let db = state.db.clone();

    let book = crate::utils::run_blocking(move || {
        let storage_dir = get_storage_dir(&app_handle);
        let book_dir = storage_dir.join("books").join(&user_id).join(&book_id);
        fs::create_dir_all(&book_dir).map_err(|e| e.to_string())?;

        let file_path = book_dir.join(&file_name);
        fs::write(&file_path, &file_data).map_err(|e| e.to_string())?;

        let path_str = file_path.to_string_lossy().to_string();
        {
            let conn = db.conn();
            conn.execute(
                "UPDATE books SET file_path = ?1, object_key = ?2 WHERE id = ?3 AND user_id = ?4",
                rusqlite::params![&path_str, format!("books/{}/{}/{}", user_id, book_id, file_name), &book_id, &user_id],
            ).map_err(|e| e.to_string())?;
        }

        // Fetch updated book
        let conn = db.conn();
        let book = conn
            .query_row(
                "SELECT id, user_id, title, author, format, file_path, cover_path, cover_variant, total_pages, read_progress, last_read_at, tags, status, synopsis, toc, content, object_bucket, object_key, created_at FROM books WHERE id = ?1 AND user_id = ?2",
                [&book_id, &user_id],
                |row| {
                    let tags_str: String = row.get(11)?;
                    let toc_str: String = row.get(14)?;
                    let content_str: String = row.get(15)?;
                    Ok(Book {
                        id: row.get(0)?,
                        user_id: row.get(1)?,
                        title: row.get(2)?,
                        author: row.get(3).ok(),
                        format: row.get(4)?,
                        file_path: row.get(5)?,
                        cover_path: row.get(6).ok(),
                        cover_variant: row.get(7).ok(),
                        total_pages: row.get(8).ok(),
                        read_progress: row.get(9)?,
                        last_read_at: row.get(10).ok(),
                        tags: serde_json::from_str(&tags_str).unwrap_or_default(),
                        status: row.get(12)?,
                        synopsis: row.get(13).ok(),
                        toc: serde_json::from_str(&toc_str).unwrap_or_default(),
                        content: serde_json::from_str(&content_str).unwrap_or_default(),
                        object_bucket: row.get(16).ok(),
                        object_key: row.get(17).ok(),
                        created_at: row.get(18)?,
                    })
                },
            )
            .map_err(|e| e.to_string())?;
        Ok::<Book, String>(book)
    })
    .await??;

    Ok(ApiResponse::ok(book))
}

#[tauri::command]
pub async fn get_book_file(
    state: State<'_, AppState>,
    token: String,
    book_id: String,
) -> Result<ApiResponse<Vec<u8>>, String> {
    let user_id = verify_token(&token)?;
    let db = state.db.clone();

    let data = crate::utils::run_blocking(move || {
        let conn = db.conn();
        let file_path: String = conn
            .query_row(
                "SELECT file_path FROM books WHERE id = ?1 AND user_id = ?2",
                [&book_id, &user_id],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;

        let data = fs::read(&file_path).map_err(|e| e.to_string())?;
        Ok::<Vec<u8>, String>(data)
    })
    .await??;

    Ok(ApiResponse::ok(data))
}

#[tauri::command]
pub async fn upload_book_cover(
    app_handle: tauri::AppHandle,
    state: State<'_, AppState>,
    token: String,
    book_id: String,
    image_data: Vec<u8>,
) -> Result<ApiResponse<Book>, String> {
    let user_id = verify_token(&token)?;
    let db = state.db.clone();

    let book = crate::utils::run_blocking(move || {
        let storage_dir = get_storage_dir(&app_handle);
        let cover_dir = storage_dir.join("covers").join(&user_id);
        fs::create_dir_all(&cover_dir).map_err(|e| e.to_string())?;

        let cover_path = cover_dir.join(format!("{}.jpg", book_id));
        fs::write(&cover_path, &image_data).map_err(|e| e.to_string())?;

        let path_str = cover_path.to_string_lossy().to_string();
        {
            let conn = db.conn();
            conn.execute(
                "UPDATE books SET cover_path = ?1 WHERE id = ?2 AND user_id = ?3",
                [&path_str, &book_id, &user_id],
            ).map_err(|e| e.to_string())?;
        }

        // Fetch updated book
        let conn = db.conn();
        let book = conn
            .query_row(
                "SELECT id, user_id, title, author, format, file_path, cover_path, cover_variant, total_pages, read_progress, last_read_at, tags, status, synopsis, toc, content, object_bucket, object_key, created_at FROM books WHERE id = ?1 AND user_id = ?2",
                [&book_id, &user_id],
                |row| {
                    let tags_str: String = row.get(11)?;
                    let toc_str: String = row.get(14)?;
                    let content_str: String = row.get(15)?;
                    Ok(Book {
                        id: row.get(0)?,
                        user_id: row.get(1)?,
                        title: row.get(2)?,
                        author: row.get(3).ok(),
                        format: row.get(4)?,
                        file_path: row.get(5)?,
                        cover_path: row.get(6).ok(),
                        cover_variant: row.get(7).ok(),
                        total_pages: row.get(8).ok(),
                        read_progress: row.get(9)?,
                        last_read_at: row.get(10).ok(),
                        tags: serde_json::from_str(&tags_str).unwrap_or_default(),
                        status: row.get(12)?,
                        synopsis: row.get(13).ok(),
                        toc: serde_json::from_str(&toc_str).unwrap_or_default(),
                        content: serde_json::from_str(&content_str).unwrap_or_default(),
                        object_bucket: row.get(16).ok(),
                        object_key: row.get(17).ok(),
                        created_at: row.get(18)?,
                    })
                },
            )
            .map_err(|e| e.to_string())?;
        Ok::<Book, String>(book)
    })
    .await??;

    Ok(ApiResponse::ok(book))
}

#[tauri::command]
pub async fn get_book_cover(
    state: State<'_, AppState>,
    token: String,
    book_id: String,
) -> Result<ApiResponse<Vec<u8>>, String> {
    let user_id = verify_token(&token)?;
    let db = state.db.clone();

    let data = crate::utils::run_blocking(move || {
        let conn = db.conn();
        let cover_path: Option<String> = conn
            .query_row(
                "SELECT cover_path FROM books WHERE id = ?1 AND user_id = ?2",
                [&book_id, &user_id],
                |row| row.get(0),
            )
            .ok();

        match cover_path {
            Some(path) if !path.is_empty() => {
                let data = fs::read(&path).map_err(|e| e.to_string())?;
                Ok::<Vec<u8>, String>(data)
            }
            _ => Err("No cover found".to_string()),
        }
    })
    .await??;

    Ok(ApiResponse::ok(data))
}

#[tauri::command]
pub fn update_book_progress(
    state: State<'_, AppState>,
    token: String,
    book_id: String,
    progress: f64,
) -> Result<ApiResponse<BookProgress>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let now = now_iso();

    conn.execute(
        "UPDATE books SET read_progress = ?1, last_read_at = ?2 WHERE id = ?3 AND user_id = ?4",
        rusqlite::params![progress, &now, &book_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(BookProgress {
        read_progress: progress,
        last_read_at: Some(now),
    }))
}

#[tauri::command]
pub fn get_book_progress(
    state: State<'_, AppState>,
    token: String,
    book_id: String,
) -> Result<ApiResponse<BookProgress>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let progress = conn
        .query_row(
            "SELECT read_progress, last_read_at FROM books WHERE id = ?1 AND user_id = ?2",
            [&book_id, &user_id],
            |row| {
                Ok(BookProgress {
                    read_progress: row.get(0)?,
                    last_read_at: row.get(1).ok(),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(progress))
}

#[tauri::command]
pub fn get_pdf_page_images(
    state: State<'_, AppState>,
    token: String,
    book_id: String,
) -> Result<ApiResponse<Vec<String>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let _ = conn
        .query_row(
            "SELECT 1 FROM books WHERE id = ?1 AND user_id = ?2",
            [&book_id, &user_id],
            |_| Ok(true),
        )
        .map_err(|_| "Book not found".to_string())?;

    // Return empty for now - PDF page images will be generated on demand
    Ok(ApiResponse::ok(vec![]))
}

#[tauri::command]
pub fn rebuild_pdf_page_images(
    _state: State<'_, AppState>,
    _token: String,
    _book_id: String,
) -> Result<ApiResponse<bool>, String> {
    // PDF page image generation is handled client-side or on-demand
    Ok(ApiResponse::ok(true))
}
