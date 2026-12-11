---
id: a-fillets-spine-token-is-matched-by-value-equality-which-the-symbolic-scalar-answers-false
kind: issue
title: A fillet's spine-regularity token is matched to its band by value equality, which the symbolic scalar answers false: every fillet whose spine radius has rounding width fails SurgeryInvariant at Sym, with nothing logged
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
branch: boxfinish/spine-token
---


Found by M30, section 6 (`probe/briefs/M30-report.md` on
`boxfinish/briefs`; traces on `boxfinish/probe-5` at `d4ea6ad47`,
`probe/m30/out/fillet-loft-traces.txt`), main `13a8c849f`. Traced in 10
of 10 `editor-core` test files; the tour's 33 share the refusal text
and are not traced.

**The fact.** A fillet band's battery mints a `SpineRegular` token at
its predicate 3 (`spine_regularity`, `sweep/src/blend/battery.rs`). The
mint after the battery (`ArmRecord::mint`, `blend/arms.rs`) takes the
token only if `token.certifies(spine, tube, band)`
(`geom/src/surfaces.rs`), which matches the record's spine and tube to
the token's by `same_number`: `Real::same_value`, else `a − b` read at
or below zero both ways.

- `f64`: the same bits, true. `Interval`: `same_value` is the same
  enclosure, true.
- `Sym<Interval>`: `same_value` answers false by its impl ("a scalar
  whose derivations are its record"). The fallback `a − b` reads
  `[-3.55e-15, 3.55e-15]` (the spine radius's own rounding width, ±2e-16
  to ±6e-15 across the ten), which is not decided at or below zero. The
  spine does not certify (the tube, a point, does), and the mint
  refuses `Unminted::Unregulated`: the node fails `SurgeryInvariant`,
  "a band reached the mint with no spine-regularity token for its own
  spine", with **no escalation logged**.

**Why it matters.** 18 builds in `editor-core`'s CI set and 33 on the
tour (the teapot and gallery documents) build at `f64` and at plain
`Interval` and fail at `Sym<Interval>` at the nominal point. `Sym` is
the scalar a box is read at, so a document with such a fillet cannot be
driven, and the plain-`Interval` box lane that would have built it is
being deleted. A trial with every parameter symbolic failed 9 more
fillets the same way.

**What is to be found before a line is written.** `a − b` reading a
width means the record's spine and the token's are two derivations of
one number, or one derivation that a door between them re-enters
(`Size::new`): at `Sym` one node less itself is exactly zero. So the
question is where the second value comes from, and whether the token
can be the only holder of the spine it was decided for, so that there
is nothing to match (DESIGN `[unrepresentable]`). A match by value
equality that holds by bits at `f64` and by enclosure at `Interval` is
the shape of `inlane/held-value-equalities-decided-on-the-value-channel`
at another site.

**What done looks like.** Every fillet that builds at `f64` and plain
`Interval` builds at `Sym<Interval>` at the nominal (M30's 18 and the
tour's 33 re-counted); a token cannot be presented for a spine it was
not decided for, by type or by a check that every scalar answers; a
refusal at this mint is logged.
(BOXFINISH orchestrator)
