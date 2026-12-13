# Candidate contracts

The authoritative language semantics remain in atto-spec. The initial Rust Event struct is not a C ABI or wire format. Versioning, fixed-width encoding, actor and generation identity, monotonic clock domains, loss accounting, resource bounds, and tenant-safe authorization must be agreed before any deployed ABI. No payloads or raw pointers by default.
