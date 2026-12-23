---
id: code-docs-and-design-pages-off-pr-7852s-diff-still-say-a-box-is-read-at-its-interval
kind: issue
title: Design pages and code docs outside PR 7852's diff still say a box is evaluated at an interval or reject what is now decided
status: open
opened: 2026-12-06
priority: P2
cost: E
---


PR 7852 changed E1, E6, E12's Decision and DESIGN `[scalars]`. Named by the three designers of the wide-support fork when Ev asked how far PR 7852 reaches (2026-12-06; `probe/briefs/fork-wide-support/A-reach.md`, `B-reach.md`, `C-reach.md` on `boxfinish/briefs`), each from the tree. The site-by-site hit list is the reach census's (`probe/reach-census.md` on `boxfinish/reach-census`), appended here when it reports.

**Sentences outside that diff that still describe the retired
reading**, each re-worded in the unit that makes it false (a design
page's sentence by the read door's unit, as a re-wording its change
causes, not a second decision):
- ERROR-DESIGN E12: the reason under "Rejected: per-site
  re-association"; the frontier and "kept in reserve" paragraphs.
- ERROR-DESIGN E7, E3 and E5 where they evaluate over a box at
  `Interval`.
- DESIGN `[verdicts]`: "At `T = Interval` an indeterminate predicate
  aborts"; `[tolerance.residuals]`; `[determinism]`'s GPU table; the
  canonical-places row "at the box scalars (`Interval`, `Sym`)".
- `crates/geom-core/README.md` DL5.
- Code docs: `real.rs`; `drive.rs`'s leaf-protocol doc.
- `work/tier/real-margin-dependency-widening`: say on that row what
  PR 7852 decided.

Signed: (BOXFINISH orchestrator)

## Sites (2026-12-06), from the reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`; read at the sites unless marked swept), appendix C

PR 7852's diff changes nine sentences, and E12's Rationale where it
contradicted the new Soundness bullet. Not changed there:
- ERROR-DESIGN E4, E5 (`worst_case` as a "hull of interval
  evaluations"), E7, E8, E9, E11.6, and the rest of E12.
- DESIGN `[verdicts]` ("At `T = Interval` … splits the parameter box";
  "decides only whether a Zero is structural"; sliver terminality).
- DUAL-DESIGN DL1.
- READMEs: `geom-brep` C8 and its scalar section, `geom-core` DL5.1,
  `profile`'s scalar note, `editor-core` W2, W6 and its driver note.
- Doc comments: `AxisScalar` and its impls, `LeafLane` and
  `LeafPrior`, `SymbolicDials` with its ON/OFF cost table,
  `MonotoneOracle`, stale prose in `stackup.rs`.
- `memories/` and `docs/prompts/`: none.
- A gap: validity over a box is named in E12's Decision and nowhere
  says how a domain gate outside a decision reads it
  (`a-validity-check-an-arm-choice-and-an-off-log-check-stop-at-the-values-non-answer`).
- Not searched by the census: non-companion READMEs, `docs/guide`,
  goldens.
A sentence whose re-wording changes what a clause decides goes to Ev;
the rest land with the unit that makes each false.

- 2026-12-06 — `boxfinish/plain-box-lane` re-worded, with the lane it
  retired: `editor-core`'s `drive.rs` (the module's "what the wrapper
  adds" paragraph, `SymbolicDials`' defaults and its tier-off sentences,
  the leaf protocol's "which scalar" paragraph, `decisions()`, the
  serialization's receipt comment), `analysis.rs`' `AxisScalar` and its
  impls, `eval/mod.rs`' leaf replay, `stackup.rs`' tie comment, and the
  test docs that named the off mode. `real.rs` and the design pages
  listed above are not touched there.

## What the read door re-worded (2026-12-06, `boxfinish/read-door`)

- `crates/editor-core/src/drive.rs`'s leaf-protocol paragraph said one
  thing changes at the wrapper (an identity decides `Zero`); it now
  says a margin the value leaves undecided or invalid is read on the
  value's enclosure met with its expression's.
- Read and left: `real.rs`'s `meet_readings` doc (the value is the
  meet, the expression `first`'s: still what the code does, and the
  door reads that expression); `crates/geom-core/README.md` DL5 (it
  states no decision's read over a box); E12's "per-site
  re-association" reason (a site still receives values; the door reads
  at the decision, not at the site). The rest of this row's list is
  untouched by the door.

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).

- 2026-12-23 — `readreach/one-view-of-ends` re-worded what it made false:
  `real.rs` (`is_poison`, `is_bounded`, `CertifiedEnclosure`),
  `sym/scalar.rs`' opening, `sym/read.rs`' module page, `drive.rs`' "what
  the wrapper adds" and leaf-protocol paragraphs, `eval/mod.rs`'
  `read_leaf`, `stackup.rs`. ERROR-DESIGN E12 already states the final
  state. The gap the census named (validity over a box) is closed there
  and in `real.rs`.
