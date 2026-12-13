# Runtime recorder loss semantics (candidate v0)

Scope: single-owner reference recorder in this workspace, not the existing guest Trace buffer or profiler wire ABI. Coordinate with [common-source instrumentation proposal #121](https://github.com/atto-lang/atto-common-source/pull/121), [profiler #31](https://github.com/atto-lang/atto-profiler.rs/pull/31), and normative atto-spec. Do not assign a wire ordinal or change the existing guest Trace saturation limit.

- Full: retain existing prefix, reject the new synthetic event and increment cumulative loss.
- Clear: remove retained events; preserve cumulative loss and overflow state. This operation is not a delivery acknowledgement.
- Exact(n): measured count is representable, including an exact maximum.
- AtLeast(n): reported lower bound only; at least one loss exceeded representable range. Never convert to Exact.
- Unknown: loss not measured, never infer zero.
- Loss alone does not prove completeness, actor identity, timing provenance or tenant authorization.

Backend adapters must preserve these distinctions, not silently cast to signed narrow integers or floating point. Transport mapping is future work; fixture values are conceptual integers and not a wire protocol. Separate producer loss from downstream sampling and export loss. Runtime instrumentation must not block actor execution or add unbounded memory. All compiler integration and concurrency qualification is NOT_EXECUTED.
