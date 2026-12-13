//! Fixed-capacity, single-owner reference recorder for synthetic events.
#![no_std]
#![forbid(unsafe_code)]

use observability_abi::{Event, Loss};

pub struct Recorder<const N: usize> {
    events: [Option<Event>; N],
    len: usize,
    dropped: u64,
    loss_exceeded_counter: bool,
}

impl<const N: usize> Recorder<N> {
    pub const fn new() -> Self {
        Self { events: [None; N], len: 0, dropped: 0, loss_exceeded_counter: false }
    }

    /// Returns false when full; existing events are never overwritten.
    pub fn record(&mut self, event: Event) -> bool {
        if self.len == N {
            match self.dropped.checked_add(1) {
                Some(next) => self.dropped = next,
                None => self.loss_exceeded_counter = true,
            }
            return false;
        }
        self.events[self.len] = Some(event);
        self.len += 1;
        true
    }

    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.events[..self.len].iter().flatten()
    }

    /// Compatibility accessor: lower bound after counter overflow.
    pub const fn dropped(&self) -> u64 { self.dropped }

    pub const fn loss(&self) -> Loss {
        if self.loss_exceeded_counter { Loss::AtLeast(self.dropped) }
        else { Loss::Exact(self.dropped) }
    }

    /// Clear captured events; preserve cumulative drop count.
    pub fn clear(&mut self) {
        self.events[..self.len].fill(None);
        self.len = 0;
    }
}

impl<const N: usize> Default for Recorder<N> {
    fn default() -> Self { Self::new() }
}

pub const PRODUCTION_QUALIFIED: bool = false;

#[cfg(test)]
mod tests {
    use super::*;
    use observability_abi::EventKind;

    fn event(tick: u64) -> Event {
        Event { tick, actor_id: 1, generation: 1, kind: EventKind::ActorStart }
    }

    #[test]
    fn full_buffer_preserves_order_and_counts_drops() {
        let mut r = Recorder::<2>::new();
        assert!(r.record(event(1)));
        assert!(r.record(event(2)));
        assert!(!r.record(event(3)));
        assert_eq!(r.dropped(), 1);
        assert!(r.events().copied().eq([event(1), event(2)]));
        r.clear();
        assert_eq!(r.events().count(), 0);
        assert!(r.record(event(4)));
        assert_eq!(r.dropped(), 1);
    }

    #[test]
    fn zero_capacity_rejects_safely() {
        let mut r = Recorder::<0>::new();
        assert!(!r.record(event(1)));
        assert_eq!(r.events().count(), 0);
        assert_eq!(r.dropped(), 1);
    }

    #[test]
    fn dropped_counter_saturates() {
        let mut r = Recorder::<0>::new();
        r.dropped = u64::MAX - 1;
        assert!(!r.record(event(1)));
        assert_eq!(r.loss(), Loss::Exact(u64::MAX));
        assert!(!r.record(event(2)));
        assert_eq!(r.loss(), Loss::AtLeast(u64::MAX));
        r.clear();
        assert!(!r.record(event(3)));
        assert_eq!(r.loss(), Loss::AtLeast(u64::MAX));
    }
}

#[cfg(test)]
mod model_tests {
    use super::*;
    use observability_abi::EventKind;
    fn enumerate<const N: usize>() {
        for mut sequence in 0..3usize.pow(8) {
            let mut r = Recorder::<N>::new();
            let mut oracle = [None; N];
            let mut count = 0usize;
            let mut losses = 0u64;
            for i in 0..8u64 {
                let op = sequence % 3;
                sequence /= 3;
                if op == 0 {
                    r.clear();
                    oracle = [None; N];
                    count = 0;
                } else {
                    let e = Event { tick: i*2+op as u64, actor_id: 1, generation: 1, kind: EventKind::ActorStart };
                    let expected = count < N;
                    if expected {
                        oracle[count] = Some(e);
                        count += 1;
                    } else {
                        losses += 1;
                    }
                    assert_eq!(r.record(e), expected);
                }
                assert_eq!(r.events().copied().count(), count);
                assert!(r.events().copied().eq(oracle.iter().copied().flatten()));
                assert_eq!(r.loss(), Loss::Exact(losses));
            }
        }
    }
    #[test]
    fn bounded_sequential_histories() {
        enumerate::<0>(); enumerate::<1>(); enumerate::<2>(); enumerate::<3>();
    }
}

pub mod lifecycle_queue;

#[cfg(all(target_has_atomic = "ptr", target_has_atomic = "8", target_has_atomic = "64"))]
pub mod publication;
