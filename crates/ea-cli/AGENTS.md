# ea-cli Guidance
**Author:** gilvex
**Scope:** command-line presentation only.
- Parse user input into typed requests and render results for humans or scripts.
- Public APIs expose command definitions and runners with injected dependencies.
- Delegate algebra, persistence, and status logic to engine, store, and index APIs.
- Keep output formats, error messages, and exit codes deterministic and testable.
- Translate typed failures without replacing their owning crate's policy.
- Test parsing, rendering, output modes, exit codes, and delegation boundaries.
- Forbidden: patch algebra, conflict detection, storage mechanics, or status computation.
- Forbidden: direct access to sled, packfiles, blobs, or workspace internals.
- Forbidden: duplicating validation or business rules owned by engine, store, or index.
- Forbidden: TUI state, Axum handlers, protocol definitions, or panics on user input.
