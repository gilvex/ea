# ea-index Guidance
**Author:** gilvex
**Scope:** sled-backed workspace state and status indexing.
- Use sled as the embedded KV store with explicit schema versions.
- Maintain branch and channel pointers as typed, validated workspace state.
- Compute working-copy status incrementally from bounded updates.
- Public APIs expose pointer updates, status updates, lookups, snapshots, and recovery.
- Treat engine and store data as authoritative; index data remains derived and rebuildable.
- Return typed database, schema, consistency, migration, and decoding errors.
- Test reopen behavior, migrations, stale entries, pointer changes, and incremental status.
- Forbidden: constructing, loading, scanning, or traversing a full DAG to compute status.
- Forbidden: owning blobs, packfiles, patch algebra, or conflict semantics.
- Forbidden: command parsing, terminal rendering, HTTP, or network responsibilities.
