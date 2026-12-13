# Three-producer publication reference extension

Executed finite SC state exploration in connector JS over capacities 0..3 and three independent producers. 2144 states, 4548 transitions, 9016 invariant assertions, 55 quiescent terminal states, 96 undersized output cases. Reservation uniqueness, capacity, untorn publication, exact correspondence to accepted producer identities, and untouched output on insufficient capacity are checked. 672 stale-reservation and 42 partial-output counterfactual opportunities are counted, not executed mutation violations. The earlier publication SC model contains executed mutants.

Corresponding real Rust scoped-thread stress regression adds three producers, four capacities, and 16 repetitions. Rust test execution and weak-memory proof remain NOT_EXECUTED. This model is not Loom/Kani, a timing bound, or a concurrent drain implementation.
