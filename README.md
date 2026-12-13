# Atto Runtime Observability

Rust workspace for runtime instrumentation contracts and platform-specific observability adapters. Follow [organization governance](https://github.com/atto-lang/.github/blob/main/AGENTS.md), [atto-spec](https://github.com/atto-lang/atto-spec), and [atto-platform-conformance](https://github.com/atto-lang/atto-platform-conformance).

## Workspace

- [observability-core](crates/observability-core): Bounded runtime event recording; no blocking or dynamic allocation on the producer path.
- [observability-abi](crates/observability-abi): Candidate portable event vocabulary and encoding; normative contract remains in atto-spec.
- [observability-ebpf](crates/observability-ebpf): Optional Linux eBPF integration boundary; no loader, probes, privileged actions or live collection implemented.
- [observability-perf](crates/observability-perf): Optional Linux performance counter integration boundary; no live sampling implemented.
- [observability-usdt](crates/observability-usdt): Static runtime probe interface boundary; no probe attachment implemented.
- [observability-symbolizer](crates/observability-symbolizer): Build identity and source mapping boundary; no live symbolization implemented.
- [observability-collector](crates/observability-collector): Bounded aggregation of authorized application-generated events; no live ingestion implemented.
- [observability-otlp](crates/observability-otlp): Integration boundary for atto-otel; no transport or exporter implemented.
- [observability-sampling](crates/observability-sampling): Explicit sampling policy; no live sampler implemented.
- [observability-policy](crates/observability-policy): Authorization, capability and resource budget contracts; no operating-system authorization enforcement implemented.
- [observability-cli](crates/observability-cli): Reserved Rust CLI component; argument parsing must use flags-2-env before a CLI is exposed.

The Linux eBPF integration boundary belongs here; Atto-to-eBPF compilation remains in atto-source.llvm. Analysis belongs in atto-profiler.rs and atto-tracer.rs; OpenTelemetry semantics and transport integration are coordinated with atto-otel. Adapter and formal-method directories document future work, not readiness.

## Initial validation

Run `cargo test --workspace --offline --locked` and `cargo check --workspace --offline --locked --all-targets`. The seed contains dependency-free synthetic event and buffer tests. It does not install a CLI, collect live data, attach probes, or demonstrate compiler/runtime parity. All live, kernel and backend qualification is NOT_EXECUTED. No privileged collection is enabled by default.

## Invariants

AOT-compatible metadata, explicit capabilities, bounded resources, no producer blocking or heap allocation in the reference recorder, explicit loss accounting, no payloads or raw addresses in the candidate event format. No claims of process-wide zero GC, thread safety, real-time guarantees or tenant isolation from these examples.
