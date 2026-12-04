//! Session-local, bounded task storage. One SDK manager per task permits eviction.
use rmcp::{
    ErrorData,
    model::{DetailedTask, Task},
    task_manager::{TaskContext, TaskFuture, TaskManager, TaskOptions},
};
use std::{
    collections::{HashMap, HashSet},
    sync::Mutex,
    time::Duration,
};

fn rejection(message: &'static str, fix: &'static str) -> ErrorData {
    ErrorData::invalid_params(
        message,
        Some(serde_json::json!({
            "fix": fix,
            "options": [
                {"key":"1", "selected":true, "action":"edit", "label":"Correct the request using the repair, then retry"},
                {"key":"Esc", "selected":false, "action":"cancel", "label":"Leave this request; keep existing work"}
            ]
        })),
    )
}

const MAX_TASKS: usize = 64;
const MAX_RUNNING: usize = 16;
const RETENTION: Duration = Duration::from_secs(300);

pub(super) struct Tasks {
    entries: Mutex<HashMap<String, TaskManager>>,
    finished: Mutex<HashMap<String, std::time::Instant>>,
    expired: Mutex<HashSet<String>>,
    limit: usize,
    retention: Duration,
    runtime: Duration,
}
impl Default for Tasks {
    fn default() -> Self {
        Self {
            entries: Mutex::default(),
            finished: Mutex::default(),
            expired: Mutex::default(),
            limit: MAX_TASKS,
            retention: RETENTION,
            runtime: Duration::from_secs(1800),
        }
    }
}
impl Tasks {
    fn sweep(&self, entries: &mut HashMap<String, TaskManager>) {
        entries.retain(|id, manager| {
            let keep = manager.get_task(id).is_ok_and(|task| {
                if !task.status().is_terminal() {
                    return true;
                }
                let mut finished = self
                    .finished
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                // First observed completion is no earlier than completion. Use
                // monotonic time, never a mutable wall-clock timestamp.
                finished
                    .entry(id.clone())
                    .or_insert_with(std::time::Instant::now)
                    .elapsed()
                    < self.retention
            });
            if !keep {
                manager.shutdown();
                self.finished
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .remove(id);
                self.expired
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .insert(id.clone());
            }
            keep
        });
    }
    pub fn spawn(
        &self,
        make_future: impl FnOnce(TaskContext) -> TaskFuture,
    ) -> Result<Task, ErrorData> {
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.sweep(&mut entries);
        if entries.len()
            + self
                .expired
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .len()
            >= 4096
        {
            return Err(rejection(
                "Session task history limit reached",
                "Save retained answers. Start a new legacy protocol session, or ask the operator to restart after active work finishes.",
            ));
        }
        if entries
            .values()
            .map(TaskManager::running_task_count)
            .sum::<usize>()
            >= MAX_RUNNING
        {
            return Err(rejection(
                "Session already has 16 running tasks",
                "Wait for an active task to finish, or cancel one using its returned task identifier through tasks/cancel. Then submit the new request.",
            ));
        }
        if entries.len() >= self.limit {
            return Err(rejection(
                "Session task limit reached",
                "Save retained results and wait for their retention period to expire. Completed results are never evicted early to admit new work.",
            ));
        }
        let manager = TaskManager::new();
        let deadline = tokio::time::Instant::now() + self.runtime;
        let task = manager.spawn(
            TaskOptions::new()
                .with_ttl_ms(self.runtime.as_millis() as u64)
                .with_poll_interval_ms(250),
            |context| {
                let future: TaskFuture = {
                    #[cfg(feature = "e2e-hooks")]
                    if std::env::var_os("SQUAD_E2E_TASK_PENDING").is_some() {
                        Box::pin(std::future::pending())
                    } else {
                        make_future(context)
                    }
                    #[cfg(not(feature = "e2e-hooks"))]
                    make_future(context)
                };
                Box::pin(async move {
                    let expired = || {
                        rmcp::task_manager::TaskExit::Error(ErrorData::internal_error(
                            "Task runtime limit reached; review cancelled",
                            None,
                        ))
                    };
                    // Admission starts the clock, including time queued on the
                    // executor. Never poll work whose deadline already passed.
                    if tokio::time::Instant::now() >= deadline {
                        return Err(expired());
                    }
                    tokio::select! {
                        biased;
                        () = tokio::time::sleep_until(deadline) => Err(expired()),
                        result = future => result,
                    }
                })
            },
        );
        entries.insert(task.task_id.clone(), manager);
        Ok(task)
    }
    fn manager(&self, id: &str) -> Result<TaskManager, ErrorData> {
        let mut entries = self
            .entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        self.sweep(&mut entries);
        entries.get(id).cloned().ok_or_else(|| {
            let expired=self.expired.lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(id);
            let mut error=rejection(if expired {"Task result expired"} else {"Unknown task"},
                "Use an identifier returned in this session. For expired results, use your saved answer or operator report; repeating a review starts new potentially paid work and requires fresh authorization.");
            if let Some(data)=error.data.as_mut() {data["code"]=serde_json::json!(if expired {"TASK_EXPIRED"} else {"TASK_NOT_FOUND"});}
            error
        })
    }
    pub fn get_task(&self, id: &str) -> Result<DetailedTask, ErrorData> {
        self.manager(id)?.get_task(id)
    }
    pub fn cancel_task(&self, id: &str) -> Result<(), ErrorData> {
        let manager = self.manager(id)?;
        if manager.get_task(id)?.status().is_terminal() {
            return Ok(());
        }
        manager.cancel_task(id)
    }
    pub fn update_task(
        &self,
        id: &str,
        responses: impl IntoIterator<Item = (String, serde_json::Value)>,
    ) -> Result<(), ErrorData> {
        let manager = self.manager(id)?;
        if manager.get_task(id)?.status().is_terminal() {
            return Ok(());
        }
        manager.update_task(id, responses)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn help_task_limit_tracks_the_admission_limit() {
        let cause = format!("Session already has {MAX_RUNNING} running tasks");
        assert!(
            squad_tui::help::mcp::REPAIRS
                .iter()
                .any(|(message, _)| *message == cause)
        );
    }
    use super::*;
    async fn completed(tasks: &Tasks) -> String {
        let task = tasks
            .spawn(|_| {
                Box::pin(async {
                    Ok(rmcp::model::CallToolResult::structured(
                        serde_json::json!({"secret":"owner result"}),
                    ))
                })
            })
            .unwrap();
        for _ in 0..100 {
            if tasks
                .get_task(&task.task_id)
                .unwrap()
                .status()
                .is_terminal()
            {
                return task.task_id;
            }
            tokio::task::yield_now().await;
        }
        panic!("task did not complete")
    }
    #[tokio::test]
    async fn tasks_are_private_and_finished_retention_is_bounded_by_count_and_age() {
        let a = Tasks {
            limit: 2,
            ..Tasks::default()
        };
        let b = Tasks::default();
        let first = completed(&a).await;
        let finished_at = a.get_task(&first).unwrap().task.last_updated_at;
        a.update_task(&first, []).unwrap();
        a.cancel_task(&first).unwrap();
        assert_eq!(
            a.get_task(&first).unwrap().task.last_updated_at,
            finished_at,
            "terminal requests must not extend result retention"
        );
        assert!(b.get_task(&first).is_err());
        assert!(b.cancel_task(&first).is_err());
        assert!(b.update_task(&first, []).is_err());
        let second = completed(&a).await;
        assert!(
            a.spawn(|_| panic!("must preserve completed results"))
                .is_err()
        );
        assert!(a.get_task(&first).is_ok());
        assert!(a.get_task(&second).is_ok());
        assert_eq!(a.entries.lock().unwrap().len(), 2);
        let expired = Tasks {
            retention: Duration::ZERO,
            ..Tasks::default()
        };
        let task = expired
            .spawn(|_| Box::pin(async { Ok(rmcp::model::CallToolResult::default()) }))
            .unwrap();
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert!(expired.get_task(&task.task_id).is_err());
        assert!(expired.entries.lock().unwrap().is_empty());
    }
    #[tokio::test]
    async fn expiry_cancels_worker_without_polling_task() {
        let tasks = Tasks {
            runtime: Duration::from_millis(40),
            ..Tasks::default()
        };
        let cancelled = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = cancelled.clone();
        tasks
            .spawn(move |_context| {
                Box::pin(async move {
                    let cancellation = tokio_util::sync::CancellationToken::new();
                    let worker_token = cancellation.clone();
                    let worker = tokio::spawn(async move {
                        worker_token.cancelled().await;
                        observed.store(true, std::sync::atomic::Ordering::SeqCst);
                        Ok(rmcp::model::CallToolResult::default())
                    });
                    super::super::await_worker(cancellation, worker)
                        .await
                        .unwrap()
                })
            })
            .unwrap();
        tokio::time::sleep(Duration::from_millis(150)).await;
        assert!(
            cancelled.load(std::sync::atomic::Ordering::SeqCst),
            "expiry must cancel work without any tasks/get request"
        );
    }
    #[tokio::test]
    async fn expired_queued_task_never_starts_its_worker() {
        let tasks = Tasks {
            runtime: Duration::from_millis(1),
            ..Tasks::default()
        };
        let started = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let observed = started.clone();
        tasks
            .spawn(move |_| {
                Box::pin(async move {
                    observed.store(true, std::sync::atomic::Ordering::SeqCst);
                    Ok(rmcp::model::CallToolResult::default())
                })
            })
            .unwrap();
        // Deliberately keep the current-thread executor from polling the task
        // until its admission-time deadline has passed.
        std::thread::sleep(Duration::from_millis(20));
        tokio::time::sleep(Duration::from_millis(20)).await;
        assert!(!started.load(std::sync::atomic::Ordering::SeqCst));
    }
    #[tokio::test]
    async fn finished_results_are_not_evicted_and_expiry_is_distinct() {
        let tasks = Tasks::default();
        let first = completed(&tasks).await;
        for _ in 1..MAX_TASKS {
            completed(&tasks).await;
        }
        assert!(
            tasks
                .spawn(|_| panic!("capacity must refuse before work"))
                .is_err()
        );
        assert!(tasks.get_task(&first).is_ok());
        let mut expired = Tasks::default();
        let id = completed(&expired).await;
        expired.retention = Duration::ZERO;
        let old = expired.get_task(&id).unwrap_err();
        let unknown = expired.get_task("invented").unwrap_err();
        assert_eq!(old.data.as_ref().unwrap()["code"], "TASK_EXPIRED");
        assert_eq!(unknown.data.as_ref().unwrap()["code"], "TASK_NOT_FOUND");
        assert_ne!(old.message, unknown.message);
    }

    #[tokio::test]
    async fn running_task_limit_refuses_before_starting_more_work() {
        let tasks = Tasks::default();
        for _ in 0..MAX_RUNNING {
            tasks
                .spawn(|ctx| {
                    Box::pin(async move {
                        ctx.cancelled().await;
                        Err(rmcp::task_manager::TaskExit::Cancelled)
                    })
                })
                .unwrap();
        }
        assert!(
            tasks
                .spawn(|_| panic!("must refuse before starting work"))
                .is_err()
        );
        for manager in tasks.entries.lock().unwrap().values() {
            manager.shutdown();
        }
    }
}
