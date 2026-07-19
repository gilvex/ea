# ea-engine Guidance
**Author:** gilvex
**Scope:** pure Pijul-style patch algebra and its tests.
- Model patches as morphisms over explicit repository states.
- Define deterministic application, composition, commutation, and conflict detection.
- Represent detected conflicts as explicit data without hidden resolution policy.
- Public APIs expose infrastructure-free algebraic types, operations, and invariants.
- Return typed errors implemented with `thiserror`.
- Test algebraic laws, deterministic results, commutation, and conflict cases.
- Forbidden: all filesystem, environment, process, clock, and network I/O.
- Forbidden: importing `std::fs` or any async runtime.
- Forbidden: `panic!`, `unwrap`, `expect`, unreachable assumptions, or mutable globals.
- Forbidden: storage layouts, sled state, presentation, protocol, or server concerns.
