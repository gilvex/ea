# ea-store Guidance
**Author:** gilvex
**Scope:** durable append-only blob and packfile storage.
- Commit records through atomic batches in append-only packfiles.
- Address blobs by content hash and verify integrity at trust boundaries.
- Serve random-access byte ranges without loading whole blobs when a range is requested.
- Public APIs expose batch append, blob lookup, range reads, and durable identifiers.
- Return typed I/O, corruption, integrity, bounds, and recovery errors.
- Validate offsets, lengths, checksums, duplicate content, and interrupted writes.
- Test batch boundaries, range edges, recovery, corruption, and immutable history.
- Forbidden: mutating, truncating, overwriting, or reusing any existing blob or committed region.
- Forbidden: satisfying byte-range requests by unconditionally loading the whole blob.
- Forbidden: patch algebra, workspace status, presentation, or transport policy.
