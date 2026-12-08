//! Mutation run 6: the boundary branches of the shared test catalog (`tests/common/mod.rs`)
//! and the catalog length of `capi/src/catalog.rs`. The tests are in the `#[cfg(test)]`
//! module of `capi/src/catalog.rs`, the only module that loads the shared catalog there.
//!
//! Without the feature `catalog` the library does not compile `capi/src/catalog.rs`, so this
//! test crate compiles it, and a default-feature mutation run reaches it. With the feature
//! on, the library exports the same symbols and runs the same tests as unit tests, so this
//! crate is empty.
#[cfg(not(feature = "catalog"))]
#[path = "../src/catalog.rs"]
pub mod catalog_source;
