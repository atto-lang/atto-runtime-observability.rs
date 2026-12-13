//! Fixed-capacity, single-owner reference recorder for synthetic events.
#![no_std]
#![forbid(unsafe_code)]

use observability_abi::Event;

pub struct Recorder<const N: usize> {
    events: [Option<Event>; N],
    len: usize,
    dropped: u64,
}

impl<const N: usize> Recorder<N> {
    pub const fn new() -> Self {
        Self { events: [None; N], len: 0, dropped: 0 }
    }

    /// Returns false when full; existing events are never overwritten.
    pub fn record(&mut self, event: Event) -> bool {
        if self.len == N {
            self.dropped = self.dropped.saturating_add(1);
            return false;
        }
        self.events[self.len] = Some(event);
        self.len += 1;
        true
    }

    pub fn events(&self) -> impl Iterator<Item = &Event> {
        self.events[..self.len].iter().flatten()
    }

    pub const fn dropped(&self) -> u64 { self.dropped }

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
        r.dropped = u64::MAX;
        assert!(!r.record(event(1)));
        assert_eq!(r.dropped(), u64::MAX);
    }
}
