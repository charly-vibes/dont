//! Purpose: the version-matched agent guide served by `dont agents-doc`.
//!
//! Responsibilities:
//! - hold the guide text: a leading `trigger:` line, the grounded-claim
//!   workflow body, and exactly one `<!-- always -->` section carrying
//!   dont's session-start and assertion rules;
//! - stay static: ddl captures the guide per dont version, so it must not
//!   depend on repository state.
//!
//! Rationale: contract from docs/standardization.md (the agents-doc
//! contract) — print markdown to stdout and exit 0; ddl uses the trigger
//! line as the guide index entry and copies the always section verbatim
//! into the root agent block.

/// The full guide printed by `dont agents-doc`.
pub const GUIDE: &str = "\
trigger: when making design or correctness assertions during development — run `dont conclude` before asserting

# dont guide

dont is an epistemic forcing-function CLI: every design or correctness
claim an agent makes must land in the record in a grounded state, or the
pre-push gate (`dont check`) rejects the push.

## The grounded-claim workflow

- Run `dont prime --json` at session start; it is the machine-readable
  orientation payload (claims, terms, rule state).
- `dont conclude \"claim text\"` introduces a claim in `unverified` status.
  An unverified claim does not survive the gate — conclude and then ground it.
- `dont ground \"claim text\" --file <path> [--lines 10-18 | --anchor <name>]`
  introduces a claim already verified, with evidence attached in one step.
  Prefer `ground` when you have the evidence in hand; it skips the
  unverified intermediate state entirely.
- `dont flag <id> --evidence <uri>` (read: \"do not flag it as a concern\")
  verifies an existing claim with evidence — the correction path for claims
  already concluded.
- `dont trust <id> --reason \"...\"` (read: \"do not trust it\") registers
  doubt; `dont undoubt <id>` retracts it and returns the claim to
  `unverified`; `dont ignore <id>` sets it aside as out of scope.
- `dont check` exits 0 only when every claim is verified, locked, or
  ignored; wire it into a pre-push gate or CI or usage decays to zero.
- `dont list --status unverified` shows what still needs grounding.

## Rule claims

- When documenting a `dont` rule's behavior, fill the canonical
  `[INVOCATION]/[CONFIG]/[MODE]/[TRIGGER]/[GUARD]/[EVAL]/[BOUNDARY]`
  slot-marker template before running `dont conclude` — see the project
  AGENTS.md for the template and slot reference.
- Tag rule-describing claims with the `rule-claim-type` term via
  `--depends-on term:01KR4TNRGHVPRZQ1Z95GFZN4ZQ` (never the CURIE form,
  which triggers `unresolved-terms`).

<!-- always -->
- `dont prime --json` at session start; `dont conclude` before asserting design or correctness claims.
- Ground every claim (`dont ground` / `dont flag <id> --evidence`) before relying on it.
<!-- /always -->
";
