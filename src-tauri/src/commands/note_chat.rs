use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::{ApiResponse};
use crate::commands::auth::verify_token;
use crate::utils::{generate_id, now_iso};

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    viewpoint_id: String,
    messages: Vec<ChatMessage>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    id: String,
    role: String,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    action: Option<serde_json::Value>,
    created_at: String,
}

#[derive(Debug, Serialize)]
pub struct ChatResponse {
    message: ChatMessage,
}

#[tauri::command]
pub async fn note_chat(
    state: State<'_, AppState>,
    token: String,
    request: ChatRequest,
) -> Result<ApiResponse<ChatResponse>, String> {
    let user_id = verify_token(&token)?;

    // Get model for note_chat feature
    let model: Option<(String, String, String)> = {
        let conn = state.db.conn();
        conn
            .query_row(
                "SELECT mc.base_url, mc.api_key, mc.model_name
                 FROM model_configs mc
                 JOIN model_bindings mb ON mc.id = mb.model_id
                 WHERE mb.user_id = ?1 AND mb.feature = 'note_chat'",
                [&user_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .ok()
    };

    let response_content = if let Some((base_url, api_key, model_name)) = model {
        let client = reqwest::Client::new();
        let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));

        let messages: Vec<serde_json::Value> = request
            .messages
            .iter()
            .map(|m| {
                serde_json::json!({
                    "role": m.role,
                    "content": m.content
                })
            })
            .collect();

        let response = client
            .post(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "model": model_name,
                "messages": messages,
                "stream": false
            }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if response.status().is_success() {
            let data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
            data["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("抱歉，我无法处理这个请求。")
                .to_string()
        } else {
            "抱歉，模型服务暂时不可用。".to_string()
        }
    } else {
        // Fallback response
        "当前未配置对话模型。请在设置中配置一个语言模型以启用 AI 对话功能。".to_string()
    };

    let message = ChatMessage {
        id: generate_id(),
        role: "assistant".to_string(),
        content: response_content,
        action: None,
        created_at: now_iso(),
    };

    // Save to history
    let conn = state.db.conn();
    conn.execute(
        "INSERT INTO note_chat_history (id, user_id, viewpoint_id, role, content, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        rusqlite::params![&message.id, &user_id, &request.viewpoint_id, &message.role, &message.content, &message.created_at],
    ).map_err(|e| e.to_string())?;

    Ok(ApiResponse::ok(ChatResponse { message }))
}
