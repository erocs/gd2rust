//! Exhaustive unit tests for `shared` types.
//!
//! Each sub-module targets one public type. Tests are written against the API
//! specification in `docs/api/shared-types.md` and are expected to fail to
//! compile until the implementation exists (TDD / spec-first workflow).
//!
//! Sub-modules live in individual files under `tests/`:
//!   - `span_tests.rs`
//!   - `spanned_tests.rs`
//!   - `diagnostic_level_tests.rs`
//!   - `diagnostic_tests.rs`
//!   - `diagnostic_bag_tests.rs`
//!   - `inferred_type_tests.rs`
//!   - `type_env_tests.rs`
//!   - `type_env_builder_tests.rs`
//!   - `test_utils_tests.rs`

use std::path::PathBuf;
use super::*;
use super::test_utils::*;

mod span_tests;
mod spanned_tests;
mod diagnostic_level_tests;
mod diagnostic_tests;
mod diagnostic_bag_tests;
mod inferred_type_tests;
mod type_env_tests;
mod type_env_builder_tests;
mod test_utils_tests;
