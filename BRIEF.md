# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- dont-b95h — Implement Hegel property tests (status: open; priority: 1; age: 29d; blocked by: dont-prqg)
- dont-gwx9 — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 20d)
- dont-gwx9.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 20d)
- dont-gwx9.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 20d; blocked by: dont-gwx9.1)
- dont-gwx9.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 20d; blocked by: dont-gwx9.5)
- dont-gwx9.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 20d; blocked by: dont-gwx9.6)
- dont-k55o — P1: Upgrade value proposition to falsifiable VP in README, AGENTS.md, openspec (status: in_progress; priority: 1; age: 18d)
- dont-mpr7 — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 29d)
- dont-pnx — Implement Core MCP Server Mode (status: open; priority: 1; age: 221d)
- dont-prqg — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 29d)
- dont-0u0 — Implement dont prime session-start orientation (status: open; priority: 2; age: 224d)
- dont-0x6t — adoption: genesis provenance footer + ManagedBlockDrift drift lint (status: open; priority: 2; age: 75d)
- dont-137 — Implement dont import obo adapter (status: open; priority: 2; age: 224d; blocked by: dont-3ul)
- dont-1hc — Implement dont import linkml adapter (status: open; priority: 2; age: 224d; blocked by: dont-3ul)
- dont-2nu — Implement dont import ttl adapter (status: open; priority: 2; age: 224d; blocked by: dont-3ul)
(65 more omitted)

## Blocked / waiting

- dont-b95h — Implement Hegel property tests (status: open; priority: 1; age: 29d; blocked by: dont-prqg)
- dont-gwx9.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 20d; blocked by: dont-gwx9.1)
- dont-gwx9.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 20d; blocked by: dont-gwx9.5)
- dont-gwx9.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 20d; blocked by: dont-gwx9.6)
- dont-137 — Implement dont import obo adapter (status: open; priority: 2; age: 224d; blocked by: dont-3ul)
(11 more omitted)

## Next / ready

- dont-gwx9 — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 20d)
- dont-gwx9.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 20d)
- dont-mpr7 — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 29d)
- dont-pnx — Implement Core MCP Server Mode (status: open; priority: 1; age: 221d)
- dont-prqg — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 29d)
(55 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- 9282af884f596a705aaec68178669c2a93a1e185 deps: relock ddl 0.14.3 - npm bin wrapper exec-stub fix (DULCE-DE-LECHE v0.14.3) (2026-12-15T15:23:39Z)
- 0cd27401bf526235e2d6e9d9f2a93c8e718d8f87 ci: drop stale rust-cache ddl that shadows the bootstrapped 0.14.2 (DDL-5f0m) (2026-12-15T14:38:37Z)
- 5f46c137208b264f5d7f1786434cad3d922c1c98 chore: declare the tool environment and convert CI to the lock (DDL-5f0m) (2026-12-15T14:34:20Z)
- d8b1ae5f3c9c9b220c836a67fd811d6356806447 lint: exclude .beads generated export from typos (dont-67jk) — machine IDs ('dont-39ot') are not prose and block every dep bump (2026-12-03T21:56:01Z)
- 7d435d04710fc77299092fbe1572b154734f491f deps: genesis-vibes 0.17 — NotApplicable arm in doctor dashboard bridge (lint hook false-positives on .beads/issues.jsonl machine IDs — filed dont-lint-exclude follow-up) (2026-12-03T21:43:41Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 4 commits in the 14-day window link no tracker id or open work-item path: 0cd27401bf526235e2d6e9d9f2a93c8e718d8f87 (ci: drop stale rust-cache ddl that shadows the bootstrapped 0.14.2 (DDL-5f0m)); 5f46c137208b264f5d7f1786434cad3d922c1c98 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); 90f892ce3cf92e60d9ad260a393e3dc171fef39c (adoption: ddl 0.12.0 init --gates — armed pre-commit gates, canonical beads-semantics block, ticket-schema validation, status record + brief renders (DDL-44k)); 9282af884f596a705aaec68178669c2a93a1e185 (deps: relock ddl 0.14.3 - npm bin wrapper exec-stub fix (DULCE-DE-LECHE v0.14.3))
- signal: orphan commits — 4 commits in the 14-day window link no tracker id or open work-item path: 0cd27401bf526235e2d6e9d9f2a93c8e718d8f87 (ci: drop stale rust-cache ddl that shadows the bootstrapped 0.14.2 (DDL-5f0m)); 5f46c137208b264f5d7f1786434cad3d922c1c98 (chore: declare the tool environment and convert CI to the lock (DDL-5f0m)); 90f892ce3cf92e60d9ad260a393e3dc171fef39c (adoption: ddl 0.12.0 init --gates — armed pre-commit gates, canonical beads-semantics block, ticket-schema validation, status record + brief renders (DDL-44k)); 9282af884f596a705aaec68178669c2a93a1e185 (deps: relock ddl 0.14.3 - npm bin wrapper exec-stub fix (DULCE-DE-LECHE v0.14.3))

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-12-15T17:04:06Z | fresh | none |
| git | present | 2026-12-15T15:23:39Z | fresh | none |
| openspec | present | 2026-11-18T15:04:33Z | stale | none |
| whisper | present | 2026-10-14T21:18:30Z | stale | none |
| curation | present | 2026-11-18T21:12:08Z | stale | none |

Curation: updated_at 2026-11-18T21:12:08Z; confirmed_at none.

Freshness: generated_at 2026-12-15T17:05:19Z; per-source observed_at and staleness are listed above.
