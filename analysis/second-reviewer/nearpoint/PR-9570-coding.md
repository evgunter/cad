# PR 9570 — blind coding

- Coder: Fable 5.2 (`claude-fable-5-2`), subagent, read only `PR-9570-A.md`, `PR-9570-B.md` and rules 6–7 of `docs/DUAL-REVIEW-PROTOCOL.md`. 136,304 tokens, 44 s (harness).
- Mapping byte **161** (2026-12-18T19:01:19Z), odd ⇒ A = R2, B = R1.
- The orchestrator condensed both reports to the same degree before stripping (finding text, figures and severities kept; rerun commands and some execution detail shortened).

**Headline: 0 tally candidates.** The pair's only MAJOR (B, `rounding_bound` no longer covers a whole-rim wall, DEMONSTRATED: bound 5.3e-15 against an f64 error of 1.3e-10) is BILATERAL: A raised the same defect at the same site as a MINOR. It fails 6(a) only. Closest call: that grade (A discounts it as dual-only and slated for removal; B grades it up because the bound falls below one ulp of the volume it bounds).

BILATERAL: `rounding_bound` (A MIN / B MAJ, both executed); 7/8-turn straddle at `Interval` (MIN/MIN, both executed); rim end opposite the anchor on `turn_about`'s branch cut (MIN/MIN, both executed); interval `axis_foot` exact path unreachable (A NOTE insp / B MIN exec); `axis_foot` untested (NOTE/MIN); interval strip row containment-only (NOTE/NOTE); `.datum` re-anchoring with no row (NOTE/style); rows not closed (NOTE/style); whole-turn chord pinned only by topo's 1e-12 drum (weak); style: `near`/`far` inverted, the circle arm re-spelled, slide-then-ignore in `rounding_bound`, rims paired by position, docs longer than code.

UNILATERAL A→ (all NOTE/style): whole-rim chord zero only if span == τ bitwise; per-face "exact negative" overclaim; witness slack ~6×; failure list names no ε; mpmath generators uncommitted; R/3 switch mutant survives (executed); two whole-turn idioms; `cylinder_anchor` copies `loops_anchor`; plain form vs `.shape`'s text (silent).
UNILATERAL B→ (all NOTE/style): dropping `+ τ·turns` leaves the new tests green, holed band flux unpinned (executed); PR body's main 415 commits behind the base; two listed failures passed; thin large-cylinder strip expected under-covered (not executed); strip `read` reuses the implementation's formula; witness stands down below 1e-9.

Substance disagreement: the revert test's reason (A: correct; B: incomplete, the reference moves identically on base where the sum stays bit-negated); both accept the relaxation.
Attribution hints: none found.
