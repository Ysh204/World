use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use world_core::journal::compute_integrity;
use world_record::journal::JournalEntry;
use world_record::writer::read_json_lines;

pub fn journal_info(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let entries = load_journal(path)?;
    let mut by_protocol: HashMap<String, usize> = HashMap::new();
    let mut by_phase: HashMap<String, usize> = HashMap::new();
    let mut determinism = None;

    for entry in &entries {
        *by_protocol
            .entry(entry.envelope.operation.protocol.to_string())
            .or_default() += 1;
        *by_phase
            .entry(format!("{:?}", entry.envelope.phase))
            .or_default() += 1;
        determinism = Some(entry.determinism);
    }

    println!("Journal: {}", path.display());
    println!("Events: {}", entries.len());
    if let Some(d) = determinism {
        println!("Determinism: {} — {}", d, d.description());
    }
    println!("\nBy protocol:");
    for (protocol, count) in by_protocol {
        println!("  {protocol}: {count}");
    }
    println!("\nBy phase:");
    for (phase, count) in by_phase {
        println!("  {phase}: {count}");
    }

    Ok(())
}

pub fn journal_dump(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let entries = load_journal(path)?;
    for entry in entries {
        let line = serde_json::to_string_pretty(&entry.envelope)?;
        println!("{line}\n---");
    }
    Ok(())
}

pub fn journal_validate(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let entries = load_journal(path)?;
    let mut failures = 0usize;

    for (index, entry) in entries.iter().enumerate() {
        let expected = entry.envelope.integrity.clone();
        let actual = compute_integrity(&entry.envelope);
        if expected != actual {
            failures += 1;
            eprintln!(
                "event {index} (id {}): integrity mismatch",
                entry.envelope.event_id.0
            );
        }
    }

    if failures == 0 {
        println!("OK: {} events validated", entries.len());
    } else {
        eprintln!("FAIL: {failures}/{} events failed integrity check", entries.len());
        std::process::exit(1);
    }

    Ok(())
}

fn load_journal(path: &Path) -> Result<Vec<JournalEntry>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    Ok(read_json_lines(reader)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use world_core::determinism::DeterminismLevel;
    use world_core::id::{CapabilityId, EventId, LogicalTaskId};
    use world_core::journal::{EventEnvelope, EventPhase, OperationDescriptor};
    use world_record::writer::JsonJournalWriter;
    use std::io::Cursor;

    #[test]
    fn roundtrip_json_lines() {
        let journal = world_record::journal::InMemoryJournal::new();
        let event_id = journal.next_event_id();
        let envelope = EventEnvelope::builder(
            event_id,
            LogicalTaskId(1),
            CapabilityId(1),
            OperationDescriptor::new(CapabilityProtocolId::HTTP_CLIENT, "request")
                .with_resource("https://example.com".into()),
            EventPhase::Requested,
        )
        .build();
        let entry = JournalEntry {
            envelope,
            determinism: DeterminismLevel::D1Observable,
        };

        let mut buf = Vec::new();
        {
            let writer = JsonJournalWriter::new(Cursor::new(&mut buf));
            writer.write(&entry).unwrap();
            writer.flush().unwrap();
        }

        let parsed = read_json_lines(Cursor::new(buf)).unwrap();
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].envelope.event_id, event_id);
    }
}
