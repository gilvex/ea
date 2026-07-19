# EA Repository Guidance
**Author:** gilvex
**Scope:** repository-wide; each nearer crate `AGENTS.md` adds mandatory local rules.
## Non-negotiable invariants
- `ea-engine`: pure Pijul-style patch algebra—patches are morphisms with commutation and conflict detection; zero filesystem/network I/O; no panics; use `thiserror`.
- `ea-store`: append-only batch packfiles, content-addressed blobs, random-access byte-range reads instead of whole loads, and no mutation of existing blobs.
- `ea-index`: sled KV workspace state, including branch/channel pointers and working-copy status; status must not traverse a full DAG.
- `ea-cli` and `ea-tui`: presentation only; all domain, storage, and status logic delegates to engine, store, and index.
- `ea-proto`: transport-agnostic sync message types with no transport implementation.
- `ea-server`: Axum hosting and sync transport, delegating domain work through crate APIs.
- Public APIs must preserve ownership boundaries, expose typed errors, and avoid leaking internal representations.
- Forbidden: duplicating another crate's responsibilities or bypassing its public API.
## Required pipeline
- Architect -> scoped Builder -> Tester -> Reviewer -> Documenter.
- Reviewer rejects every crate-boundary violation; documentation begins only after approval.
