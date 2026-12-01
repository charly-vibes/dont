# Project status brief

## Purpose / current state

none

## Focus

none

## In flight

- dont-b95h — Implement Hegel property tests (status: open; priority: 1; age: 15d; blocked by: dont-prqg)
- dont-gwx9 — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 6d)
- dont-gwx9.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 6d)
- dont-gwx9.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 6d; blocked by: dont-gwx9.1)
- dont-gwx9.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 6d; blocked by: dont-gwx9.5)
- dont-gwx9.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 6d; blocked by: dont-gwx9.6)
- dont-k55o — P1: Upgrade value proposition to falsifiable VP in README, AGENTS.md, openspec (status: in_progress; priority: 1; age: 4d)
- dont-mpr7 — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 15d)
- dont-pnx — Implement Core MCP Server Mode (status: open; priority: 1; age: 207d)
- dont-prqg — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 15d)
- dont-0u0 — Implement dont prime session-start orientation (status: open; priority: 2; age: 210d)
- dont-0x6t — adoption: genesis provenance footer + ManagedBlockDrift drift lint (status: open; priority: 2; age: 61d)
- dont-137 — Implement dont import obo adapter (status: open; priority: 2; age: 210d; blocked by: dont-3ul)
- dont-1hc — Implement dont import linkml adapter (status: open; priority: 2; age: 210d; blocked by: dont-3ul)
- dont-2nu — Implement dont import ttl adapter (status: open; priority: 2; age: 210d; blocked by: dont-3ul)
(64 more omitted)

## Blocked / waiting

- dont-b95h — Implement Hegel property tests (status: open; priority: 1; age: 15d; blocked by: dont-prqg)
- dont-gwx9.5 — kaya record gates: hooks, CI parity, record-lag (status: open; priority: 1; age: 6d; blocked by: dont-gwx9.1)
- dont-gwx9.6 — kaya publication: generated dossier in docs + link check (status: open; priority: 1; age: 6d; blocked by: dont-gwx9.5)
- dont-gwx9.7 — kaya SSOT cutover: versions.ddl.toml pin + duplicate-doc retirement (status: open; priority: 1; age: 6d; blocked by: dont-gwx9.6)
- dont-137 — Implement dont import obo adapter (status: open; priority: 2; age: 210d; blocked by: dont-3ul)
(11 more omitted)

## Next / ready

- dont-gwx9 — Adopt kaya: research record as the single source of truth (status: open; priority: 1; age: 6d)
- dont-gwx9.1 — Bootstrap kaya record: inventory, seed, capture recipe, kaya check green locally (status: open; priority: 1; age: 6d)
- dont-mpr7 — docs: apply README front-door standard v0.4 (§5.1) (status: open; priority: 1; age: 15d)
- dont-pnx — Implement Core MCP Server Mode (status: open; priority: 1; age: 207d)
- dont-prqg — Research: Hegel property-based testing plan (antithesis-research) (status: open; priority: 1; age: 15d)
(54 more omitted)

## Parked

none

### Needs re-triage

none

## Recent

- 3eb75f500d112b15e8408df58f7724cbbd66f91b feat(release): attach wild contract bundle to releases (bd wild-0tk) (2026-11-27T22:27:21Z)
- 5a08d77fbd3b296693aa8e5e18935a1a0b4c8749 refactor(envelope): delete envelope fork, use genesis::envelope 0.14 with caller-supplied versions (genesis-la4) (2026-11-27T15:21:20Z)
- 1f8f24c0fd08d9393bbb83ef0ede3f362e5b09da fix(lint): exclude generated brief files from typos (2026-11-25T18:12:56Z)
- ca2ccd7979437f6004e90b082e22048b16706766 beads: file kaya-adoption epic + 4-child chain (dont-gwx9) (2026-11-25T17:15:42Z)
- a71ce96a95ca2b3f76b7219a7f11b4b2e6a9390e chore: dogfood podras — managed block, curation scaffold, committed brief (2026-11-18T21:12:08Z)
(195 more omitted)

## Health + confidence

Health: **amber** — basis: signals — owner: none — reason: orphan_commits: 12 commits in the 14-day window link no tracker id or open work-item path: 1f8f24c0fd08d9393bbb83ef0ede3f362e5b09da (fix(lint): exclude generated brief files from typos); 3eb75f500d112b15e8408df58f7724cbbd66f91b (feat(release): attach wild contract bundle to releases (bd wild-0tk)); 4a7ef7f1c6b49225c9e9a14cfb7815465ed604eb (ci: install the pinned testaruda that 'just test' runs); 5a08d77fbd3b296693aa8e5e18935a1a0b4c8749 (refactor(envelope): delete envelope fork, use genesis::envelope 0.14 with caller-supplied versions (genesis-la4)); 6450ac0fe39d45ce68a2e279eefe4e38e4cc3c59 (test: always init the testaruda store before exec); 68618ed1b3c3b9bf932994141cff25d566ddb4df (chore(openspec): make change deltas plain; migrate project.md; pin 2.1.0); 83f4156b0e7cc5f2b60b531724d8215a8508591c (beads: file the end-of-file-fixer ARG_MAX defect); a177892bcddefd2c8c1d2c0f79d489cc65583cdd (chore(gates): record the gate commands in .ddl/config.toml); a71ce96a95ca2b3f76b7219a7f11b4b2e6a9390e (chore: dogfood podras — managed block, curation scaffold, committed brief); a769d642826d4d230edc1ff87c27c89052a7104e (chore(openspec): adopt the 2.1 artifact layout); ac4a0a0c0e4295e6e8c18411309e8b6508263142 (chore(gates): render the managed gate blocks from .ddl/config.toml); df1ce2cb5a026350354e648503c6db295d2679b2 (test(testaruda): stop routing .py at a pytest adapter with no suite); spec_change_without_bead: openspec changes link no tracker id: `add-eval-readiness` changed 13 days ago, `add-log-sync` changed 13 days ago, `add-managed-agent-skills` changed 13 days ago, `add-mdbook-docs-site` changed 13 days ago, `add-wasm-claims-query` changed 13 days ago
- signal: orphan commits — 12 commits in the 14-day window link no tracker id or open work-item path: 1f8f24c0fd08d9393bbb83ef0ede3f362e5b09da (fix(lint): exclude generated brief files from typos); 3eb75f500d112b15e8408df58f7724cbbd66f91b (feat(release): attach wild contract bundle to releases (bd wild-0tk)); 4a7ef7f1c6b49225c9e9a14cfb7815465ed604eb (ci: install the pinned testaruda that 'just test' runs); 5a08d77fbd3b296693aa8e5e18935a1a0b4c8749 (refactor(envelope): delete envelope fork, use genesis::envelope 0.14 with caller-supplied versions (genesis-la4)); 6450ac0fe39d45ce68a2e279eefe4e38e4cc3c59 (test: always init the testaruda store before exec); 68618ed1b3c3b9bf932994141cff25d566ddb4df (chore(openspec): make change deltas plain; migrate project.md; pin 2.1.0); 83f4156b0e7cc5f2b60b531724d8215a8508591c (beads: file the end-of-file-fixer ARG_MAX defect); a177892bcddefd2c8c1d2c0f79d489cc65583cdd (chore(gates): record the gate commands in .ddl/config.toml); a71ce96a95ca2b3f76b7219a7f11b4b2e6a9390e (chore: dogfood podras — managed block, curation scaffold, committed brief); a769d642826d4d230edc1ff87c27c89052a7104e (chore(openspec): adopt the 2.1 artifact layout); ac4a0a0c0e4295e6e8c18411309e8b6508263142 (chore(gates): render the managed gate blocks from .ddl/config.toml); df1ce2cb5a026350354e648503c6db295d2679b2 (test(testaruda): stop routing .py at a pytest adapter with no suite)
- signal: spec change without bead — openspec changes link no tracker id: `add-eval-readiness` changed 13 days ago, `add-log-sync` changed 13 days ago, `add-managed-agent-skills` changed 13 days ago, `add-mdbook-docs-site` changed 13 days ago, `add-wasm-claims-query` changed 13 days ago

## Sources & freshness

| source | status | observed_at | staleness | detail |
| --- | --- | --- | --- | --- |
| beads | present | 2026-11-27T13:48:10Z | fresh | none |
| git | present | 2026-11-27T22:27:21Z | fresh | none |
| openspec | present | 2026-11-18T14:53:50Z | fresh | none |
| whisper | present | 2026-10-14T21:18:30Z | stale | none |
| curation | present | 2026-11-18T21:12:08Z | fresh | none |

Curation: updated_at 2026-11-18T21:12:08Z; confirmed_at none.

Freshness: generated_at 2026-12-01T21:58:09Z; per-source observed_at and staleness are listed above.
