//! # halo2_proofs

// Vendored upstream code (backend/vendor/halo2-pse, pinned via `[patch]` in
// backend/Cargo.toml) — Cargo doesn't cap lints for path/patch sources like it
// does for git/registry deps, so our workspace's `-D warnings` clippy gate
// otherwise applies here too. `[lints]` in Cargo.toml can't win against a
// trailing `-D warnings` CLI flag (cargo clippy -- -D warnings), so allow
// broadly here instead; the deny attributes below (upstream's own choices)
// still take precedence since they're more specific.
#![allow(warnings)]
#![cfg_attr(docsrs, feature(doc_cfg))]
// The actual lints we want to disable.
#![allow(clippy::op_ref, clippy::many_single_char_names)]
#![deny(rustdoc::broken_intra_doc_links)]
#![deny(missing_debug_implementations)]
#![deny(missing_docs)]
#![deny(unsafe_code)]

pub mod arithmetic;
pub mod circuit;
pub use halo2curves;
mod multicore;
pub mod plonk;
pub mod poly;
pub mod transcript;

pub mod dev;
mod helpers;
pub use helpers::SerdeFormat;
