use tauri::{AppHandle, Manager};
use std::path::PathBuf;

/// Run a blocking task on a dedicated OS thread, independent of any async runtime.
/// Use this for CPU-intensive or file-I/O work inside `async` Tauri commands.
pub async fn run_blocking<F, R>(f: F) -> Result<R, String>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    let (tx, rx) = tokio::sync::oneshot::channel();
    std::thread::spawn(move || {
        let _ = tx.send(f());
    });
    rx.await.map_err(|e| e.to_string())
}

pub fn app_data_dir(_app: &AppHandle) -> PathBuf {
    dirs::home_dir()
        .expect("Failed to get home dir")
        .join(".lumina")
}

pub fn app_cache_dir(app: &AppHandle) -> PathBuf {
    app.path()
        .app_cache_dir()
        .expect("Failed to get app cache dir")
}

pub fn app_documents_dir(app: &AppHandle) -> PathBuf {
    app_data_dir(app)
}

pub fn now_iso() -> String {
    chrono::Utc::now().to_rfc3339()
}

pub fn generate_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
