//! `dont` — epistemic claim-tracking library.
//!
//! This crate provides the core data model, persistence layer, and workflow
//! primitives for the `dont` CLI. The public modules can also be consumed
//! directly as a library when embedding claim-tracking in other tooling.
//!
//! # Architecture
//!
//! | Module | Responsibility |
//! |---|---|
//! | [`model`] | Claim/term lifecycle state-machine and transition functions |
//! | [`envelope`] | Structured JSON output envelope wrapping all command results |
//! | [`store`] | CozoDB-backed persistence for claims, terms, and events |
//! | [`project`] | Project directory layout, config loading, and `init` / `open` |
//! | [`config`] | Deserialised `.dont/config.toml` types and validation |
//! | [`managed_block`] | Read/write helpers for the managed `DONT` block in docs |
//! | [`fs_util`] | Filesystem utilities (restricted-mode file writes) |
//! | [`linkml`] | LinkML schema import adapter |
//! | [`rules`] | Pluggable lint-rule evaluation engine |
//!
//! # Quick example
//!
//! ```rust,no_run
//! use dont::model::{Status, EntityId};
//!
//! // Parse a user-supplied identifier and inspect its variant.
//! let id = EntityId::parse("term:dont:Claim");
//! assert!(matches!(id, EntityId::Term(_)));
//! assert_eq!(id.as_str(), "term:dont:Claim");
//! ```

/// CLI version of this crate, injected at compile time from `Cargo.toml`.
///
/// Lives at the crate root (the caller) per the genesis v0.6.0 envelope
/// contract: `cli_version` is caller-supplied, not injected by the envelope
/// module (genesis-5gf).
pub const CLI_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Configuration types for `.dont/config.toml`.
///
/// [`Config`](config::Config) is the root deserialisation target and
/// implements [`genesis::config::ConfigFile`]. Read/parse are delegated to
/// genesis; call [`Config::validate_fields`](config::Config::validate_fields)
/// after loading to surface invalid field values before any command logic
/// runs.
pub mod config;

/// Structured JSON output envelope used by every `dont` command.
///
/// All command results are wrapped in an [`Envelope`](envelope::Envelope)
/// that carries `ok`, `envelope_kind`, `data`, `warnings`, and `meta`
/// fields so callers can handle success and error uniformly.
pub mod envelope;

/// Static agent guide served by `dont agents-doc`.
///
/// The guide is version-matched: `ddl agents sync` captures it per dont
/// version and copies the `<!-- always -->` section verbatim into the root
/// agent block.
pub mod agents_doc;

/// Low-level filesystem helpers.
///
/// Currently exposes [`write_restricted`](fs_util::write_restricted), which
/// creates or truncates a file with 0o600 permissions on Unix.
pub mod fs_util;

/// LinkML schema import adapter.
///
/// Parses a LinkML YAML schema and converts it into `dont` terms via
/// [`import_schema`](linkml::import_schema).
pub mod linkml;

/// Managed-block helpers for agent documentation files.
///
/// Provides functions to read, compare, and update the
/// `<!-- DONT:START --> … <!-- DONT:END -->` block that `dont` injects into
/// `AGENTS.md` / `CLAUDE.md` and similar documents.
pub mod managed_block;

/// Core data model: entity statuses and lifecycle transitions.
///
/// [`Status`](model::Status) enumerates the five claim/term states.
/// Each free function (`trust`, `flag`, `ignore`, `undoubt`, `lock`,
/// `reopen`) encodes one legal transition and returns a
/// [`TransitionError`](model::TransitionError) for any illegal move.
pub mod model;

/// Project directory layout, `init`, and `open`.
///
/// [`Project::open`](project::Project::open) locates `.dont/` by walking up
/// from the current directory. [`Project::init`](project::Project::init)
/// creates a new project with a minimal `config.toml`, seed vocabulary, and
/// managed documentation.
pub mod project;

/// Pluggable lint-rule evaluation engine.
///
/// Rules inspect claims and terms and emit [`Warning`](envelope::Warning)
/// values that are attached to command envelopes.
pub mod rules;

/// Structured rejection event emission for cross-tool drift signals.
///
/// When `DONT_EMIT_EVENTS=1`, `dont doctor` writes a JSON event file to
/// `.dont/events/` for each rule that fires. Downstream tools (e.g.,
/// `espectacular`) read these files to detect spec drift.
pub mod events;

/// First-party managed skill pack templates and content hashing.
///
/// [`generate_pack`](skill_pack::generate_pack) renders all files for a named
/// pack. [`pack_content_hash`](skill_pack::pack_content_hash) and
/// [`disk_content_hash`](skill_pack::disk_content_hash) compute the SHA-256
/// fingerprint used for staleness detection by `dont doctor`.
pub mod skill_pack;

/// Genesis `DoctorCheck` implementations.
pub mod doctor_checks;

/// CozoDB-backed persistence layer.
///
/// [`Store`](store::Store) is the single entry point for all database
/// operations: reading and writing claims, terms, atoms, hypotheses, and
/// events. [`StoreError`](store::StoreError) covers all failure modes.
pub mod store;
