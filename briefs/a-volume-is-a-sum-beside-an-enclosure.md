# Unit: a volume is a sum at `T` beside an enclosure

Row: `work/scalar/volume-bracket-ends-are-t-fields-built-from-f64-bounds.md`, a child of the P1 `from-computed-claims-a-zero-tangent-at-a-dual`. Design: `briefs/fork-bound/decision.md`, point 6, and beside it `round-2-A.md` D4, `round-2-B.md` D4, `round-1-C.md` ("`MassProperties::enclosure`"). Common brief: `briefs/implementer-common.md`. Branch `scalar/a-volume-is-a-sum-beside-an-enclosure`. Letter M, tier SINGLE.

It stands on the doors of `scalar/a-bound-answers-the-side-it-bounds` (a reading less both ends of a bound). If that is not on main when you start, branch from it and merge main as it lands.

**Why.** `MassProperties::volume` means two things: on a body of closed-form faces a measured value, with its tangent and its expression; on a body with a quadrature face the middle of a certified enclosure, entered at `T` through `from_computed`, with a pad beside it. The middle is an opaque unknown at `Sym`, so one spline face makes the whole volume unreadable by expression, closed-form faces included.

**The change.**

- The closed-form faces sum at `T` (`closed`). The quadrature faces sum as an enclosure (`Option<Interval>`, `None` where there is no such face). The two meet in a decision or in a report, and nowhere else. No middle enters `T`. The area is held the same way.
- **The sign is one decision**: `closed` against both ends of the enclosure. With no quadrature face it is the decision that main makes today, with the same record.
- **A report's ends are `Option<Ends>`**, `None` where the enclosure is refused. `quad_lane::mid_pad`'s doc says that a refused enclosure's two ends "are ordinary numbers", and that the refusal is in the decoration: two bare `f64`s would lose it.
- **A claim** (`relation_step`) keeps its expression at `T`, and takes the enclosure's end with its other allowance, added outward. Nothing divides a volume by an area (Ev's ruling on PR 10110, built in PR 10159). See that it stays so.
- At a dual there is no quadrature lane, so `closed` is the whole volume, with its true tangent, as now. Show it on the stackup's row.
- What a person reads (Python's volume and area, the viewer, the report) stays the number that it is today, bit for bit at `f64`. It may be a middle there, since it leaves.

Visit every reader of `volume`, `volume_pad`, `volume_lo`, `volume_hi`, `surface_area` and `enclosure()` (`git grep`; `topo::props`, `quad_lane`, `editor-core`'s claims and stackups, `pncad-py`, `viewer`, the demos). For each say whether it decides, reports or stores.

**What may move.** At `f64`: no sign, no report, no golden. If the sum's order changes by the split, a last bit can move: keep the order, or show each case. At `Interval` and `Sym` a bracket may be narrower than on main and never wider; a body whose sign was in band may now decide. A sign that decided and now does not is a stop.

The gate loses three marks. `docs/predicate-dimension-audit.md` and the README of `topo` that states the volume's rule follow.

**Other lanes:** check 4's envelope (`briefs/check-4s-envelope-is-a-bound.md`) also touches `quad_lane.rs`. PR 10817 and the loop units write in `props.rs`'s neighbours. Whoever is second merges.
