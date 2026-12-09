---
id: review-curved-refuses-the-germ-plane-invariant-since-7920
kind: issue
title: Since PR 7920 the boss dipping into the disc slab refuses sectors' germ-plane ClassificationInvariant in review_curved (A ∪ B, B ∩ A, B ∖ A; six legs at default ε, twelve at 1e-6)
status: closed
opened: 2026-12-05
priority: P0
cost: M
refs: [main-red-review-curved-fails-six-pierces-on-a-germ-plane-classification-invariant, review-curved-accepts-an-invariant-refusal-at-any-pose, arm-readers-left-at-the-sector-arm-after-the-reach-reading]
closed: 2026-12-06
pr: 8579
---


## Finding

`sweep::all review_arm_vs_reach_probes::review_curved` (slow set) puts
a disc slab of radius `r`, centred at `(0, c)` with its vertex at the
origin, beside a boss quad whose long edge leaves the origin at `−θ`.
Where the disc lies below (`c = −r`) and the boss dips into it, three
ops refuse in `topo::boolean::sectors::germ_locus`:

    ERR ClassificationInvariant { what: "a closed edge along a germ lies
    in the plane of the face the germ runs in, outside its trim" }

That is the `ClosedReach::Beside` arm: the sector reading finds a closed
edge along the germ lying in the partner face's plane outside its trim,
which the reduction's splitting is meant to rule out. An invariant
refusal on a plain extrude pair is a defect, not a refusal.

The legs, each `A ∪ B`, `B ∩ A` and `B ∖ A`:
- **default ε**: `r = 0.05`, `c = −0.05`, `θ = 1e-4`, at `lb = 0.04`
  and `lb = 0.4`. That is six legs.
- **ε = 1e-6**: `r = 0.05`, `c = −0.05`, `θ = 1e-3`, at both `lb`; and
  `r = 0.5`, `c = −0.5`, `lb = 0.4`, at `θ = 1e-4` and `1e-3`. That is
  twelve legs.

Before PR 7920 the twelve 1e-6 legs refused `srecledges`' postcondition
instead ("surviving record with an On code after srecledges"; nightly
44870651337, main `f5ef8f2b`, as GREEN's P2
`review-curved-accepts-an-invariant-refusal-at-any-pose` lists them).
The row's `srec` clause files that refusal as known. SPLITDOOR's
`arm-readers-left-at-the-sector-arm-after-the-reach-reading` names
`r = 0.05`, `c = −0.05`, `θ = 1e-4` as the candidate witness. So at
1e-6 the merge moved the refusal from one invariant to the other. The
default-ε legs passed the row before the merge. Their lines were not
captured, so whether they built or refused `srecledges` was not read.

**Bisected** on first-parent merges of main with `probe.yml`, slow set
included, default ε: green at `812856d81c` (PR 7987, run 47581732067),
red at `12307984c5` (PR 7920, "splice: one end rule for every lane",
run 47582306633). At 1e-6: green at `812856d81c` (run 47583410948), red at `12307984c5` (run 47582858137).
The first-parent range `812856d81c..12307984c5` also holds #8030, #8031
and #8034. They touch only `work/` and unrelated test files.

**Not traced**: what in PR 7920 sends the reading to the germ's sector
arm, and whether the defect is the sector reading's or the reduction's
split.

## The pin

GREEN's `green/sweep-pins` holds exactly these legs with
`test_utils::pinned_red` (`GERM_PLANE_LEGS` in
`crates/sweep/tests/review_arm_vs_reach_probes.rs`, one list per ε).
The row stops on them last, after every other failure is read as
written. It goes red if any other failure appears, if a pinned leg
stops refusing, or if a leg refuses at a pose the list does not name.
When this is fixed, delete `GERM_PLANE_LEGS` and the pin, and let the
row run as `review_curved_row`.

Reproduce (on main before GREEN's pin):
`CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep
--ignore-default-filter -E 'test(=review_arm_vs_reach_probes::review_curved)'`,
and again with no `CAD_TOLERANCE_EPS`. Each prints its `FAIL` lines.
After GREEN's pin the legs are no longer printed as `FAIL`. Remove the
pin, or add `--no-capture` and read the `ERR` lines.

## Closed

Since PR 7920's end rule, an edge running within the band of a curved partner face from a shared vertex has its next crossing joined to the vertex. The vertex-pair sector pass still read the edge's side off its tangent plane at the vertex, uncharged, so it planned germs the reduction could not close.

A bound with a curve behind it now reads its side by where it goes past the vertex: an edge's span, or a divider's section of its face, against the partner's carrier, end rule included (`geom_brep::curve_face::carrier_distance::departure`). Within a coplanar sector it reads against the bound's wall (`departure_from_curve`). Where no departure reads, the side is charged or refuses typed. A crossing at a vertex pair is recorded by the star's cut rule from the bound codes. The curve-pair reader gained the end rule (`run_on_curve`).

`GERM_PLANE_LEGS` and its pin are deleted, and `review_curved` runs as written at default ε and 1e-6. Its mirror pose's unions join the census-straddle filters the row already keeps at their sibling poses, because they now build at their closed form.
