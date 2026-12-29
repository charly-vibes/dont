# Project Context

## Purpose

**dont** will enable developers running autonomous LLM agents to keep
ungrounded claims out of their merged record by cutting the share of claims
merged in unverified or doubted status to 0% within 30 days of wiring
`dont check` into CI, as measured by `dont list` claim statuses at merge
time, compared to the pre-`dont` baseline in which 100% of agent claims
entered the record unverified.

**Kill criteria:** **Test** (dont maintainer, per `bd`) reviews this on
**2027-01-27**: if the share of claims merged in unverified or doubted status
is still above 0% after any project has run `dont check` in CI for a full 30
days, the value proposition is falsified — simplify the grounding discipline
per the existing 30-day retrospective rule or retire `dont`.

dont is an epistemic forcing-function CLI for LLM harnesses: it forces
autonomous agents to ground claims before asserting them, enforced as a hard
gate in its own and other tools' CI. Canonical domain definitions live in
`openspec/specs/dont-glossary/spec.md`; capability specs decompose the CLI by
boundary (verbs, lifecycle, data model, envelopes, imports, integration).
