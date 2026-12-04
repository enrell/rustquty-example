//! Example library used to demonstrate rustquty quality gates in CI.
//!
//! This crate intentionally stays small and dependency-free so the rustquty
//! workflow runs quickly. It is not meant to be published or reused.

pub mod access;
pub mod classify;
pub mod stats;
pub mod words;
