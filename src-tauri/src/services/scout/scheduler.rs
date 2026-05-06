use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::runtime::Runtime;
use tokio::time::interval;
use tracing::{info, warn};

use crate::db::Database;
use crate::models::{ScoutJobStages, ScoutTask};
use crate::services::scout::pipeline::run_pipeline;
use crate::utils::{generate_id, now_iso};

const TICK_SECS: u64 = 60;

pub struct ScoutScheduler {
    db: Arc<Database>,
    running: Arc<Mutex<HashSet<String>>>,
    runtime: Arc<Runtime>,
}

impl ScoutScheduler {
    pub fn new(db: Arc<Database>) -> Self {
        let runtime = Arc::new(
            Runtime::new().expect("Failed to create tokio runtime for ScoutScheduler")
        );
        Self {
            db,
            running: Arc::new(Mutex::new(HashSet::new())),
            runtime,
        }
    }

    pub fn start(self: Arc<Self>) {
        let this = self.clone();
        self.runtime.spawn(async move {
            let mut ticker = interval(Duration::from_secs(TICK_SECS));
            // Wait a bit before first tick
            tokio::time::sleep(Duration::from_secs(10)).await;
            loop {
                ticker.tick().await;
                this.tick().await;
            }
        });
    }

    async fn tick(&self) {
        let tasks = {
            let conn = self.db.conn();
            let mut stmt = match conn.prepare(
                "SELECT id, user_id, name, description, status, source_ids, schedule_cron, scope_viewpoint_ids, relevance_threshold, max_patches_per_run, last_run_at, next_run_at, total_runs, created_at, updated_at FROM scout_tasks WHERE status = 'active'"
            ) {
                Ok(s) => s,
                Err(e) => {
                    warn!("Failed to query active tasks: {}", e);
                    return;
                }
            };
            let task_rows = stmt.query_map([], |row| {
                let source_ids_str: String = row.get(5)?;
                let scope_ids_str: String = row.get(7)?;
                Ok(ScoutTask {
                    id: row.get(0)?,
                    user_id: row.get(1)?,
                    name: row.get(2)?,
                    description: row.get(3).ok(),
                    status: row.get(4)?,
                    source_ids: serde_json::from_str(&source_ids_str).unwrap_or_default(),
                    schedule_cron: row.get(6).ok(),
                    scope_viewpoint_ids: serde_json::from_str(&scope_ids_str).unwrap_or_default(),
                    relevance_threshold: row.get(8)?,
                    max_patches_per_run: row.get(9)?,
                    last_run_at: row.get(10).ok(),
                    next_run_at: row.get(11).ok(),
                    total_runs: row.get(12)?,
                    created_at: row.get(13)?,
                    updated_at: row.get(14)?,
                })
            });
            match task_rows {
                Ok(rows) => rows.collect::<Result<Vec<_>, _>>().unwrap_or_default(),
                Err(e) => {
                    warn!("Failed to map tasks: {}", e);
                    return;
                }
            }
        };

        let now = chrono::Utc::now().timestamp_millis();
        for task in tasks {
            if self.is_running(&task.id) {
                continue;
            }
            let interval_ms = task.schedule_cron.as_ref()
                .and_then(|cron| parse_interval_ms(cron))
                .unwrap_or(3600_000);
            if !is_due(&task, now, interval_ms) {
                continue;
            }
            let job_id = generate_id();
            let _ = self.create_job(&task, &job_id);
            let _ = self.update_task_next_run(&task.id, now + interval_ms);
            self.spawn_task(task, job_id);
        }
    }

    pub fn run_task_now(&self, task: ScoutTask) -> String {
        let job_id = generate_id();
        let _ = self.create_job(&task, &job_id);
        self.spawn_task(task, job_id.clone());
        job_id
    }

    fn spawn_task(&self, task: ScoutTask, job_id: String) {
        let db = self.db.clone();
        let running = self.running.clone();
        {
            let mut r = running.lock().unwrap();
            r.insert(task.id.clone());
        }
        self.runtime.spawn(async move {
            info!("Starting scout pipeline for task {} job {}", task.id, job_id);
            run_pipeline(db.clone(), &task, &job_id).await;
            info!("Scout pipeline completed for task {} job {}", task.id, job_id);
            let mut r = running.lock().unwrap();
            r.remove(&task.id);
        });
    }

    fn is_running(&self, task_id: &str) -> bool {
        let r = self.running.lock().unwrap();
        r.contains(task_id)
    }

    fn create_job(&self, task: &ScoutTask, job_id: &str) -> Result<(), String> {
        let conn = self.db.conn();
        let stages = ScoutJobStages {
            fetch: crate::models::StageStats { total: 0, completed: 0, errors: 0 },
            analyze: crate::models::StageStats { total: 0, completed: 0, errors: 0 },
            patch: crate::models::PatchStats { total: 0, generated: 0 },
        };
        conn.execute(
            "INSERT INTO scout_jobs (id, user_id, task_id, source_ids, triggered_by, status, stages, error_message, started_at, completed_at) VALUES (?1, ?2, ?3, ?4, 'cron', 'running', ?5, NULL, ?6, NULL)",
            [
                job_id,
                &task.user_id,
                &task.id,
                &serde_json::to_string(&task.source_ids).unwrap_or_default(),
                &serde_json::to_string(&stages).unwrap_or_default(),
                &now_iso(),
            ],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }

    fn update_task_next_run(&self, task_id: &str, next_run_ms: i64) -> Result<(), String> {
        let conn = self.db.conn();
        let next_run = chrono::DateTime::from_timestamp_millis(next_run_ms)
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| now_iso());
        conn.execute(
            "UPDATE scout_tasks SET next_run_at = ?1 WHERE id = ?2",
            [&next_run, task_id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    }
}

fn is_due(task: &ScoutTask, now: i64, interval_ms: i64) -> bool {
    if task.last_run_at.is_none() {
        return true;
    }
    let last_run = task.last_run_at.as_ref()
        .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.timestamp_millis())
        .unwrap_or(0);
    now - last_run >= interval_ms
}

fn parse_interval_ms(cron: &str) -> Option<i64> {
    // Simple parsing: if cron looks like a number, treat as minutes
    cron.parse::<i64>().ok().map(|m| m * 60_000)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::utils::now_iso;
    use std::sync::mpsc;

    #[test]
    fn tick_does_not_hold_the_database_lock_while_creating_due_jobs() {
        let db = Arc::new(Database::new(":memory:").expect("in-memory database"));
        db.migrate().expect("schema migration");

        {
            let conn = db.conn();
            conn.execute(
                "INSERT INTO users (id, email, password_hash, name, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                ["user-1", "scheduler@test.local", "hash", "Scheduler Test", &now_iso()],
            )
            .expect("insert user");
            conn.execute(
                "INSERT INTO scout_tasks (id, user_id, name, status, source_ids, scope_viewpoint_ids, schedule_cron, total_runs, created_at, updated_at)
                 VALUES (?1, ?2, ?3, 'active', '[]', '[]', '60', 0, ?4, ?5)",
                ["task-1", "user-1", "Due Task", &now_iso(), &now_iso()],
            )
            .expect("insert task");
        }

        let scheduler = ScoutScheduler::new(db);
        let (tx, rx) = mpsc::channel();

        std::thread::spawn(move || {
            let runtime = tokio::runtime::Runtime::new().expect("test runtime");
            runtime.block_on(async {
                scheduler.tick().await;
            });
            let _ = tx.send(());
        });

        assert!(
            rx.recv_timeout(Duration::from_millis(500)).is_ok(),
            "scheduler tick timed out, likely waiting on a database lock it already holds"
        );
    }
}
