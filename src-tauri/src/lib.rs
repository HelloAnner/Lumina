use tauri::Manager;
use std::sync::Arc;

pub mod commands;
pub mod db;
pub mod models;
pub mod services;
pub mod utils;

use db::Database;
use utils::app_data_dir;
use services::scout::scheduler::ScoutScheduler;

pub struct AppState {
    pub db: Arc<Database>,
    pub scout_scheduler: Arc<ScoutScheduler>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let app_dir = app_data_dir(app.app_handle());
            std::fs::create_dir_all(&app_dir)?;
            
            let db_path = app_dir.join("lumina.db");
            let db = Database::new(db_path.to_str().unwrap())
                .expect("Failed to initialize database");
            db.migrate().expect("Failed to run migrations");
            commands::auth::ensure_local_user(&db).expect("Failed to initialize local user");
            
            let db_arc = Arc::new(db);
            let scheduler = Arc::new(ScoutScheduler::new(db_arc.clone()));
            scheduler.clone().start();

            app.manage(AppState {
                db: db_arc,
                scout_scheduler: scheduler,
            });
            
            // Show window after setup
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Auth
            commands::auth::login,
            commands::auth::register,
            commands::auth::get_current_user,
            commands::auth::logout,
            // Account
            commands::account::get_account,
            commands::account::update_account,
            commands::account::delete_account,
            // Books
            commands::books::list_books,
            commands::books::get_book,
            commands::books::create_book,
            commands::books::update_book,
            commands::books::delete_book,
            commands::books::get_book_file,
            commands::books::upload_book_file,
            commands::books::get_book_cover,
            commands::books::upload_book_cover,
            commands::books::update_book_progress,
            commands::books::get_book_progress,
            commands::books::get_pdf_page_images,
            commands::books::rebuild_pdf_page_images,
            // Highlights
            commands::highlights::list_highlights,
            commands::highlights::create_highlight,
            commands::highlights::update_highlight,
            commands::highlights::delete_highlight,
            commands::highlights::get_highlight_references,
            // Viewpoints
            commands::viewpoints::list_viewpoints,
            commands::viewpoints::get_viewpoint,
            commands::viewpoints::create_viewpoint,
            commands::viewpoints::update_viewpoint,
            commands::viewpoints::delete_viewpoint,
            commands::viewpoints::get_viewpoint_blocks,
            commands::viewpoints::update_viewpoint_blocks,
            // Articles
            commands::articles::list_articles,
            commands::articles::get_article,
            commands::articles::create_article,
            commands::articles::import_article_from_url,
            commands::articles::update_article,
            commands::articles::delete_article,
            commands::articles::update_article_progress,
            // Scout
            commands::scout::list_channels,
            commands::scout::list_sources,
            commands::scout::list_tasks,
            commands::scout::list_entries,
            commands::scout::list_patches,
            commands::scout::list_scout_articles,
            commands::scout::create_source,
            commands::scout::update_source,
            commands::scout::delete_source,
            commands::scout::create_task,
            commands::scout::update_task,
            commands::scout::delete_task,
            commands::scout::run_task,
            commands::scout::get_scout_job_status,
            commands::scout::approve_patch,
            commands::scout::reject_patch,
            commands::scout::expand_patch,
            commands::scout::get_config,
            commands::scout::update_config,
            commands::scout::get_credentials,
            commands::scout::create_credential,
            commands::scout::delete_credential,
            // Import
            commands::import::list_import_sources,
            commands::import::create_import_source,
            commands::import::delete_import_source,
            commands::import::start_import,
            commands::import::get_job_status,
            // Settings
            commands::settings::list_models,
            commands::settings::create_model,
            commands::settings::update_model,
            commands::settings::delete_model,
            commands::settings::test_model,
            commands::settings::test_model_config,
            commands::settings::get_model_bindings,
            commands::settings::set_model_binding,
            commands::settings::get_schedule,
            commands::settings::set_schedule,
            commands::settings::get_archive_settings,
            commands::settings::set_archive_settings,
            // AI
            commands::ai::explain,
            commands::ai::chat,
            commands::ai::generate_article,
            // Publish
            commands::publish::list_targets,
            commands::publish::create_target,
            commands::publish::update_target,
            commands::publish::delete_target,
            commands::publish::list_publish_tasks,
            commands::publish::create_publish_task,
            commands::publish::update_publish_task,
            commands::publish::delete_publish_task,
            commands::publish::publish_now,
            commands::publish::list_records,
            // Translation
            commands::translations::translate_book_section,
            commands::translations::get_translation,
            commands::translations::translate_article,
            // Graph
            commands::graph::get_graph_data,
            // Aggregate
            commands::aggregate::get_aggregate_status,
            commands::aggregate::run_aggregate,
            // Annotations
            commands::annotations::list_annotations,
            commands::annotations::create_annotation,
            commands::annotations::delete_annotation,
            // Preferences
            commands::preferences::get_reader_settings,
            commands::preferences::set_reader_settings,
            commands::preferences::get_ui_preferences,
            commands::preferences::set_ui_preferences,
            // Shares
            commands::shares::create_share_link,
            commands::shares::get_share_link,
            commands::shares::list_share_links,
            commands::shares::revoke_share_link,
            // System
            commands::system::get_system_info,
            commands::system::export_data,
            commands::system::import_data,
            // Note Chat
            commands::note_chat::note_chat,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
