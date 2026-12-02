use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EventLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl EventLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

/// One structured log line. Never contains packet payloads or secrets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub seq: u64,
    pub timestamp_ms: u64,
    pub level: EventLevel,
    pub scope: String,
    pub message: String,
}

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// Cloneable callback implemented by the UI bridge.
#[derive(Clone)]
pub struct EventSink(Arc<dyn Fn(Event) + Send + Sync>);

impl EventSink {
    pub fn new<F>(f: F) -> Self
    where
        F: Fn(Event) + Send + Sync + 'static,
    {
        Self(Arc::new(f))
    }

    pub fn noop() -> Self {
        Self::new(|_| {})
    }

    pub fn emit(&self, event: Event) {
        (self.0)(event)
    }
}

impl std::fmt::Debug for EventSink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("EventSink(..)")
    }
}

/// Bounded in-memory log shared by a transport and its UI.
#[derive(Clone, Debug)]
pub struct EventLog {
    inner: Arc<Mutex<EventLogInner>>,
    capacity: usize,
}

#[derive(Debug)]
struct EventLogInner {
    next_seq: u64,
    entries: VecDeque<Event>,
}

impl EventLog {
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.max(1);
        Self {
            inner: Arc::new(Mutex::new(EventLogInner {
                next_seq: 1,
                entries: VecDeque::with_capacity(capacity),
            })),
            capacity,
        }
    }

    pub fn push(
        &self,
        level: EventLevel,
        scope: impl Into<String>,
        message: impl Into<String>,
    ) -> Event {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let event = Event {
            seq: inner.next_seq,
            timestamp_ms: now_ms(),
            level,
            scope: scope.into(),
            message: message.into(),
        };
        inner.next_seq += 1;
        inner.entries.push_back(event.clone());
        while inner.entries.len() > self.capacity {
            inner.entries.pop_front();
        }
        event
    }

    pub fn sink(&self) -> EventSink {
        let log = self.clone();
        EventSink::new(move |event| {
            let mut inner = log.inner.lock().unwrap_or_else(|e| e.into_inner());
            inner.entries.push_back(event);
            while inner.entries.len() > log.capacity {
                inner.entries.pop_front();
            }
        })
    }

    pub fn snapshot(&self) -> Vec<Event> {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entries
            .iter()
            .cloned()
            .collect()
    }

    pub fn len(&self) -> usize {
        self.inner
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .entries
            .len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_is_bounded_and_sequenced() {
        let log = EventLog::new(2);
        log.push(EventLevel::Info, "test", "one");
        log.push(EventLevel::Warn, "test", "two");
        log.push(EventLevel::Error, "test", "three");
        let entries = log.snapshot();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].seq, 2);
        assert_eq!(entries[1].seq, 3);
        assert_eq!(entries[1].message, "three");
    }

    #[test]
    fn sink_writes_into_log() {
        let log = EventLog::new(8);
        let sink = log.sink();
        sink.emit(Event {
            seq: 1,
            timestamp_ms: 0,
            level: EventLevel::Info,
            scope: "x".into(),
            message: "y".into(),
        });
        assert_eq!(log.len(), 1);
    }
}
