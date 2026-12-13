//! Candidate single-owner bounded lifecycle transport. No live capture or authorization.
use observability_abi::{Loss, lifecycle_v0::{LifecycleRecord, WireError}};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QueueError { InvalidSession, Closed, Wire(WireError), Identity, Order, Full, Terminal }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Terminal {
    pub last_sequence: u64,
    pub accepted: u64,
    /// Missing positions in the declared sequence space, not inferred producer losses.
    pub missing_sequence_positions: u64,
    pub producer_loss: Loss,
}

/// Fixed-size ring, one exclusive owner, no allocator or synchronization.
/// Stream and clock identity must be bound by an authorized caller.
/// Queue acceptance is not durable delivery. A rejected record is unconsumed.
pub struct StreamQueue<const N: usize> {
    slots: [Option<LifecycleRecord>; N],
    head: usize,
    tail: usize,
    len: usize,
    stream: u64,
    clock_domain: u64,
    last: u64,
    accepted: u64,
    closed: bool,
}

impl<const N: usize> StreamQueue<N> {
    pub fn new(stream: u64, clock_domain: u64) -> Result<Self, QueueError> {
        if stream == 0 || clock_domain == 0 { return Err(QueueError::InvalidSession); }
        Ok(Self { slots:[None; N], head:0, tail:0, len:0,
            stream, clock_domain, last:0, accepted:0, closed:false })
    }

    /// Decode and validate before committing any mutation. Full returns an
    /// explicit retryable rejection and does not advance the sequence cursor.
    pub fn push(&mut self, bytes: &[u8]) -> Result<(), QueueError> {
        if self.closed { return Err(QueueError::Closed); }
        let record = LifecycleRecord::decode(bytes).map_err(QueueError::Wire)?;
        if record.stream != self.stream || record.clock_domain != self.clock_domain {
            return Err(QueueError::Identity);
        }
        if record.sequence <= self.last { return Err(QueueError::Order); }
        if self.len == N { return Err(QueueError::Full); }
        self.slots[self.tail] = Some(record);
        self.tail = if self.tail + 1 == N { 0 } else { self.tail + 1 };
        self.len += 1;
        self.last = record.sequence;
        // accepted_before <= previous last < new sequence <= u64::MAX.
        self.accepted += 1;
        Ok(())
    }

    pub fn pop(&mut self) -> Option<LifecycleRecord> {
        if self.len == 0 { return None; }
        let record = self.slots[self.head].take();
        self.head = if self.head + 1 == N { 0 } else { self.head + 1 };
        self.len -= 1;
        record
    }

    pub const fn len(&self) -> usize { self.len }
    pub const fn is_empty(&self) -> bool { self.len == 0 }
    pub const fn is_closed(&self) -> bool { self.closed }

    /// Terminal metadata is supplied by a trusted, independently validated
    /// session envelope. Sealing prohibits further acceptance but allows drain.
    /// No authentication, completeness, causal or end-to-end delivery claim.
    pub fn finish(&mut self, last_sequence: u64, producer_loss: Loss) -> Result<Terminal, QueueError> {
        if self.closed { return Err(QueueError::Closed); }
        if last_sequence < self.last { return Err(QueueError::Terminal); }
        let summary = Terminal { last_sequence, accepted:self.accepted,
            missing_sequence_positions:last_sequence-self.accepted, producer_loss };
        self.closed = true;
        Ok(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use observability_abi::lifecycle_v0::{LifecycleKind, RECORD_LEN};

    fn record(stream:u64, clock_domain:u64, sequence:u64) -> [u8; RECORD_LEN] {
        LifecycleRecord { kind:LifecycleKind::ActorSpawn, stream, sequence,
            tick:0, clock_domain, actor:1, generation:1, supervisor:0,
            supervisor_generation:0, task:0, probe_high:1, probe_low:0,
            cause_sequence:0 }.encode().unwrap()
    }
    #[test]
    fn full_retry_fifo_wrap_and_terminal() {
        let mut q=StreamQueue::<2>::new(1,2).unwrap();
        assert_eq!(q.push(&record(1,2,1)),Ok(()));
        assert_eq!(q.push(&record(1,2,3)),Ok(()));
        assert_eq!(q.push(&record(1,2,4)),Err(QueueError::Full));
        assert_eq!(q.pop().unwrap().sequence,1);
        assert_eq!(q.push(&record(1,2,4)),Ok(()));
        assert_eq!(q.finish(3,Loss::Unknown),Err(QueueError::Terminal));
        assert!(!q.is_closed());
        assert_eq!(q.finish(6,Loss::AtLeast(10)),Ok(Terminal{
            last_sequence:6,accepted:3,missing_sequence_positions:3,producer_loss:Loss::AtLeast(10)
        }));
        assert_eq!(q.push(&record(1,2,7)),Err(QueueError::Closed));
        assert_eq!(q.pop().unwrap().sequence,3);
        assert_eq!(q.pop().unwrap().sequence,4);
        assert!(q.is_empty());
        assert_eq!(q.pop(),None);
        assert_eq!(q.finish(6,Loss::Unknown),Err(QueueError::Closed));
    }
    #[test]
    fn invalid_input_does_not_commit_or_consume_capacity() {
        let mut q=StreamQueue::<1>::new(1,2).unwrap();
        assert_eq!(q.push(&[]),Err(QueueError::Wire(WireError::Length)));
        assert_eq!(q.push(&record(2,2,9)),Err(QueueError::Identity));
        assert_eq!(q.push(&record(1,3,9)),Err(QueueError::Identity));
        assert!(q.is_empty());
        assert_eq!(q.push(&record(1,2,1)),Ok(()));
        assert_eq!(q.pop().unwrap().sequence,1);
        assert_eq!(q.push(&record(1,2,1)),Err(QueueError::Order));
        assert_eq!(q.push(&record(1,2,2)),Ok(()));
    }
    #[test]
    fn zero_capacity_and_max_sequence() {
        assert!(matches!(StreamQueue::<1>::new(0,2),Err(QueueError::InvalidSession)));
        let mut q=StreamQueue::<0>::new(1,2).unwrap();
        assert_eq!(q.push(&record(1,2,1)),Err(QueueError::Full));
        assert_eq!(q.pop(),None);
        assert_eq!(q.finish(u64::MAX,Loss::Unknown).unwrap().missing_sequence_positions,u64::MAX);
        let mut q=StreamQueue::<1>::new(1,2).unwrap();
        assert_eq!(q.push(&record(1,2,u64::MAX)),Ok(()));
        assert_eq!(q.pop().unwrap().sequence,u64::MAX);
        assert_eq!(q.push(&record(1,2,1)),Err(QueueError::Order));
        assert_eq!(q.finish(u64::MAX,Loss::Exact(0)).unwrap().missing_sequence_positions,u64::MAX-1);
    }
}
