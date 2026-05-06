use tauri::State;
use bcrypt::{hash, verify, DEFAULT_COST};
use jsonwebtoken::{encode, decode, Header, Validation, EncodingKey, DecodingKey};
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::AppState;
use crate::db::Database;
use crate::models::{User, ApiResponse};
use crate::utils::{generate_id, now_iso};

const JWT_SECRET: &[u8] = b"lumina-desktop-secret-key-2026";
pub const LOCAL_USER_ID: &str = "local";
pub const LOCAL_AUTH_TOKEN: &str = "lumina-local-client";

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    sub: String,
    exp: usize,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    email: String,
    password: String,
    name: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    token: String,
    user: UserProfile,
}

#[derive(Debug, Serialize)]
pub struct UserProfile {
    id: String,
    email: String,
    name: String,
}

fn generate_token(user_id: &str) -> Result<String, jsonwebtoken::errors::Error> {
    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize + 7 * 24 * 3600;

    let claims = Claims {
        sub: user_id.to_string(),
        exp: expiration,
    };

    encode(&Header::default(), &claims, &EncodingKey::from_secret(JWT_SECRET))
}

pub fn verify_token(token: &str) -> Result<String, String> {
    if token == LOCAL_AUTH_TOKEN || token.is_empty() {
        return Ok(LOCAL_USER_ID.to_string());
    }

    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(JWT_SECRET),
        &Validation::default(),
    ).map_err(|e| e.to_string())?;

    Ok(token_data.claims.sub)
}

pub fn ensure_local_user(db: &Database) -> Result<(), String> {
    let conn = db.conn();
    let now = now_iso();

    conn.execute(
        "INSERT INTO users (id, email, password_hash, name, aggregate_schedule, archive_retention_days, auto_archive_after_days, created_at)
         VALUES (?1, ?2, '', ?3, 'manual', 0, 0, ?4)
         ON CONFLICT(id) DO UPDATE SET deleted_at = NULL",
        rusqlite::params![LOCAL_USER_ID, "local@lumina.local", "本地用户", &now],
    )
    .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO reader_settings (user_id, font_size, line_height, font_family, theme, navigation_mode, translation_view)
         VALUES (?1, 16, 1.6, 'system', 'day', 'horizontal', 'original')
         ON CONFLICT(user_id) DO NOTHING",
        rusqlite::params![LOCAL_USER_ID],
    )
    .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO ui_preferences (user_id, sidebar_collapsed)
         VALUES (?1, 0)
         ON CONFLICT(user_id) DO NOTHING",
        rusqlite::params![LOCAL_USER_ID],
    )
    .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO scout_configs (user_id, enabled, sync_interval_minutes, default_relevance_threshold, daily_patch_limit, entry_retention_days)
         VALUES (?1, 1, 60, 0.5, 20, 30)
         ON CONFLICT(user_id) DO NOTHING",
        rusqlite::params![LOCAL_USER_ID],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

#[tauri::command]
pub async fn login(
    state: State<'_, AppState>,
    _request: LoginRequest,
) -> Result<ApiResponse<AuthResponse>, String> {
    ensure_local_user(&state.db)?;
    Ok(ApiResponse::ok(AuthResponse {
        token: LOCAL_AUTH_TOKEN.to_string(),
        user: UserProfile {
            id: LOCAL_USER_ID.to_string(),
            email: "local@lumina.local".to_string(),
            name: "本地用户".to_string(),
        },
    }))
}

#[tauri::command]
pub async fn register(
    state: State<'_, AppState>,
    request: RegisterRequest,
) -> Result<ApiResponse<AuthResponse>, String> {
    let db = state.db.clone();
    let email = request.email;
    let password = request.password;
    let name = request.name;

    crate::utils::run_blocking(move || {
        let conn = db.conn();

        // Check if email exists
        let exists: bool = conn
            .query_row(
                "SELECT 1 FROM users WHERE email = ?1",
                [&email],
                |_| Ok(true),
            )
            .unwrap_or(false);

        if exists {
            return Ok(ApiResponse::err("Email already registered".to_string()));
        }

        let id = generate_id();
        let password_hash = hash(&password, DEFAULT_COST).map_err(|e| e.to_string())?;
        let now = now_iso();

        conn.execute(
            "INSERT INTO users (id, email, password_hash, name, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            [&id, &email, &password_hash, &name, &now],
        ).map_err(|e| e.to_string())?;

        // Create default reader settings
        conn.execute(
            "INSERT INTO reader_settings (user_id, font_size, line_height, font_family, theme, navigation_mode, translation_view) VALUES (?1, 16, 1.6, 'system', 'day', 'horizontal', 'original')",
            [&id],
        ).map_err(|e| e.to_string())?;

        // Create default UI preferences
        conn.execute(
            "INSERT INTO ui_preferences (user_id, sidebar_collapsed) VALUES (?1, 0)",
            [&id],
        ).map_err(|e| e.to_string())?;

        // Create default scout config
        conn.execute(
            "INSERT INTO scout_configs (user_id, enabled, sync_interval_minutes, default_relevance_threshold, daily_patch_limit, entry_retention_days) VALUES (?1, 1, 60, 0.5, 20, 30)",
            [&id],
        ).map_err(|e| e.to_string())?;

        let token = generate_token(&id).map_err(|e| e.to_string())?;
        Ok(ApiResponse::ok(AuthResponse {
            token,
            user: UserProfile {
                id,
                email,
                name,
            },
        }))
    })
    .await?
}

#[tauri::command]
pub fn get_current_user(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<UserProfile>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let user: Option<(String, String, String)> = conn
        .query_row(
            "SELECT id, email, name FROM users WHERE id = ?1 AND deleted_at IS NULL",
            [&user_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .ok();

    match user {
        Some((id, email, name)) => Ok(ApiResponse::ok(UserProfile { id, email, name })),
        None => Ok(ApiResponse::err("User not found".to_string())),
    }
}

#[tauri::command]
pub fn logout() -> Result<ApiResponse<bool>, String> {
    Ok(ApiResponse::ok(true))
}
