## A curved edge at a corner is read past the slack, over a box as at a member

`Tie::read_down` (`crates/topo/src/bound_side.rs`) reads which side of a plane a conic edge bends to where its tangent lies in the plane. Two vertices taken as one may stand a slack apart. It asked by `point_value` whether that slack is nothing: a member's slack is exactly 0, a box's is not shown to be, so over the box the edge read no side, and nothing said so on the record. The cone at the vertex was then handed one side fewer than at each member. The leaf's record parted from its members' with nothing left open, and the drive refuses such a leaf for good.

**One question, one answer on the record.** `geom_brep::conic_bend_over` takes the slack off the height the edge is shown to reach off the plane, once, and what is left has to pass the band.

| what is shown | answer | on the record |
|---|---|---|
| the height less the slack passes the band | the side | `Bend`, `Side`, as over no slack |
| it does not, and the height alone does | the slack hides the side (`BendOver::Hidden`) | nothing where no member may be shown the side; the open reading where some member may be, so the leaf splits |
| the height alone does not | the refusal there is over no slack | the same as over no slack |

The slack is taken off only where the band made the tie. A tie that the slack made reads no side whatever the lift, as on main, so nothing is asked of the slack there.

A slack of 0 leaves a member's answer and record as they are on main, and the box about it now reads the same.

**What each caller does with a hidden side** (all go through `Tie::descend`): `sectors::measured_read` codes the bound `On`; `sectors::given_side_read` hands `Zero` or nothing, by its `Unparted`; `bound_side::read_plane_side` passes no slack, so never meets it. None of this changes.

## Checked (MEASURED unless marked)

- **The two filed scenes**, seeds 1665 and 1973: the box's whole record equals all three members'. The new sweep rows hold both, at ε 1e-9, 1e-6 and 1.37e-12. On main both fail, 5,026 verdicts against 5,027 and 5,945 against 5,947.
- **`f64` bodies**: none changed. Main against this branch, both operand orders, answer, counts of faces, edges and vertices, tier 3′ and volume: 3,072 readings as drawn, and 2,398 with one operand built elsewhere and moved back, so that its slack is off zero by rounding. In 28 of the second set the record is shorter, by 6, 7 or 13 verdicts, and the answer is the same.
- **Box against three members, drawn, main and branch**: 115 seeds of 1600 to 2000 as drawn, 338 with the moved operand. Closed boxes that part: 2 on main, 1 here, and no seed got worse. The one left (1685) refuses `GermSectionUnbuilt` on both, since a march runs at `f64` alone (`crates/geom-brep/README.md`). The runs were cut by time.
- **Poses**, `conic_bend`: slacks 0, 1e-17, 1e-15, and 0.5, 0.9, 1.1 and 3 of both the zero and the escalation band; arcs bending to either side; heights just past the band (1.02 and 1.2) up to 0.1; each with boxes from 0 and about the slack against members' whole records. The box is open exactly where its members differ.
- **An independent sign**, `bound_side`: the arc's own far end against the plane moved by the slack to either side.
- **A tie the slack made**, `bound_side`: the lift less the slack straddles the band over the box, nothing is left open, and the box's verdicts equal its members'. Red on the commit before (one reading open).
- **Mutants**: nine, each red in a new row: slack dropped, added, taken twice; the open reading dropped, or always recorded; the side's reading off the record; the height alone not asked; the old peek; no slack passed.
- **Measured before the slack's own tie was set apart** (`8aa983841ec`): the drawn counts above and the three tolerances. That last change puts such a tie's record back as main has it and touches no answer (READ).
- **Not finished**: the whole suites of `geom-brep` and `topo` on the merged tree; no result is claimed. Before that merge, the 631 rows of theirs that match conic_bend, bound_side, sectors, link, vtxfac or star pass at the three ε.
- **Gates** (86, with `GATE_BASE`), clippy on geom-brep and topo, fmt and the tracker's lint pass, on the commit before the last merge of main (`1f24470c457`).

## Also here

- The tracker row marks 1665 and 1973 cured. 1555 stays open.
- The row on halving a run over a box gains seed 9, two overlapping balls that do it too.
- READ: `point_value` is asked in other places (`contact_verify.rs`, `release.rs`, `chart_region.rs`, `cover/stretches.rs`, `solid_contain.rs`, `clearance/part_distance.rs`). None is in `bound_side.rs` or `sectors.rs`, and they are not changed or judged here.
- No hunk in common with `boxfinish/probe-whole-corners`, whose change to `read_down` is the fold of `arm` a few lines below.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWaBbkTwr3QLie5Cwj
