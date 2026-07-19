# ea-tui Guidance
**Author:** gilvex
**Scope:** interactive terminal presentation only.
- Model UI state, events, updates, views, focus, and keyboard interaction explicitly.
- Public APIs expose testable state transitions, commands, and rendering boundaries.
- Delegate algebra, persistence, and status logic to engine, store, and index APIs.
- Keep rendering deterministic from state and terminal dimensions.
- Display conflicts and failures without inventing domain resolution policy.
- Test navigation, event handling, rendering, small terminals, and delegated actions.
- Forbidden: patch algebra, storage mechanics, index computation, or workflow policy.
- Forbidden: direct access to sled, packfiles, blobs, or workspace internals.
- Forbidden: blocking domain work in input or rendering loops.
- Forbidden: CLI parsing, Axum handlers, protocol definitions, or panics on user input.
