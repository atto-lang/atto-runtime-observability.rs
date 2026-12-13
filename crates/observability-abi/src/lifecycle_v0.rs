//! Candidate portable lifecycle envelope, not the profiler's separate format.
pub const RECORD_LEN: usize = 104;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum LifecycleKind {
    ActorSpawn = 1,
    ActorExit = 2,
    ActorRestart = 3,
    ActorSend = 4,
    ActorReceive = 5,
    TaskSuspend = 6,
    TaskResume = 7,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WireError { Length, Version, Kind, Reserved, Identity, Cause }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LifecycleRecord {
    pub kind: LifecycleKind,
    pub stream: u64,
    pub sequence: u64,
    pub tick: u64,
    pub clock_domain: u64,
    pub actor: u64,
    pub generation: u64,
    pub supervisor: u64,
    pub supervisor_generation: u64,
    pub task: u64,
    pub probe_high: u64,
    pub probe_low: u64,
    pub cause_sequence: u64,
}

impl LifecycleRecord {
    fn validate(&self) -> Result<(), WireError> {
        if self.stream == 0 || self.sequence == 0 || self.clock_domain == 0
            || self.actor == 0 || self.generation == 0
            || (self.supervisor == 0) != (self.supervisor_generation == 0)
            || (matches!(self.kind, LifecycleKind::TaskSuspend | LifecycleKind::TaskResume) && self.task == 0)
            || (self.probe_high == 0 && self.probe_low == 0) {
            return Err(WireError::Identity);
        }
        if self.cause_sequence >= self.sequence { return Err(WireError::Cause); }
        Ok(())
    }

    pub fn encode(&self) -> Result<[u8; RECORD_LEN], WireError> {
        self.validate()?;
        let mut out = [0u8; RECORD_LEN];
        out[1] = self.kind as u8;
        for (i, field) in [self.stream, self.sequence, self.tick, self.clock_domain,
            self.actor, self.generation, self.supervisor, self.supervisor_generation,
            self.task, self.probe_high, self.probe_low, self.cause_sequence].iter().enumerate() {
            let start = 8 + i * 8;
            out[start..start+8].copy_from_slice(&field.to_le_bytes());
        }
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, WireError> {
        if bytes.len() != RECORD_LEN { return Err(WireError::Length); }
        if bytes[0] != 0 { return Err(WireError::Version); }
        if bytes[2..8].iter().any(|&b| b != 0) { return Err(WireError::Reserved); }
        let kind = match bytes[1] {
            1 => LifecycleKind::ActorSpawn, 2 => LifecycleKind::ActorExit,
            3 => LifecycleKind::ActorRestart, 4 => LifecycleKind::ActorSend,
            5 => LifecycleKind::ActorReceive, 6 => LifecycleKind::TaskSuspend,
            7 => LifecycleKind::TaskResume, _ => return Err(WireError::Kind),
        };
        let mut f = [0u64; 12];
        for (i, field) in f.iter_mut().enumerate() {
            let start = 8 + i*8;
            let mut lane = [0u8; 8];
            lane.copy_from_slice(&bytes[start..start+8]);
            *field = u64::from_le_bytes(lane);
        }
        let record = Self { kind, stream:f[0], sequence:f[1], tick:f[2], clock_domain:f[3],
            actor:f[4], generation:f[5], supervisor:f[6], supervisor_generation:f[7],
            task:f[8], probe_high:f[9], probe_low:f[10], cause_sequence:f[11] };
        record.validate()?;
        Ok(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const GOLDEN: [u8; RECORD_LEN] = [0, 6, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 8, 7, 6, 5, 4, 3, 2, 1, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 6, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0, 0, 0, 0, 0, 0, 239, 205, 171, 137, 103, 69, 35, 1, 16, 50, 84, 118, 152, 186, 220, 254, 1, 0, 0, 0, 0, 0, 0, 0];
    #[test]
    fn independent_golden_bytes() {
        let r = LifecycleRecord { kind: LifecycleKind::TaskSuspend, stream:1, sequence:2,
            tick:0x0102030405060708, clock_domain:3, actor:4, generation:5,
            supervisor:6, supervisor_generation:7, task:8,
            probe_high:0x0123456789abcdef, probe_low:0xfedcba9876543210, cause_sequence:1 };
        assert_eq!(r.encode(), Ok(GOLDEN));
        assert_eq!(LifecycleRecord::decode(&GOLDEN), Ok(r));
    }
    #[test]
    fn header_and_length_denial() {
        for index in 0..8 {
            for value in 0..=255u8 {
                let mut b = GOLDEN;
                b[index] = value;
                let valid = if index == 1 { (1..=7).contains(&value) } else { value == 0 };
                assert_eq!(LifecycleRecord::decode(&b).is_ok(), valid);
            }
        }
        for len in 0..RECORD_LEN { assert_eq!(LifecycleRecord::decode(&GOLDEN[..len]),Err(WireError::Length)); }
        assert_eq!(LifecycleRecord::decode(&[0; RECORD_LEN+1]),Err(WireError::Length));
    }
    #[test]
    fn identity_and_cause_denial() {
        for lane in [0usize,1,3,4,5,6,7,8] {
            let mut b = GOLDEN;
            b[8+lane*8..16+lane*8].fill(0);
            assert_eq!(LifecycleRecord::decode(&b),Err(WireError::Identity));
        }
        let mut b=GOLDEN;
        b[80..96].fill(0);
        assert_eq!(LifecycleRecord::decode(&b),Err(WireError::Identity));
        let mut b=GOLDEN;
        b[96..104].copy_from_slice(&2u64.to_le_bytes());
        assert_eq!(LifecycleRecord::decode(&b),Err(WireError::Cause));
    }
}
