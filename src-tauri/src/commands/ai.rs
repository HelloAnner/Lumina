use tauri::State;
use serde::{Deserialize, Serialize};

use crate::AppState;
use crate::models::ApiResponse;
use crate::commands::auth::verify_token;

#[derive(Debug, Deserialize)]
pub struct ExplainRequest {
    content: String,
    context: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ExplainResponse {
    text: String,
    source: String,
}

#[derive(Debug, Deserialize)]
pub struct ChatRequest {
    messages: Vec<ChatMessage>,
    model_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
pub struct ChatResponse {
    content: String,
}

#[derive(Debug, Deserialize)]
pub struct GenerateArticleRequest {
    viewpoint_id: String,
    model_id: Option<String>,
}

fn get_model_for_feature(
    state: &State<'_, AppState>,
    user_id: &str,
    feature: &str,
) -> Result<Option<(String, String, String)>, String> {
    let conn = state.db.conn();

    let model: Option<(String, String, String)> = conn
        .query_row(
            "SELECT mc.base_url, mc.api_key, mc.model_name
             FROM model_configs mc
             JOIN model_bindings mb ON mc.id = mb.model_id
             WHERE mb.user_id = ?1 AND mb.feature = ?2",
            [user_id, feature],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .ok();

    Ok(model)
}

#[tauri::command]
pub async fn explain(
    state: State<'_, AppState>,
    token: String,
    request: ExplainRequest,
) -> Result<ApiResponse<ExplainResponse>, String> {
    let user_id = verify_token(&token)?;

    let model = get_model_for_feature(&state, &user_id, "instant_explain")?;

    if let Some((base_url, api_key, model_name)) = model {
        if !base_url.is_empty() && !api_key.is_empty() && model_name != "未配置" {
            let client = reqwest::Client::new();
            let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));
            let context = request.context.unwrap_or_else(|| "无".to_string());

            let response = client
                .post(&url)
                .header("Authorization", format!("Bearer {}", api_key))
                .header("Content-Type", "application/json")
                .json(&serde_json::json!({
                    "model": model_name,
                    "messages": [
                        {
                            "role": "user",
                            "content": format!("请对以下文字进行深度解析和扩展：\n{}\n\n上下文：{}", request.content, context)
                        }
                    ],
                    "stream": false
                }))
                .send()
                .await
                .map_err(|e| e.to_string())?;

            if response.status().is_success() {
                let data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
                let text = data["choices"][0]["message"]["content"]
                    .as_str()
                    .unwrap_or("未获取到模型输出。")
                    .to_string();
                return Ok(ApiResponse::ok(ExplainResponse {
                    text,
                    source: "model".to_string(),
                }));
            }
        }
    }

    // Fallback response
    let preview = if request.content.len() > 18 {
        format!("{}...", &request.content[..18])
    } else {
        request.content.clone()
    };

    Ok(ApiResponse::ok(ExplainResponse {
        text: format!("当前未配置解释模型。\n\n本地解释：这段内容强调\"{}\"，建议把它放回所在章节与个人批注一起看，通常能更快找到作者真正想表达的因果关系。", preview),
        source: "local".to_string(),
    }))
}

#[tauri::command]
pub async fn chat(
    state: State<'_, AppState>,
    token: String,
    request: ChatRequest,
) -> Result<ApiResponse<ChatResponse>, String> {
    let user_id = verify_token(&token)?;

    let model = if let Some(model_id) = &request.model_id {
        let conn = state.db.conn();
        conn.query_row(
            "SELECT base_url, api_key, model_name FROM model_configs WHERE id = ?1 AND user_id = ?2",
            [model_id, &user_id],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)),
        ).ok()
    } else {
        get_model_for_feature(&state, &user_id, "note_chat")?
    };

    if let Some((base_url, api_key, model_name)) = model {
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
            let content = data["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("")
                .to_string();
            return Ok(ApiResponse::ok(ChatResponse { content }));
        }
    }

    Ok(ApiResponse::err("No model configured".to_string()))
}

#[tauri::command]
pub async fn generate_article(
    state: State<'_, AppState>,
    token: String,
    request: GenerateArticleRequest,
) -> Result<ApiResponse<String>, String> {
    let user_id = verify_token(&token)?;

    let model = get_model_for_feature(&state, &user_id, "article_generate")?;

    if let Some((base_url, api_key, model_name)) = model {
        // Get viewpoint content
        let content: String = {
            let conn = state.db.conn();
            let viewpoint_content: Option<String> = conn
                .query_row(
                    "SELECT article_content FROM viewpoints WHERE id = ?1 AND user_id = ?2",
                    [&request.viewpoint_id, &user_id],
                    |row| row.get(0),
                )
                .ok();
            viewpoint_content.unwrap_or_default()
        };
        let client = reqwest::Client::new();
        let url = format!("{}/chat/completions", base_url.trim_end_matches('/'));

        let response = client
            .post(&url)
            .header("Authorization", format!("Bearer {}", api_key))
            .header("Content-Type", "application/json")
            .json(&serde_json::json!({
                "model": model_name,
                "messages": [
                    {
                        "role": "system",
                        "content": "You are a writing assistant. Generate a well-structured article based on the provided notes."
                    },
                    {
                        "role": "user",
                        "content": format!("Based on the following notes, generate a comprehensive article:\n\n{}", content)
                    }
                ],
                "stream": false
            }))
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if response.status().is_success() {
            let data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;
            let article = data["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("")
                .to_string();
            return Ok(ApiResponse::ok(article));
        }
    }

    Ok(ApiResponse::err("No model configured for article generation".to_string()))
}
