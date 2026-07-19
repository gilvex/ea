# ea-proto Guidance
**Author:** gilvex
**Scope:** transport-agnostic synchronization message types.
- Define data-only sync requests, responses, events, identifiers, and error payloads.
- Keep messages independent of HTTP, sockets, framing, and connection lifecycle.
- Public APIs expose stable message types with explicit compatibility and version markers.
- Make ordering, optionality, limits, and evolution behavior explicit.
- Represent protocol failures as serializable data without transport status codes.
- Test serialization round trips, compatibility fixtures, and unknown variants or fields.
- Forbidden: Axum, HTTP, sockets, async runtimes, retries, or network I/O.
- Forbidden: patch algebra, persistence, indexing, authorization, or presentation policy.
- Forbidden: handlers, service orchestration, or connection state.
- Forbidden: exposing engine, store, or index internal representations directly.
