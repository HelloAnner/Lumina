use tauri::State;
use serde::{Serialize, Deserialize};

use crate::AppState;
use crate::models::ApiResponse;
use crate::commands::auth::verify_token;

#[derive(Debug, Serialize)]
pub struct GraphNode {
    id: String,
    label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    group: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    val: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct GraphLink {
    source: String,
    target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct GraphData {
    nodes: Vec<GraphNode>,
    links: Vec<GraphLink>,
}

#[tauri::command]
pub fn get_graph_data(
    state: State<'_, AppState>,
    token: String,
) -> Result<ApiResponse<GraphData>, String> {
    let user_id = verify_token(&token)?;
    let conn = state.db.conn();

    let mut nodes = Vec::new();
    let mut links = Vec::new();

    // Add viewpoint nodes
    let mut stmt = conn
        .prepare("SELECT id, title, is_folder FROM viewpoints WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let viewpoints = stmt
        .query_map([&user_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)? != 0))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    for (id, title, is_folder) in viewpoints {
        nodes.push(GraphNode {
            id: id.clone(),
            label: title,
            group: Some(if is_folder { "folder".to_string() } else { "viewpoint".to_string() }),
            val: Some(1.0),
        });
    }

    // Add viewpoint relations as links
    let mut stmt = conn
        .prepare("SELECT source_id, target_id, weight FROM viewpoint_relations WHERE source_id IN (SELECT id FROM viewpoints WHERE user_id = ?1)")
        .map_err(|e| e.to_string())?;

    let relations = stmt
        .query_map([&user_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, f64>(2)?))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    for (source, target, weight) in relations {
        links.push(GraphLink {
            source,
            target,
            value: Some(weight),
        });
    }

    // Add book nodes and links to viewpoints
    let mut stmt = conn
        .prepare("SELECT id, title FROM books WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let books = stmt
        .query_map([&user_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    for (id, title) in books {
        nodes.push(GraphNode {
            id: id.clone(),
            label: title,
            group: Some("book".to_string()),
            val: Some(0.8),
        });
    }

    // Link books to viewpoints via related_book_ids
    let mut stmt = conn
        .prepare("SELECT id, related_book_ids FROM viewpoints WHERE user_id = ?1")
        .map_err(|e| e.to_string())?;

    let viewpoint_books = stmt
        .query_map([&user_id], |row| {
            let id: String = row.get(0)?;
            let books_str: String = row.get(1)?;
            Ok((id, books_str))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    for (viewpoint_id, books_str) in viewpoint_books {
        let book_ids: Vec<String> = serde_json::from_str(&books_str).unwrap_or_default();
        for book_id in book_ids {
            links.push(GraphLink {
                source: book_id,
                target: viewpoint_id.clone(),
                value: Some(0.5),
            });
        }
    }

    Ok(ApiResponse::ok(GraphData { nodes, links }))
}
