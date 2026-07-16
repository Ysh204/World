use world_record::journal::JournalEntry;
use world_core::id::CapabilityProtocolId;
use world_core::journal::EventPhase;
use std::collections::HashSet;

/// Cursor through a journal for replay validation.
#[derive(Debug, Clone)]
pub struct ReplayCursor {
    entries: Vec<JournalEntry>,
    position: usize,
    mode: crate::mode::ReplayMode,
    consumed: HashSet<usize>,
}

impl ReplayCursor {
    pub fn new(entries: Vec<JournalEntry>, mode: crate::mode::ReplayMode) -> Self {
        Self {
            entries,
            position: 0,
            mode,
            consumed: HashSet::new(),
        }
    }

    pub fn remaining(&self) -> usize {
        self.entries.len().saturating_sub(self.consumed.len())
    }

    pub fn expect_http_request(&mut self, url: &str) -> Result<(), crate::error::ReplayMismatch> {
        if self.mode == crate::mode::ReplayMode::Causal {
            return self.expect_http_request_causal(url);
        }
        self.expect_http_request_strict(url)
    }

    fn expect_http_request_strict(&mut self, url: &str) -> Result<(), crate::error::ReplayMismatch> {
        loop {
            if self.position >= self.entries.len() {
                return Err(crate::error::ReplayMismatch::new(
                    "recorded request",
                    "journal exhausted",
                ));
            }
            let entry = &self.entries[self.position];
            let idx = self.position;
            self.position += 1;

            if entry.envelope.operation.protocol != CapabilityProtocolId::HTTP_CLIENT {
                continue;
            }
            if entry.envelope.phase != EventPhase::Requested {
                continue;
            }

            let recorded_url = entry
                .envelope
                .operation
                .resource
                .as_deref()
                .unwrap_or("");
            if recorded_url != url {
                return Err(crate::error::ReplayMismatch::new(recorded_url, url));
            }
            self.consumed.insert(idx);
            return Ok(());
        }
    }

    fn expect_http_request_causal(&mut self, url: &str) -> Result<(), crate::error::ReplayMismatch> {
        for (idx, entry) in self.entries.iter().enumerate() {
            if self.consumed.contains(&idx) {
                continue;
            }
            if entry.envelope.operation.protocol != CapabilityProtocolId::HTTP_CLIENT {
                continue;
            }
            if entry.envelope.phase != EventPhase::Requested {
                continue;
            }
            let recorded_url = entry
                .envelope
                .operation
                .resource
                .as_deref()
                .unwrap_or("");
            if recorded_url == url {
                self.consumed.insert(idx);
                self.position = idx + 1;
                return Ok(());
            }
        }
        Err(crate::error::ReplayMismatch::new("recorded request", url))
    }

    pub fn next_http_response(
        &mut self,
    ) -> Result<world_http::response::HttpResponse, crate::error::ReplayError> {
        loop {
            if self.position >= self.entries.len() {
                return Err(crate::error::ReplayError::Exhausted);
            }
            let entry = self.entries[self.position].clone();
            let idx = self.position;
            self.position += 1;

            if entry.envelope.operation.protocol != CapabilityProtocolId::HTTP_CLIENT {
                continue;
            }
            if entry.envelope.phase != EventPhase::Observed {
                continue;
            }

            self.consumed.insert(idx);
            return Ok(parse_http_response(entry));
        }
    }

    pub fn expect_fs_read(&mut self, path: &str) -> Result<(), crate::error::ReplayMismatch> {
        loop {
            if self.position >= self.entries.len() {
                return Err(crate::error::ReplayMismatch::new(
                    "recorded fs read",
                    "journal exhausted",
                ));
            }
            let entry = &self.entries[self.position];
            let idx = self.position;
            self.position += 1;

            if entry.envelope.operation.protocol != CapabilityProtocolId::DIRECTORY_READ {
                continue;
            }
            if entry.envelope.phase != EventPhase::Requested {
                continue;
            }
            let recorded = entry
                .envelope
                .operation
                .resource
                .as_deref()
                .unwrap_or("");
            if recorded != path {
                return Err(crate::error::ReplayMismatch::new(recorded, path));
            }
            self.consumed.insert(idx);
            return Ok(());
        }
    }

    pub fn next_fs_read(&mut self) -> Result<bytes::Bytes, crate::error::ReplayError> {
        loop {
            if self.position >= self.entries.len() {
                return Err(crate::error::ReplayError::Exhausted);
            }
            let entry = self.entries[self.position].clone();
            let idx = self.position;
            self.position += 1;

            if entry.envelope.operation.protocol != CapabilityProtocolId::DIRECTORY_READ {
                continue;
            }
            if entry.envelope.phase != EventPhase::Observed {
                continue;
            }
            self.consumed.insert(idx);
            return Ok(match entry.envelope.payload {
                world_core::id::PayloadRef::Inline(bytes) => bytes::Bytes::from(bytes),
                _ => bytes::Bytes::new(),
            });
        }
    }
}

fn parse_http_response(entry: JournalEntry) -> world_http::response::HttpResponse {
    let status: u16 = entry
        .envelope
        .operation
        .resource
        .as_deref()
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let body = match entry.envelope.payload {
        world_core::id::PayloadRef::Inline(bytes) => bytes::Bytes::from(bytes),
        _ => bytes::Bytes::new(),
    };
    world_http::response::HttpResponse {
        status,
        headers: Vec::new(),
        body,
    }
}
