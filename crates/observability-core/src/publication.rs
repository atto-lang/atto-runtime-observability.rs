//! Append-only, bounded concurrent reference publication. No live drain or reuse.
use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use observability_abi::lifecycle_v0::{LifecycleRecord, WireError, RECORD_LEN};
const WORDS: usize = RECORD_LEN / 8;
struct Slot { words: [AtomicU64; WORDS], ready: AtomicBool }
impl Slot {
    fn new() -> Self {
        Self { words: core::array::from_fn(|_| AtomicU64::new(0)), ready: AtomicBool::new(false) }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PublishError { Invalid(WireError), Full, Contended }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnapshotError { OutputTooSmall, Incomplete }
/// Reservation order is not stream sequence, clock order or causality.
pub struct Publication<const N: usize> { next: AtomicUsize, slots: [Slot; N] }
impl<const N: usize> Publication<N> {
    pub fn new() -> Self {
        Self { next: AtomicUsize::new(0), slots: core::array::from_fn(|_| Slot::new()) }
    }
    /// One reservation CAS attempt. Caller accounts for explicit rejections.
    pub fn try_publish(&self, record: &LifecycleRecord) -> Result<(), PublishError> {
        let bytes = record.encode().map_err(PublishError::Invalid)?;
        let index = self.next.load(Ordering::Relaxed);
        if index >= N { return Err(PublishError::Full); }
        self.next.compare_exchange(index, index + 1, Ordering::Relaxed, Ordering::Relaxed)
            .map_err(|_| PublishError::Contended)?;
        let slot = &self.slots[index];
        for (word, chunk) in slot.words.iter().zip(bytes.chunks_exact(8)) {
            let mut lane = [0u8; 8];
            lane.copy_from_slice(chunk);
            word.store(u64::from_le_bytes(lane), Ordering::Relaxed);
        }
        slot.ready.store(true, Ordering::Release);
        Ok(())
    }
    /// Requires exclusive ownership/quiescence. Errors leave output unchanged.
    pub fn snapshot(&mut self, output: &mut [[u8; RECORD_LEN]]) -> Result<usize, SnapshotError> {
        let len = *self.next.get_mut();
        if output.len() < len { return Err(SnapshotError::OutputTooSmall); }
        if self.slots[..len].iter_mut().any(|slot| !*slot.ready.get_mut()) {
            return Err(SnapshotError::Incomplete);
        }
        for (slot, out) in self.slots[..len].iter_mut().zip(output.iter_mut()) {
            for (word, chunk) in slot.words.iter_mut().zip(out.chunks_exact_mut(8)) {
                chunk.copy_from_slice(&word.get_mut().to_le_bytes());
            }
        }
        Ok(len)
    }
}
impl<const N: usize> Default for Publication<N> {
    fn default() -> Self { Self::new() }
}
#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use observability_abi::lifecycle_v0::LifecycleKind;
    fn event(sequence: u64) -> LifecycleRecord {
        LifecycleRecord { kind: LifecycleKind::ActorSpawn, stream: 1, sequence, tick: 0,
            clock_domain: 1, actor: sequence, generation: 1, supervisor: 0,
            supervisor_generation: 0, task: 0, probe_high: 1, probe_low: 0, cause_sequence: 0 }
    }
    #[test]
    fn zero_full_invalid_and_repeat_snapshot() {
        let q = Publication::<0>::new();
        assert_eq!(q.try_publish(&event(1)), Err(PublishError::Full));
        let mut q = Publication::<1>::new();
        assert_eq!(q.try_publish(&event(0)), Err(PublishError::Invalid(WireError::Identity)));
        assert_eq!(q.try_publish(&event(1)), Ok(()));
        assert_eq!(q.try_publish(&event(2)), Err(PublishError::Full));
        assert_eq!(q.snapshot(&mut []), Err(SnapshotError::OutputTooSmall));
        let mut out = [[0u8; RECORD_LEN]; 1];
        assert_eq!(q.snapshot(&mut out), Ok(1));
        assert_eq!(LifecycleRecord::decode(&out[0]), Ok(event(1)));
        assert_eq!(q.snapshot(&mut out), Ok(1));
    }
    #[test]
    fn concurrent_successes_match_untorn_records() {
        let mut q = Publication::<4>::new();
        let (a,b) = std::thread::scope(|s| {
            let a = s.spawn(|| q.try_publish(&event(1)));
            let b = s.spawn(|| q.try_publish(&event(2)));
            (a.join().unwrap(), b.join().unwrap())
        });
        let mut out = [[0u8; RECORD_LEN]; 4];
        let n = q.snapshot(&mut out).unwrap();
        assert_eq!(n, a.is_ok() as usize + b.is_ok() as usize);
        assert!(n >= 1);
        assert_eq!(out[..n].iter().filter(|v| LifecycleRecord::decode(*v) == Ok(event(1))).count(), a.is_ok() as usize);
        assert_eq!(out[..n].iter().filter(|v| LifecycleRecord::decode(*v) == Ok(event(2))).count(), b.is_ok() as usize);
    }
    #[test]
    fn incomplete_snapshot_is_nonmutating() {
        let mut q = Publication::<1>::new();
        *q.next.get_mut() = 1;
        let mut out = [[0xa5u8; RECORD_LEN]; 1];
        assert_eq!(q.snapshot(&mut out), Err(SnapshotError::Incomplete));
        assert_eq!(out, [[0xa5u8; RECORD_LEN]; 1]);
    }
}

#[cfg(test)]
mod capacity_tests {
    extern crate std;
    use super::*;
    use observability_abi::lifecycle_v0::LifecycleKind;
    fn event(sequence: u64) -> LifecycleRecord {
        LifecycleRecord { kind: LifecycleKind::ActorSpawn, stream: 1, sequence,
            tick: u64::MAX-sequence, clock_domain: 1, actor: sequence, generation: 1,
            supervisor: 0, supervisor_generation: 0, task: 0,
            probe_high: u64::MAX, probe_low: sequence, cause_sequence: 0 }
    }
    fn exercise<const N: usize>() {
        let mut q = Publication::<N>::new();
        let results = std::thread::scope(|s| {
            let a = s.spawn(|| q.try_publish(&event(1)));
            let b = s.spawn(|| q.try_publish(&event(2)));
            let c = s.spawn(|| q.try_publish(&event(3)));
            [a.join().unwrap(), b.join().unwrap(), c.join().unwrap()]
        });
        let count = results.iter().filter(|r| r.is_ok()).count();
        assert!(count <= N);
        if N > 0 { assert!(count > 0); }
        for result in results.iter().filter(|r| r.is_err()) {
            assert!(matches!(result, Err(PublishError::Full | PublishError::Contended)));
        }
        let mut out = [[0xa5u8; RECORD_LEN]; 4];
        if count > 0 {
            assert_eq!(q.snapshot(&mut out[..count-1]), Err(SnapshotError::OutputTooSmall));
            assert_eq!(out, [[0xa5u8; RECORD_LEN]; 4]);
        }
        assert_eq!(q.snapshot(&mut out), Ok(count));
        for (i, result) in results.iter().enumerate() {
            let expected = event(i as u64 + 1);
            assert_eq!(out[..count].iter().filter(|b| LifecycleRecord::decode(*b) == Ok(expected)).count(), result.is_ok() as usize);
        }
        assert!(out[count..].iter().all(|b| *b == [0xa5u8; RECORD_LEN]));
    }
    #[test]
    fn three_producers_capacity_and_output_atomicity() {
        for _ in 0..16 { exercise::<0>(); exercise::<1>(); exercise::<2>(); exercise::<3>(); }
    }
}
