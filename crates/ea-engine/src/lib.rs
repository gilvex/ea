//! Pure Pijul-style patch algebra for explicit repository states.
//!
//! This crate is the infrastructure-free domain boundary for patches as
//! morphisms, including their deterministic application, composition,
//! commutation, and explicit conflict detection. It performs no filesystem,
//! network, environment, process, clock, or runtime work; storage,
//! presentation, transport, and server concerns remain outside this crate.
