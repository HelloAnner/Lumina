use rusqlite::{Connection, Result as SqliteResult};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    pub fn new(path: &str) -> SqliteResult<Self> {
        let conn = Connection::open(path)?;
        conn.execute("PRAGMA foreign_keys = ON;", [])?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.execute("PRAGMA synchronous = NORMAL;", [])?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    pub fn migrate(&self) -> SqliteResult<()> {
        let conn = self.conn.lock().unwrap();
        
        // Users
        conn.execute(
            "CREATE TABLE IF NOT EXISTS users (
                id TEXT PRIMARY KEY,
                email TEXT NOT NULL UNIQUE,
                password_hash TEXT NOT NULL,
                name TEXT NOT NULL,
                aggregate_schedule TEXT DEFAULT 'manual',
                aggregate_cron TEXT,
                archive_retention_days INTEGER DEFAULT 0,
                auto_archive_after_days INTEGER DEFAULT 0,
                share_host TEXT DEFAULT '127.0.0.1',
                share_port INTEGER DEFAULT 20261,
                deleted_at TEXT,
                created_at TEXT NOT NULL
            )",
            [],
        )?;

        // 迁移：添加分享端点配置字段
        let _ = conn.execute("ALTER TABLE users ADD COLUMN share_host TEXT DEFAULT '127.0.0.1'", []);
        let _ = conn.execute("ALTER TABLE users ADD COLUMN share_port INTEGER DEFAULT 20261", []);

        // Books (migrated from PostgreSQL)
        conn.execute(
            "CREATE TABLE IF NOT EXISTS books (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                title TEXT NOT NULL,
                author TEXT,
                format TEXT NOT NULL,
                file_path TEXT NOT NULL,
                cover_path TEXT,
                cover_variant INTEGER DEFAULT 0,
                total_pages INTEGER,
                read_progress REAL DEFAULT 0,
                last_read_at TEXT,
                tags TEXT DEFAULT '[]',
                status TEXT NOT NULL DEFAULT 'READY',
                synopsis TEXT,
                toc TEXT DEFAULT '[]',
                content TEXT DEFAULT '[]',
                object_bucket TEXT,
                object_key TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_books_user_id ON books(user_id)",
            [],
        )?;

        // Highlights
        conn.execute(
            "CREATE TABLE IF NOT EXISTS highlights (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                book_id TEXT,
                format TEXT,
                asset_type TEXT DEFAULT 'text',
                source_type TEXT DEFAULT 'book',
                article_id TEXT,
                source_title TEXT,
                source_section_title TEXT,
                content_mode TEXT DEFAULT 'original',
                target_language TEXT,
                counterpart_content TEXT,
                counterpart_para_offset_start INTEGER,
                counterpart_para_offset_end INTEGER,
                page_index INTEGER,
                pdf_rects TEXT,
                para_offset_start INTEGER,
                para_offset_end INTEGER,
                cfi_range TEXT,
                chapter_href TEXT,
                image_url TEXT,
                image_object_key TEXT,
                image_alt TEXT,
                content TEXT NOT NULL,
                note TEXT,
                color TEXT NOT NULL DEFAULT 'yellow',
                status TEXT NOT NULL DEFAULT 'PENDING',
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
                FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
            )",
            [],
        )?;
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_highlights_user_id ON highlights(user_id)",
            [],
        )?;
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_highlights_book_id ON highlights(book_id)",
            [],
        )?;

        // Viewpoints
        conn.execute(
            "CREATE TABLE IF NOT EXISTS viewpoints (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                title TEXT NOT NULL,
                parent_id TEXT,
                is_folder INTEGER NOT NULL DEFAULT 0,
                is_candidate INTEGER NOT NULL DEFAULT 0,
                sort_order INTEGER NOT NULL DEFAULT 0,
                highlight_count INTEGER NOT NULL DEFAULT 0,
                article_content TEXT DEFAULT '',
                related_book_ids TEXT DEFAULT '[]',
                last_synthesized_at TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_viewpoints_user_id ON viewpoints(user_id)",
            [],
        )?;

        // Viewpoint blocks (stored separately like the original)
        conn.execute(
            "CREATE TABLE IF NOT EXISTS viewpoint_blocks (
                user_id TEXT NOT NULL,
                viewpoint_id TEXT NOT NULL,
                blocks TEXT NOT NULL,
                PRIMARY KEY (user_id, viewpoint_id),
                FOREIGN KEY (viewpoint_id) REFERENCES viewpoints(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Highlight-Viewpoint links
        conn.execute(
            "CREATE TABLE IF NOT EXISTS highlight_viewpoints (
                highlight_id TEXT NOT NULL,
                viewpoint_id TEXT NOT NULL,
                similarity_score REAL NOT NULL DEFAULT 0,
                confirmed INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (highlight_id, viewpoint_id),
                FOREIGN KEY (highlight_id) REFERENCES highlights(id) ON DELETE CASCADE,
                FOREIGN KEY (viewpoint_id) REFERENCES viewpoints(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Viewpoint relations
        conn.execute(
            "CREATE TABLE IF NOT EXISTS viewpoint_relations (
                source_id TEXT NOT NULL,
                target_id TEXT NOT NULL,
                weight REAL NOT NULL DEFAULT 1.0,
                PRIMARY KEY (source_id, target_id)
            )",
            [],
        )?;

        // Scout channels
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scout_channels (
                id TEXT PRIMARY KEY,
                user_id TEXT,
                name TEXT NOT NULL,
                description TEXT NOT NULL,
                icon TEXT NOT NULL,
                protocol TEXT NOT NULL,
                origin TEXT NOT NULL DEFAULT 'user',
                tags TEXT DEFAULT '[]',
                endpoint_template TEXT NOT NULL,
                params TEXT DEFAULT '[]',
                default_fetch_cron TEXT,
                requires_credential INTEGER NOT NULL DEFAULT 0,
                credential_type TEXT,
                created_at TEXT NOT NULL
            )",
            [],
        )?;

        // Scout credentials
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scout_credentials (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                type TEXT NOT NULL,
                name TEXT NOT NULL,
                credentials TEXT NOT NULL DEFAULT '{}',
                verified INTEGER NOT NULL DEFAULT 0,
                last_verified_at TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Scout sources
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scout_sources (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                name TEXT NOT NULL,
                channel_id TEXT NOT NULL,
                protocol TEXT NOT NULL,
                endpoint TEXT NOT NULL,
                param_values TEXT DEFAULT '{}',
                status TEXT NOT NULL DEFAULT 'active',
                include_keywords TEXT DEFAULT '[]',
                exclude_keywords TEXT DEFAULT '[]',
                language TEXT,
                last_fetched_at TEXT,
                last_error TEXT,
                total_fetched INTEGER DEFAULT 0,
                total_patches INTEGER DEFAULT 0,
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Scout tasks
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scout_tasks (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                name TEXT NOT NULL,
                description TEXT,
                status TEXT NOT NULL DEFAULT 'active',
                source_ids TEXT DEFAULT '[]',
                schedule_cron TEXT,
                scope_viewpoint_ids TEXT DEFAULT '[]',
                relevance_threshold REAL DEFAULT 0.5,
                max_patches_per_run INTEGER DEFAULT 10,
                last_run_at TEXT,
                next_run_at TEXT,
                total_runs INTEGER DEFAULT 0,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Scout entries
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scout_entries (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                source_id TEXT NOT NULL,
                task_id TEXT NOT NULL,
                source_url TEXT NOT NULL,
                normalized_url TEXT NOT NULL,
                content_hash TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'raw',
                title TEXT,
                content TEXT NOT NULL,
                summary TEXT,
                author TEXT,
                published_at TEXT,
                extracted_tags TEXT DEFAULT '[]',
                matched_viewpoints TEXT DEFAULT '[]',
                article_id TEXT,
                fetched_at TEXT NOT NULL,
                analyzed_at TEXT,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Scout patches
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scout_patches (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                entry_id TEXT NOT NULL,
                source_id TEXT NOT NULL,
                task_id TEXT NOT NULL,
                target_viewpoint_id TEXT NOT NULL,
                target_viewpoint_title TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending',
                relevance_score REAL DEFAULT 0,
                title TEXT NOT NULL,
                rationale TEXT NOT NULL,
                suggested_blocks TEXT NOT NULL,
                insert_after_block_id TEXT,
                source_snapshot TEXT NOT NULL,
                thread TEXT DEFAULT '[]',
                review_note TEXT,
                merged_at TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Scout articles
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scout_articles (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                entry_id TEXT,
                source_id TEXT NOT NULL,
                title TEXT NOT NULL,
                author TEXT,
                source_url TEXT NOT NULL,
                channel_name TEXT NOT NULL,
                channel_icon TEXT,
                published_at TEXT,
                topics TEXT DEFAULT '[]',
                summary TEXT,
                content TEXT DEFAULT '[]',
                read_progress REAL DEFAULT 0,
                last_read_position TEXT,
                last_read_at TEXT,
                highlight_count INTEGER DEFAULT 0,
                language TEXT,
                site_name TEXT,
                cover_image TEXT,
                reading INTEGER DEFAULT 0,
                favorite INTEGER DEFAULT 0,
                favorited_at TEXT,
                archived INTEGER DEFAULT 0,
                archived_at TEXT,
                translation_view TEXT DEFAULT 'original',
                translated_title TEXT,
                status TEXT NOT NULL DEFAULT 'ready',
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Article topics
        conn.execute(
            "CREATE TABLE IF NOT EXISTS article_topics (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                name TEXT NOT NULL,
                description TEXT,
                article_count INTEGER DEFAULT 0,
                sort_order INTEGER DEFAULT 0,
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Scout configs
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scout_configs (
                user_id TEXT PRIMARY KEY,
                enabled INTEGER NOT NULL DEFAULT 1,
                sync_interval_minutes INTEGER DEFAULT 60,
                default_relevance_threshold REAL DEFAULT 0.5,
                daily_patch_limit INTEGER DEFAULT 20,
                entry_retention_days INTEGER DEFAULT 30,
                rsshub_base_url TEXT,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Scout jobs
        conn.execute(
            "CREATE TABLE IF NOT EXISTS scout_jobs (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                task_id TEXT NOT NULL,
                source_ids TEXT DEFAULT '[]',
                triggered_by TEXT NOT NULL,
                status TEXT NOT NULL,
                stages TEXT NOT NULL,
                error_message TEXT,
                started_at TEXT NOT NULL,
                completed_at TEXT,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Model configs
        conn.execute(
            "CREATE TABLE IF NOT EXISTS model_configs (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                category TEXT NOT NULL,
                name TEXT NOT NULL,
                base_url TEXT NOT NULL,
                api_key TEXT NOT NULL,
                model_name TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Model bindings
        conn.execute(
            "CREATE TABLE IF NOT EXISTS model_bindings (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                feature TEXT NOT NULL,
                model_id TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
                FOREIGN KEY (model_id) REFERENCES model_configs(id) ON DELETE CASCADE,
                UNIQUE(user_id, feature)
            )",
            [],
        )?;

        // Book translations
        conn.execute(
            "CREATE TABLE IF NOT EXISTS translations (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                book_id TEXT NOT NULL,
                section_id TEXT NOT NULL,
                section_index INTEGER NOT NULL,
                page_index INTEGER NOT NULL,
                chapter_href TEXT,
                source_hash TEXT NOT NULL,
                target_language TEXT NOT NULL,
                content TEXT NOT NULL,
                blocks TEXT,
                model_id TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
                FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // TOC translations
        conn.execute(
            "CREATE TABLE IF NOT EXISTS toc_translations (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                book_id TEXT NOT NULL,
                source_hash TEXT NOT NULL,
                target_language TEXT NOT NULL,
                items TEXT NOT NULL,
                model_id TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
                FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Article translations
        conn.execute(
            "CREATE TABLE IF NOT EXISTS article_translations (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                article_id TEXT NOT NULL,
                source_hash TEXT NOT NULL,
                target_language TEXT NOT NULL,
                content TEXT NOT NULL,
                model_id TEXT,
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Publish targets
        conn.execute(
            "CREATE TABLE IF NOT EXISTS publish_targets (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                name TEXT NOT NULL,
                type TEXT NOT NULL,
                endpoint_url TEXT NOT NULL,
                auth_header TEXT,
                extra_config TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Publish tasks
        conn.execute(
            "CREATE TABLE IF NOT EXISTS publish_tasks (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                name TEXT NOT NULL,
                viewpoint_ids TEXT DEFAULT '[]',
                target_id TEXT NOT NULL,
                format TEXT NOT NULL,
                trigger_type TEXT NOT NULL,
                cron_expr TEXT,
                on_change_delay INTEGER,
                enabled INTEGER NOT NULL DEFAULT 1,
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
                FOREIGN KEY (target_id) REFERENCES publish_targets(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Publish records
        conn.execute(
            "CREATE TABLE IF NOT EXISTS publish_records (
                id TEXT PRIMARY KEY,
                task_id TEXT NOT NULL,
                triggered_by TEXT NOT NULL,
                status TEXT NOT NULL,
                error_msg TEXT,
                article_version TEXT,
                executed_at TEXT NOT NULL,
                FOREIGN KEY (task_id) REFERENCES publish_tasks(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Aggregate jobs
        conn.execute(
            "CREATE TABLE IF NOT EXISTS aggregate_jobs (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'IDLE',
                stage TEXT NOT NULL DEFAULT '',
                processed INTEGER DEFAULT 0,
                total INTEGER DEFAULT 0,
                updated_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Annotations
        conn.execute(
            "CREATE TABLE IF NOT EXISTS annotations (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                viewpoint_id TEXT NOT NULL,
                mode TEXT NOT NULL,
                target_block_id TEXT,
                target_text TEXT,
                comment TEXT NOT NULL,
                status TEXT NOT NULL DEFAULT 'pending',
                error_message TEXT,
                created_at TEXT NOT NULL,
                processed_at TEXT,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Annotation configs
        conn.execute(
            "CREATE TABLE IF NOT EXISTS annotation_configs (
                user_id TEXT PRIMARY KEY,
                system_prompt TEXT NOT NULL,
                auto_process INTEGER NOT NULL DEFAULT 0,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Reader settings
        conn.execute(
            "CREATE TABLE IF NOT EXISTS reader_settings (
                user_id TEXT PRIMARY KEY,
                font_size INTEGER DEFAULT 16,
                line_height REAL DEFAULT 1.6,
                font_family TEXT DEFAULT 'system',
                theme TEXT DEFAULT 'day',
                navigation_mode TEXT DEFAULT 'horizontal',
                translation_view TEXT DEFAULT 'original',
                highlight_shortcuts TEXT,
                keyboard_shortcuts TEXT,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // UI preferences
        conn.execute(
            "CREATE TABLE IF NOT EXISTS ui_preferences (
                user_id TEXT PRIMARY KEY,
                sidebar_collapsed INTEGER DEFAULT 0,
                reader_layout TEXT,
                last_opened_book_id TEXT,
                last_opened_article_id TEXT,
                custom TEXT,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Share links
        conn.execute(
            "CREATE TABLE IF NOT EXISTS share_links (
                id TEXT PRIMARY KEY,
                token TEXT NOT NULL UNIQUE,
                owner_user_id TEXT NOT NULL,
                resource_type TEXT NOT NULL,
                resource_id TEXT NOT NULL,
                expires_at TEXT,
                created_at TEXT NOT NULL,
                last_accessed_at TEXT,
                revoked_at TEXT,
                FOREIGN KEY (owner_user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Import sources
        conn.execute(
            "CREATE TABLE IF NOT EXISTS import_sources (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                type TEXT NOT NULL,
                name TEXT NOT NULL,
                path TEXT NOT NULL,
                exclude_patterns TEXT DEFAULT '[]',
                last_sync_at TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Import jobs
        conn.execute(
            "CREATE TABLE IF NOT EXISTS import_jobs (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                source_id TEXT NOT NULL,
                status TEXT NOT NULL,
                stage TEXT NOT NULL,
                progress_total_files INTEGER DEFAULT 0,
                progress_total_images INTEGER DEFAULT 0,
                progress_processed INTEGER DEFAULT 0,
                progress_total INTEGER DEFAULT 0,
                progress_current_file TEXT,
                result_imported_notes INTEGER,
                result_imported_images INTEGER,
                result_new_viewpoints INTEGER,
                result_linked_viewpoints INTEGER,
                error_message TEXT,
                started_at TEXT NOT NULL,
                finished_at TEXT,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Imported notes
        conn.execute(
            "CREATE TABLE IF NOT EXISTS imported_notes (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                source_id TEXT NOT NULL,
                relative_path TEXT NOT NULL,
                title TEXT NOT NULL,
                frontmatter TEXT DEFAULT '{}',
                blocks TEXT DEFAULT '[]',
                raw_markdown TEXT,
                content_hash TEXT,
                tags TEXT DEFAULT '[]',
                wikilinks TEXT DEFAULT '[]',
                image_keys TEXT DEFAULT '[]',
                imported_at TEXT NOT NULL,
                last_sync_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // Note-viewpoint links
        conn.execute(
            "CREATE TABLE IF NOT EXISTS note_viewpoint_links (
                note_id TEXT NOT NULL,
                viewpoint_id TEXT NOT NULL,
                relevance_score REAL DEFAULT 0,
                related_block_ids TEXT DEFAULT '[]',
                reason TEXT,
                confirmed INTEGER DEFAULT 0,
                created_at TEXT NOT NULL,
                PRIMARY KEY (note_id, viewpoint_id)
            )",
            [],
        )?;

        // Note chat history (not persisted in original, but useful)
        conn.execute(
            "CREATE TABLE IF NOT EXISTS note_chat_history (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                viewpoint_id TEXT NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                action TEXT,
                created_at TEXT NOT NULL,
                FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            [],
        )?;

        // File storage metadata (replaces MinIO)
        conn.execute(
            "CREATE TABLE IF NOT EXISTS file_objects (
                id TEXT PRIMARY KEY,
                user_id TEXT NOT NULL,
                object_type TEXT NOT NULL,
                object_key TEXT NOT NULL,
                file_path TEXT NOT NULL,
                content_type TEXT,
                size INTEGER,
                created_at TEXT NOT NULL,
                UNIQUE(user_id, object_key)
            )",
            [],
        )?;

        // Migrations version tracking
        conn.execute(
            "CREATE TABLE IF NOT EXISTS _migrations (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL
            )",
            [],
        )?;

        // Insert default channels
        Self::seed_default_channels(&conn)?;

        Ok(())
    }

    fn seed_default_channels(conn: &Connection) -> SqliteResult<()> {
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM scout_channels WHERE origin = 'builtin'",
            [],
            |row| row.get(0),
        )?;

        if count > 0 {
            return Ok(());
        }

        let now = chrono::Utc::now().to_rfc3339();
        let channels = vec![
            (
                "builtin-rss",
                "RSS Feed",
                "Subscribe to any RSS feed",
                "rss",
                "rss",
                "{endpoint}",
                "[]",
                "0 */6 * * *",
                1,
                "api_key",
            ),
            (
                "builtin-webpage",
                "Web Page",
                "Monitor web pages for changes",
                "webpage",
                "webpage",
                "{endpoint}",
                "[]",
                "0 0 * * *",
                0,
                "",
            ),
        ];

        for (id, name, desc, icon, protocol, template, params, cron, requires_cred, cred_type) in channels {
            conn.execute(
                "INSERT INTO scout_channels (id, name, description, icon, protocol, origin, endpoint_template, params, default_fetch_cron, requires_credential, credential_type, created_at)
                VALUES (?1, ?2, ?3, ?4, ?5, 'builtin', ?6, ?7, ?8, ?9, ?10, ?11)
                ON CONFLICT(id) DO NOTHING",
                rusqlite::params![id, name, desc, icon, protocol, template, params, cron, requires_cred, cred_type, &now],
            )?;
        }

        Ok(())
    }

    pub fn conn(&self) -> std::sync::MutexGuard<Connection> {
        self.conn.lock().unwrap()
    }

    pub fn transaction<F, R>(&self, f: F) -> Result<R, Box<dyn std::error::Error>>
    where
        F: FnOnce(&Connection) -> Result<R, Box<dyn std::error::Error>>,
    {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        let result = f(&tx)?;
        tx.commit()?;
        Ok(result)
    }
}
