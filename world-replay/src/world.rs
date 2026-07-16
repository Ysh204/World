use crate::journal::ReplayCursor;
use crate::mode::ReplayMode;
use world_http::{HttpClient, HttpError, HttpRequest, HttpResponse};
use world_record::journal::InMemoryJournal;

/// HTTP client that replays from a journal with request validation.
pub struct ReplayHttpClient {
    cursor: std::sync::Mutex<ReplayCursor>,
}

impl ReplayHttpClient {
    pub fn new(entries: Vec<world_record::journal::JournalEntry>, mode: ReplayMode) -> Self {
        Self {
            cursor: std::sync::Mutex::new(ReplayCursor::new(entries, mode)),
        }
    }

    pub fn from_journal(journal: &InMemoryJournal, mode: ReplayMode) -> Self {
        Self::new(journal.entries(), mode)
    }
}

impl HttpClient for ReplayHttpClient {
    async fn request(&self, request: HttpRequest) -> Result<HttpResponse, HttpError> {
        let mut cursor = self.cursor.lock().unwrap();
        cursor
            .expect_http_request(&request.url)
            .map_err(|m| HttpError::Other(format!("replay mismatch: {}", m.expected)))?;
        cursor
            .next_http_response()
            .map_err(|e| HttpError::Other(e.to_string()))
    }
}

/// Hybrid replay builder — selected capabilities replay, others live.
pub struct HybridReplayBuilder {
    entries: Vec<world_record::journal::JournalEntry>,
    mode: ReplayMode,
}

impl HybridReplayBuilder {
    pub fn from_journal(journal: &InMemoryJournal) -> Self {
        Self {
            entries: journal.entries(),
            mode: ReplayMode::Hybrid,
        }
    }

    pub fn from_entries(entries: Vec<world_record::journal::JournalEntry>) -> Self {
        Self {
            entries,
            mode: ReplayMode::Hybrid,
        }
    }

    pub fn mode(mut self, mode: ReplayMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn replay_http(self) -> ReplayHttpClient {
        ReplayHttpClient::new(self.entries.clone(), self.mode)
    }

    pub fn replay_fs(self) -> crate::fs::ReplayDirectoryRead {
        crate::fs::ReplayDirectoryRead::new(self.entries, self.mode)
    }

    /// Build a hybrid replay world with live capabilities alongside replayed HTTP.
    pub fn with_live<L>(self, live: L) -> HybridReplayWorld<L> {
        HybridReplayWorld {
            http: self.replay_http(),
            live,
        }
    }
}

/// Hybrid replay — selected capabilities replay while others use live implementations.
pub struct HybridReplayWorld<L> {
    pub http: ReplayHttpClient,
    pub live: L,
}

pub struct ReplayWorld {
    pub http: ReplayHttpClient,
}

impl ReplayWorld {
    pub fn from_journal(journal: &InMemoryJournal) -> Self {
        Self {
            http: HybridReplayBuilder::from_journal(journal).replay_http(),
        }
    }
}
