use std::io;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum JournalError {
    #[error("journal database")]
    Database {
        #[source]
        source: turso::Error,
    },
    #[error("journal file: {context}")]
    Io {
        context: String,
        #[source]
        source: io::Error,
    },
    #[error("journal payload")]
    Payload {
        #[source]
        source: serde_json::Error,
    },
    #[error("journal: unknown run {0}")]
    UnknownRun(i64),
    #[error("journal: run {0} has ended, so it cannot be resumed")]
    RunEnded(i64),
    #[error("journal: corrupt row: {0}")]
    Corrupt(String),
    #[error("journal: another session writes to this journal")]
    InUse,
    #[error("journal: run {0} changed after this session read it, so resume it again")]
    Changed(i64),
    #[error(
        "journal: a session makes one Harness and begins one run, so start or resume another session"
    )]
    Begun,
    #[error("journal: run {0} is unfinished, so resume or abandon it before a new run begins")]
    Unfinished(i64),
    #[error("journal: a resumed run must be made by Session::harness, which binds its control")]
    Unbound,
}

impl From<turso::Error> for JournalError {
    fn from(source: turso::Error) -> Self {
        JournalError::Database { source }
    }
}

impl From<serde_json::Error> for JournalError {
    fn from(source: serde_json::Error) -> Self {
        JournalError::Payload { source }
    }
}
