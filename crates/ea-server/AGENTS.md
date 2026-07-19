# ea-server Guidance
**Author:** gilvex
**Scope:** Axum-based synchronization hosting server.
- Build Axum routers, extractors, middleware, handlers, and explicit server state.
- Keep handlers thin and deterministic at the transport boundary.
- Public APIs expose router construction with injected service dependencies.
- Use only `ea-proto` types for synchronization requests, responses, events, and protocol errors.
- Delegate all domain, storage, and index logic through owning crate APIs.
- Map typed failures consistently without exposing sensitive implementation details.
- Enforce explicit request limits, backpressure, cancellation, and graceful shutdown.
- Test routers through Axum/Tower services, including sync flows, limits, and failure mapping.
- Forbidden: defining or duplicating protocol message types outside `ea-proto`.
- Forbidden: embedding patch algebra, conflict policy, storage mechanics, or index algorithms.
- Forbidden: CLI/TUI presentation logic, hidden global state, or panics in handlers.
