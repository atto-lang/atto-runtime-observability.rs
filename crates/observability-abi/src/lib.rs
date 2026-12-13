//! Candidate synthetic event ABI, not a deployed wire format.
#![no_std]
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Event {
    pub tick: u64,
    pub actor_id: u64,
    pub generation: u64,
    pub kind: EventKind,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EventKind {
    ActorStart,
    ActorStop,
    MailboxEnqueue,
    MailboxDequeue,
    TaskSuspend,
    TaskResume,
}

pub const PRODUCTION_QUALIFIED: bool = false;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_distinguishes_events() {
        let a = Event { tick: 1, actor_id: 2, generation: 3, kind: EventKind::ActorStart };
        let b = Event { generation: 4, ..a };
        assert_ne!(a, b);
    }
}
