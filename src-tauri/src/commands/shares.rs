use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{ShareLink, ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Deserialize)]
pub struct CreateShareRequest {
    resource_type: String,
    resource_id: String,
    duration: Option<String>,
}

#[tauri::command]
pub fn create_share_link(
    state: State<'_, AppState>,
    token: String,
    request: CreateShareRequest,
) -> Result<ApiResponse<ShareLink>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let id = generate_id();
    let token_str = generate_id();
    let now = now_iso();

    let expires_at = match request.duration.as_deref() {
        Some("24h") => {
            let exp = chrono::Utc::now() + chrono::Duration::hours(24);
            Some(exp.to_rfc3339())
        }
        Some("7d") => {
            let exp = chrono::Utc::now() + chrono::Duration::days(7);
            Some(exp.to_rfc3339())
        }
        Some("30d") => {
            let exp = chrono::Utc::now() + chrono::Duration::days(30);
            Some(exp.to_rfc3339())
        }
        _ => None,
    };

    conn.execute(
        "INSERT INTO share_links (id, token, owner_user_id, resource_type, resource_id, expires_at, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![&id, &token_str, &user_id, &request.resource_type, &request.resource_id, &expires_at, &now],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(ShareLink {
        id,
        token: token_str,
        owner_user_id: user_id,
        resource_type: request.resource_type,
        resource_id: request.resource_id,
        expires_at,
        created_at: now,
        last_accessed_at: None,
        revoked_at: None,
    }))
}

#[tauri::command]
pub fn get_share_link(
    state: State<'_, AppState>,
    token: String,
    share_id: String,
) -> Result<ApiResponse<ShareLink>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let link = conn
        .query_row(
            "SELECT id, token, owner_user_id, resource_type, resource_id, expires_at, created_at, last_accessed_at, revoked_at FROM share_links WHERE id = ?1 AND owner_user_id = ?2",
            [&share_id, &user_id],
            |row| {
                Ok(ShareLink {
                    id: row.get(0)?,
                    token: row.get(1)?,
                    owner_user_id: row.get(2)?,
                    resource_type: row.get(3)?,
                    resource_id: row.get(4)?,
                    expires_at: row.get(5).ok(),
                    created_at: row.get(6)?,
                    last_accessed_at: row.get(7).ok(),
                    revoked_at: row.get(8).ok(),
                })
            },
        )
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(link))
}

#[tauri::command]
pub fn list_share_links(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<Vec<ShareLink>>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut stmt = conn
        .prepare("SELECT id, token, owner_user_id, resource_type, resource_id, expires_at, created_at, last_accessed_at, revoked_at FROM share_links WHERE owner_user_id = ?1 AND revoked_at IS NULL ORDER BY created_at DESC")
        .map_err(|e| e.to_string())?;

    let links = stmt
        .query_map([&user_id], |row| {
            Ok(ShareLink {
                id: row.get(0)?,
                token: row.get(1)?,
                owner_user_id: row.get(2)?,
                resource_type: row.get(3)?,
                resource_id: row.get(4)?,
                expires_at: row.get(5).ok(),
                created_at: row.get(6)?,
                last_accessed_at: row.get(7).ok(),
                revoked_at: row.get(8).ok(),
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(links))
}

#[tauri::command]
pub fn revoke_share_link(
    state: State<'_, AppState>,
    token: String,
    share_id: String,
) -> Result<ApiResponse<bool>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();
    let now = now_iso();

    conn.execute(
        "UPDATE share_links SET revoked_at = ?1 WHERE id = ?2 AND owner_user_id = ?3",
        [&now, &share_id, &user_id],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(true))
}
