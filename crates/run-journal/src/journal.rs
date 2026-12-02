use std::fs::{self, OpenOptions};
use std::io;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use runvil::harness::{Record, RunId};
use serde_json::Value;
use tokio::sync::Mutex;

use crate::db::{Db, utf8};
use crate::error::JournalError;
use crate::session::{Holder, LockFile, Resumed, Session, own};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub prompt: String,
    pub args: String,
    pub model: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Journal {
    db: Arc<Mutex<Db>>,
    writer: Arc<Mutex<Db>>,
    lock: LockFile,
}

impl Journal {
    pub async fn open(path: &Path) -> Result<Journal, JournalError> {
        let (path, lock) = if in_memory(path) {
            static MEMORY: AtomicU64 = AtomicU64::new(0);
            let lock = LockFile {
                path: None,
                id: Some(Holder::Memory(MEMORY.fetch_add(1, Ordering::Relaxed))),
            };
            (path.to_path_buf(), lock)
        } else {
            utf8(path)?;
            let resolved = resolve(path)?;
            let mut lock = resolved.clone().into_os_string();
            lock.push("-lck");
            let id = file_id(&resolved);
            let lock = LockFile {
                path: Some(PathBuf::from(lock)),
                id,
            };
            let opened = if resolved.to_str().is_some() {
                resolved
            } else {
                path.to_path_buf()
            };
            (opened, lock)
        };
        let db = Db::open(&path).await?;
        let writer = db.connect()?;
        Ok(Journal {
            db: Arc::new(Mutex::new(db)),
            writer: Arc::new(Mutex::new(writer)),
            lock,
        })
    }

    pub async fn unfinished(&self) -> Result<Option<(RunId, Launch)>, JournalError> {
        let latest = self.db.lock().await.latest().await?;
        Ok(latest
            .filter(|run| !run.ended)
            .map(|run| (RunId::from_raw(run.id), run.launch)))
    }

    pub async fn records(&self, run: RunId) -> Result<Vec<Record>, JournalError> {
        let mut db = self.db.lock().await;
        db.run(run.get()).await?;
        Ok(db
            .records(run.get())
            .await?
            .into_iter()
            .map(|stored| stored.record)
            .collect::<Vec<_>>())
    }

    pub async fn first_event(
        &self,
        run: RunId,
        task_id: &str,
        kind: &str,
    ) -> Result<Option<Value>, JournalError> {
        self.db
            .lock()
            .await
            .first_event(run.get(), task_id, kind)
            .await
    }

    pub async fn abandon(&self, run: RunId, reason: &str) -> Result<(), JournalError> {
        let _owned = own(&self.lock)?;
        let mut db = self.db.lock().await;
        db.run(run.get()).await?;
        db.end(run.get(), "failed", reason).await
    }

    #[must_use]
    pub fn start(&self, launch: Launch) -> Session {
        Session::new(Arc::clone(&self.writer), self.lock.clone(), launch, None)
    }

    pub async fn resume(&self, run: RunId) -> Result<Session, JournalError> {
        let _reading = own(&self.lock)?;
        let mut db = self.db.lock().await;
        let row = db.run(run.get()).await?;
        if row.ended {
            return Err(JournalError::RunEnded(row.id));
        }
        let seed = row.seed()?;
        let records = db.records(row.id).await?;
        let stops = db.stops(row.id).await?;
        drop(db);
        if let Some(stop) = stops
            .iter()
            .find(|stop| usize::try_from(stop.after).map_or(true, |after| after > records.len()))
        {
            return Err(JournalError::Corrupt(format!(
                "expected a stop after at most the run's {} records, found one after record {}",
                records.len(),
                stop.after
            )));
        }
        Ok(Session::new(
            Arc::clone(&self.writer),
            self.lock.clone(),
            row.launch,
            Some(Resumed {
                run: row.id,
                started_at: row.started_at,
                seed,
                records,
                stops,
            }),
        ))
    }
}

#[cfg(unix)]
fn file_id(path: &Path) -> Option<Holder> {
    fs::metadata(path)
        .ok()
        .map(|metadata| Holder::File(metadata.dev(), metadata.ino()))
}

#[cfg(not(unix))]
fn file_id(_path: &Path) -> Option<Holder> {
    None
}

fn in_memory(path: &Path) -> bool {
    path.as_os_str() == ":memory:"
}

fn resolve(path: &Path) -> Result<PathBuf, JournalError> {
    let failed = |source| JournalError::Io {
        context: format!("resolve {}", path.display()),
        source,
    };
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => {
            return Err(failed(io::Error::new(
                io::ErrorKind::InvalidInput,
                "journal path is not a regular file",
            )));
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(failed)?;
        }
        Err(error) => return Err(failed(error)),
    }
    fs::canonicalize(path).map_err(failed)
}
