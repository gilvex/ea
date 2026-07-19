//! Sled-backed workspace state and status indexing.
//!
//! This crate owns derived, rebuildable workspace state, including branch and
//! channel pointers and working-copy status. It delegates patch algebra to
//! `ea-engine` and blob and packfile storage to `ea-store`; presentation,
//! command parsing, HTTP, and network concerns belong to other crates.
