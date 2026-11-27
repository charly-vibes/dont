//! Thin dont façade over `genesis::envelope` 0.14.
//!
//! The former full fork of the envelope module is gone: shared types
//! (`Meta`, `Warning`, `ErrorResult`, …) and author tracking are re-exported
//! from `genesis::envelope`, and the envelope protocol version is passed
//! explicitly at construction (genesis-la4 — genesis no longer hardcodes an
//! `ENVELOPE_VERSION` for downstream tools).
//!
//! ## Contract (envelope_version 0.2)
//!
//! The JSON envelope shape is: `ok`, `envelope_version`, `cli_version`,
//! `envelope_kind`, `data`, `warnings`, `hints`, `ephemeral`, `meta`.
//! `envelope_version` must be `"0.2"` for backward compatibility with
//! consumers that depend on the dont envelope shape.

pub use genesis::envelope::{
    EnvelopeKind as GenesisEnvelopeKind, ErrorResult, HintEntry, Meta, RemediationEntry,
    UnmetClause, Warning, current_author, set_author,
};

use serde::{Deserialize, Serialize};

/// Envelope protocol version — dont maintains "0.2" for backward compatibility.
///
/// Passed explicitly to every [`Envelope`] constructor; never derived from
/// genesis's own version.
pub const ENVELOPE_VERSION: &str = "0.2";

/// Discriminator for the kind of data carried in the envelope.
///
/// dont-specific variants preserved for byte-identical public output with the
/// pre-0.14 command surface (genesis generalized these to generic kinds).
/// Use [`EnvelopeKind::genesis`] when a genesis generic kind is needed; the
/// serialized form of this enum remains the canonical dont wire values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnvelopeKind {
    Claim,
    Claims,
    Term,
    TermList,
    All,
    Events,
    Rule,
    RuleList,
    RuleResult,
    EvidenceCheck,
    Prime,
    Why,
    Doctor,
    Version,
    Empty,
    Error,
    #[serde(rename = "dont-explain")]
    DontExplain,
    #[serde(rename = "dont-completions")]
    DontCompletions,
    Stats,
    EvalExport,
    Check,
}

impl EnvelopeKind {
    /// Map onto genesis's generic [`GenesisEnvelopeKind`] for interop with
    /// genesis-side tooling that speaks only generic kinds.
    pub fn genesis(self) -> GenesisEnvelopeKind {
        match self {
            Self::Doctor => GenesisEnvelopeKind::Doctor,
            Self::Version => GenesisEnvelopeKind::Version,
            Self::Stats => GenesisEnvelopeKind::Stats,
            Self::Error => GenesisEnvelopeKind::Error,
            Self::Empty => GenesisEnvelopeKind::Empty,
            Self::Check | Self::EvidenceCheck => GenesisEnvelopeKind::Check,
            Self::Claims
            | Self::TermList
            | Self::Events
            | Self::RuleList
            | Self::EvalExport
            | Self::All => GenesisEnvelopeKind::List,
            Self::Claim
            | Self::Term
            | Self::Rule
            | Self::RuleResult
            | Self::Prime
            | Self::Why
            | Self::DontExplain
            | Self::DontCompletions => GenesisEnvelopeKind::Ok,
        }
    }
}

/// The universal CLI output envelope.
///
/// Uses dont's own `envelope_version` ("0.2") and `cli_version`, both stamped
/// explicitly at construction; all shared field types come from
/// `genesis::envelope`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Envelope<T: Serialize> {
    pub ok: bool,
    pub envelope_version: String,
    pub cli_version: String,
    pub envelope_kind: EnvelopeKind,
    pub data: T,
    pub warnings: Vec<Warning>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hints: Option<Vec<HintEntry>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ephemeral: Option<bool>,
    pub meta: Meta,
}

impl<T: Serialize> Envelope<T> {
    pub fn success(
        cli_version: &str,
        kind: EnvelopeKind,
        data: T,
        warnings: Vec<Warning>,
        hints: Vec<HintEntry>,
    ) -> Self {
        Self::success_with_tx(cli_version, kind, data, warnings, hints, None)
    }

    pub fn success_with_tx(
        cli_version: &str,
        kind: EnvelopeKind,
        data: T,
        warnings: Vec<Warning>,
        hints: Vec<HintEntry>,
        tx: Option<u64>,
    ) -> Self {
        Self {
            ok: true,
            envelope_version: ENVELOPE_VERSION.to_string(),
            cli_version: cli_version.to_string(),
            envelope_kind: kind,
            data,
            warnings,
            hints: Some(hints),
            ephemeral: None,
            meta: Meta {
                duration_ms: 0,
                tx,
                request_id: None,
                author: current_author(),
            },
        }
    }
}

impl Envelope<ErrorResult> {
    pub fn error(cli_version: &str, err: ErrorResult, warnings: Vec<Warning>) -> Self {
        Self {
            ok: false,
            envelope_version: ENVELOPE_VERSION.to_string(),
            cli_version: cli_version.to_string(),
            envelope_kind: EnvelopeKind::Error,
            data: err,
            warnings,
            hints: None,
            ephemeral: None,
            meta: Meta {
                duration_ms: 0,
                tx: None,
                request_id: None,
                author: current_author(),
            },
        }
    }
}
