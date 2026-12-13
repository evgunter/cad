---
id: a-fillets-spine-token-is-matched-by-value-equality-which-the-symbolic-scalar-answers-false
kind: issue
title: A fillet's spine-regularity token was matched to its band by subtracting one node from itself through its enclosure, which the symbolic scalar cannot read as zero, so every fillet whose spine radius has rounding width failed SurgeryInvariant at Sym, with nothing logged
status: closed
opened: 2026-12-06
closed: 2026-12-13
priority: P1
cost: M
branch: boxfinish/spine-token
pr: 8474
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

## Done (boxfinish/spine-token, 2026-12-06)

**The premise above was wrong, measured.** The record's spine and the
token's are one node (same `SymId` in the M30 trace):

- predicate 3 is asked of `link.band().spine()`, the record's own value;
- `regular_as` keeps it (`Size::new` is `Self(x)`).

So `certifies` compared one node with itself. At `Sym<Interval>`,
`same_value` is false by its impl, and the fallback's `select_le_zero`
reads the value channel. There `x − x` is the enclosure `[−w, w]`, and
the node's form, zero, was never asked.

**Ruled A by the orchestrator** (the token's meaning kept, the second
copy and the match deleted).

- `sweep::blend::arms::Regulated` holds a torus band's `SpineRegular`
  in place of its spine and tube.
- Its constructor `ArmRecord::regulated` mints the token itself, from
  the record's own spine and ball; `ArmRecord::ruled` takes a chamfer's
  band.
- `Regulated::mint` makes the ring from the token alone.
- Removed: `certifies`, `same_number`, `Unminted::Unregulated`, the
  edge-keyed pairing.
- A token for another spine has no spelling (a `compile_fail` example).

**Re-counted with M30's instrument on the unit's head** (local, default
eps):

- **`editor-core`'s 18 → 0, the tour's 33 → 0.** No `f64` or `Interval`
  standing or escalation moved in any of 3,572 + 2,125 builds.
- Of the 18: 11 build clean at all three scalars. 5 build with a
  `Sym`-only `curve_pair_span_end_chord` escalation in the surgery `Sym`
  now reaches (filed:
  `five-fillets-past-the-spine-token-hold-a-span-end-chord-escalation-at-sym-at-the-nominal`).
  2 fail at both box scalars, as plain `Interval` did on main.
- The tour's 33 build clean at `Sym`.
