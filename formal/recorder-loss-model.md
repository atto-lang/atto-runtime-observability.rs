# Finite sequential model evidence

Independent abstract model executed in the current agent session: capacities 0..3, eight operations, each operation clear or one of two distinct record inputs. Artificial loss-counter maximum 3 allows exploration of saturation. Compared retained prefix and loss count against an independent unbounded list/count oracle.

26,244 histories; 209,952 transitions; 839,808 invariant assertions passed. Negative controls: overwrite-oldest (38,556 differing transitions), reset losses on clear (58,984), premature saturation at exact maximum (20,544). Counts are differences, not unique histories. This model is not an execution of the Rust implementation.

The Rust implementation now has a corresponding exhaustive test over capacities 0..3 and eight operations, plus a real-u64 boundary regression. Rust execution pending. No claim of unbounded proof, concurrent linearizability, kernel support or actual guest parity.
