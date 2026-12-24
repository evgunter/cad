---
id: a-wall-in-the-band-past-its-required-clearance-refuses-by-budget
kind: issue
title: a clearance bound past a wall by more than ε and less than Kε refuses at the pair budget after eight seconds, not as a sliver
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [a-wall-exactly-at-its-required-clearance-refuses-by-budget]
---

Found while closing `a-wall-exactly-at-its-required-clearance-refuses-by-budget`.
The box of that row (60 × 40 × 30 mm, shelled to 2 mm) asked `≥ 2 mm + 3ε`
between the inner and outer face of one wall: the wall stands 3ε short of
its bound, in the band, so DESIGN `[verdicts.bound]` makes it
indeterminate, and a refusal is the right class of answer. But the walk
reaches it only after splitting to the pair budget (65,536 pairs, some
eight seconds in a debug build), and its words are the budget's ("the
query examined 65536 cell pairs, its budget, with pairs still undecided"),
where what it found is a sliver. The same holds for the tube of
`crates/editor-core/tests/m10_5_clearance_interval.rs` (`in_band_past_the_gap`),
whose rows now use the band as their bound that no budget settles.

A bound exactly ε past the gap is decided by rounding: which side of ε
the margin falls on is the arithmetic's, and where it falls past, the
claim costs the whole budget (two blocks 0.4 apart against `≥ 0.4 + 1e-9`
at ε = 1e-9: 65,535 splits).

Where it comes from: `crates/topo/src/clearance.rs`, `Bound::pair`. At the
root the verifier is offered the pair (`probe_here`), and the station pair
at 2 mm reads in the negative sliver of the bound, so it is declined, and
that reading is dropped. The cell pairs' enclosures reach above the bound
too, so each is split, and the walk's lower bounds (the support gap, the
depth and radial gaps) read the same sliver at every depth without saying
so. A pair of face points in the sliver short of a lower bound already
rules out `Holds`, so the question can only be refused or violated
elsewhere; the walk reads on for a violation (`AtRefusal::ReadOn`), which
is its policy, but it could keep the sliver as its refusal rather than the
budget.

Done when a bound in the band past a wall that the walk's lower bounds
read exactly refuses as a sliver, naming the pair, whether or not the walk
reads on for a violation; and the m10_5 rows that use the band as their
starved fixture are re-read.

