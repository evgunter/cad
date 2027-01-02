## A curved edge at a corner is read past the slack, over a box as at a member

`Tie::read_down` (`crates/topo/src/bound_side.rs`) reads which side of a plane a conic edge bends to where its tangent lies in the plane. Two vertices taken as one may stand a slack apart. It asked by `point_value` whether that slack is nothing: a member's slack is exactly 0, a box's is not shown to be, so over the box the edge read no side, and nothing said so on the record. The cone at the vertex was then handed one side fewer than at each member. The leaf's record parted from its members' with nothing left open, and the drive refuses such a leaf for good.

**One question, one answer on the record.** `geom_brep::conic_bend_over` takes the slack off the height the edge is shown to reach off the plane, once, and what is left has to pass the band.

| what is shown | answer | on the record |
|---|---|---|
| the height less the slack passes the band | the side | `Bend`, `Side`, as over no slack |
| it does not, and the height alone does | no side is shown past the slack (`BendOver::WithinSlack`) | nothing where no member may be shown the side; the open reading where some member may be, so the leaf splits |
| the height alone does not | the refusal there is over no slack | the same as over no slack |

The slack is taken off only where the band made the tie. A tie that the slack made reads no side whatever the lift, as on main, so nothing is asked of the slack there. A slack of 0 leaves a member's answer and record as they are on main, and the box about it now reads the same.

**What each caller does where no side is shown** (all go through `Tie::descend`): `sectors::measured_read` codes the bound `On`; `sectors::given_side_read` hands `Zero` or nothing, by its `Unparted`; `bound_side::read_plane_side` passes no slack, so never meets it. None of this changes.

## Checked (MEASURED unless marked)

- **The gain.** Of 263 whole Booleans over a box of one length that build, rods that touch a block at a corner, 38 closed on main with a record that parted from their members'. Here each of them equals every member, and none got worse (the review's draw, at `afcd64b2af1`).
- **The filed scenes.** Seeds 1665 and 1973: the box's whole record equals all three members'. Two new sweep rows hold them, and both fail on main (5,026 verdicts against 5,027; 5,945 against 5,947). Seeds 1860 and 6605 record alike with this change too, and have no row of their own.
- **`f64` answers: none changed.** Main against `afcd64b2af1`: the review's 51,918 readings of rods, tubes, countersinks and rounded blocks in six operand orders, 30,603 of them bodies, and the author's 5,470 random ones. `afcd64b2af1` against the review's fixes: 46,812 readings, 29,869 of them bodies, identical line for line (before the merge of main of 2027-01-02).
- **Records at `f64` do change length.** Where the two vertices stand 0.3 to 1.1 zeros apart, 555 of 2,364 rod readings leave another record, from 301 verdicts shorter to 76 longer. No answer moves with it.
- **Poses**, `conic_bend`: slacks 0, 1e-17, 1e-15, and 0.5, 0.9, 1.1 and 3 of both the zero and the escalation band; arcs bending to either side; heights just past the band up to 0.1; boxes against members' whole records. The box is open exactly where its members differ. One row has the slack and a slope both come off the lift.
- **An independent sign**, `bound_side`: the arc's own far end against the plane moved by the slack to either side. `cone_fuzz` holds it against the exact oracle, and a bend that reads no side over the slack is an error there now.
- **A tie the slack made**, `bound_side`: the lift less the slack straddles the band over the box, nothing is left open, and the box's verdicts equal its members'.
- **Mutants**: eight on this version of `conic_bend_over`, each red: the slack taken off the lift alone (the one that survived the review, red in the review's row), dropped, added, taken twice; the open reading dropped, or always recorded; the side's reading off the record; the height alone not asked. Two more in `read_down`, the old peek and no slack passed, were red on the first version and were not run again.
- **The fix pass**: `conic_bend`, `bound_side`, `cone_fuzz`, `sectors` and `vtxfac` rows (183) and the new sweep rows at ε 1e-9, 1e-6 and 1.37e-12, clippy on geom-brep, topo and sweep with warnings denied, and the 86 gates. One red at a random seed, `the_consumers_paths_never_contradict_the_exact_oracle`, is main's: the same seed gives the same two lines on `f563aab9b16`, and it is filed (`the-cone-fuzz-draws-a-cone-bounding-no-one-material-at-a-seed`).
- **Hosted**, topo, sweep and geom-brep, fast set, at three ε: still running, no result claimed.

## Also here

- A hidden side takes up to two K samples of `ConicBendRead::Bend` and a refused one up to three, where main took one (READ).
- `conic-bend-side-reads-no-slack` is closed: this is what it owed.
- Two new rows in `work/leafrecord/`: the slack is taken off in two homes that leave different records, and seven closed boxes whose records part from their members' by other readings, on main too.
- The row on halving a run over a box gains seed 9, two overlapping balls that do it too, and where the time goes now.
- READ: `point_value` is asked in other places (`contact_verify.rs`, `release.rs`, `chart_region.rs`, `cover/stretches.rs`, `solid_contain.rs`, `clearance/part_distance.rs`). None is in `bound_side.rs` or `sectors.rs`, and they are not changed or judged here.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWaBbkTwr3QLie5Cwj
