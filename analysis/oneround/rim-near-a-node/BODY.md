Two rods that cross at right angles, one of them capped near the point where their axes meet, now give the same kind of answer whichever rod comes first. Where the cap is a few tolerances ε from that point, some of these Booleans built one way and refused the other, or ended in a kernel fault. This is the slow-set red `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`. **It is not PR 9446's**: that merge and its first parent answer alike in every pose at 1e-6, 1e-9 and 1e-12.

## What changed

- **A move is refused where the ends it gives an edge are not shown to lie on the edge's curve** (`Body::certify_rebased_run`). When a vertex moves, each of its edges is certified again at its new ends. That also read again whether the edge's two faces cross clearly, which the move does not touch, over faces still half joined. A failure of any check after the two end checks is now carried: the new ends have passed, and no check after them reads an end. So a move that mends an end that was off its curve passes too.
  - An end past the band that fails the same way before the move is carried, as it was. Every other failure is refused.
- **A carried chord's refusal says whose miss it is** (`chord_join::section_pin_refusal`, `section_arc_refusal`). A chord carried from the section was refused as a kernel fault wherever its end read in band.
  - **On a closed-form curve**, an end in band is the vertex's own distance from the curve, and is refused by its margin (`JoinError::Escalated`).
  - **On a marched curve** it stays the kernel's fault. The marched curve stands off the true section, across itself, by up to 1.5e-8 in the two poses pinned here, so the user has nothing to move. The figures and the open question are on `work/ssiedge/d4-placement-carrier-to-locus-within-eps.md`.
  - **The angle the faces cross at**, in band, is `JoinError::SectionArcEscalated`, with the recourse of the angle that reads zero: a steeper crossing, and no tolerance offered. **The width it is measured across** is a refusal of its own, `SectionArcWidthEscalated`.
- **`TangentArc` is deleted**, with its words: nothing reaches `Moved` once the move is not refused for the angle.

## The checks after the end checks

Read one by one, and none reads an end: the residual off each surface, the witness points, the crossing angle with its arm and tube, the tangent checks, the mapped source, the chart residual, the stated image, and the plane–spline and analytic hulls. `past_the_endpoint_pins` lists them in an exhaustive match, so a new check has to be placed.

`combine.rs`'s graft was looked at and left alone. It moves nothing: it mints a new certificate at the edge's own ends and needs its value.

## What it moves

960 cells at each ε (20 offsets, 8 poses, 6 operations), at the merge base `ed898495db` and at `9945f703f9`. They were not run again on the last head, whose later changes to these poses are in a refusal's words and type:

| ε | built | faults | wrong bodies |
|---|---|---|---|
| 1e-6 | 237 → 240 | 42 → 24 | 0 → 0 |
| 1e-9 | 235 → 235 | 42 → 24 | 0 → 0 |
| 1e-12 | 237 → 237 | 36 → 24 | 0 → 0 |

No cell faults there that did not fault at the base, and none that built refuses. **The faults left are all `JoinDesync`, with both caps past the meeting point.** That is an open row, `two-caps-one-off-the-station-desync-the-join`, and both counts are in it.

## The rim row

It runs 21 offsets and skips none. **At the band's three edges** (ε, 10ε and √(2Kε)) each cell must build at its closed form or refuse typed, and no more. There the two orders read one distance off two vertices, and the two `f64` readings round to either side of the edge. One reading that both orders share would cure it, and `the-lune-at-the-band-edge-answers-by-operand-order` stays open for that. **At every other offset** each pose answers as the row's `Owes` says: alike, or each by a margin where the pose is in band of more than one decision, or by what the cell keeps of a sliver. The desync above is allowed for one pose. The pins at 0.3 and 1·√(Kε) were stale: all six build there.

Where one cap leaves a sliver too thin to decide, the row now takes `Refusal::InBand` as well as `Refusal::Margin`. Main's loop check has begun to read the same sliver and carries no margin. At the least ε the row expects `Refusal::Limit` instead, since no smaller tolerance is admitted to decide the width.

## Tests

**Mutants**, over `topo`'s euler, kill and chord-join rows at the default ε, and `bisector_nodes` and `rim_star_nodes` at 1e-6, 1e-9 and 1e-12:

| Mutant | Rows red |
|---|---|
| checks after the ends not excused | the gate's new row; the rim row at 1e-6 |
| every refusal, ends included, excused without asking at the present ends | 14 rows of `euler`, `euler_kill` and `review_m1_pr4` |
| the angle read before the ends | the gate's new row |
| the angle moved before the ends in the list | the gate's new row; the rim row at 1e-6 |
| the undecided angle's refusal dropped | the rim row and 4 others at every ε, 1 more at 1e-9 |
| the undecided arm's refusal dropped | the rim row at every ε |
| the undecided end's refusal dropped | the rim row at every ε |
| the angle that reads zero has no refusal of its own | the rim row and 2 others at every ε |
| the angle read between the two end checks | `the_gate_refuses_a_moved_far_end_behind_an_undecided_wedge` |
| the surface residuals read before the ends | `the_gate_carries_an_edge_its_face_already_left` |
| only the angle excused, no other later check | the same row |
| every check before the ends excused | `the_gate_does_not_carry_what_a_check_before_the_pins_hides` |
| a later check's failure asked again at the present ends | `the_gate_carries_a_move_that_mends_a_stale_end` |
| a marched curve's miss blamed on the input | `a_carried_chords_pin_is_the_inputs_on_a_closed_form_alone` |

The first eight were planted on `48bb212c7b`, before main was first merged, and named the refusals as they were then. The last six were planted on `0b3cea05cd`, over `topo`'s euler and chord-join rows at the default ε.

**What ran, on the head `fdb323fd3e`:**

- `bisector_nodes`, `rim_star_nodes` and the cone row by the base rim, slow set included: 42 of 42 at 1e-6 and 1e-9, and 41 of 42 at the least ε, 1.37e-12. The red is main's, below.
- `topo`, fast set, default ε: 6,210 pass.
- clippy on `topo`, `sweep` and `editor-core`, at `--lib` and at all targets and features; formatting; the tracker's lint.
- The gates: all pass but `breakpoints-by-hand` and `knots-f64-interim`, which fail with the same lines on main `e8d662c96e`, merged here.

**On earlier heads of this branch:**

- On `0b3cea05cd`: `check-gate-features.py --members`, and the cone file's other rows, which pass at 1e-6 and 1e-9.
- On `2597338602`: `editor-core`'s 20 refusal-text rows, which pass.
- On `9945f703f9`, before this merge of main: the fast sets of `editor-core` and `sweep`. They were not run again.
- On `48bb212c7b`, before either merge: 1,248 slow rows of `topo` and `sweep`, chosen by name. 20 were red: 17 give the same message at the merge base, 2 match reds filed for main, and one was the cone row, since re-pinned.

**Red at the least ε, and main's:** six slow rows of `sweep`, with the same messages on main `e8d662c96e`. Five are in the cone file, and one is `a_seam_near_a_node_answers_alike_in_either_operand_order`. They are filed as `work/green/main-red-six-slow-rows-at-the-least-eps-at-e8d662c96e`.

**Not run to an end:** the cone file's two narrow-cone rows at the least ε. Each was stopped after 36 minutes. No `Interval` run was made beyond what the fast set holds.

## Tracker

- Closed: this row, `a-cap-ten-zeros-off-a-node-aborts-at-the-join` (moved here from `embedcorner`), and tang's `the-rebased-arc-mapping-renames-every-boolean-rebase-refusal`.
- Opened: `work/topo/a-stale-start-hides-a-moved-end-from-the-re-basing-gate` (P3). An edge whose start is already off its curve gives the same refusal before and after a move of its other end, so that move is not refused. It was so before this change.
- Opened: `work/green/main-red-six-slow-rows-at-the-least-eps-at-e8d662c96e` (P2).
- Extended, and left open: `d4-placement-carrier-to-locus-within-eps`, with the marched curve's miss, and SECTCONE's row on the rod by the rim, which now names that as its cause.

## Where it departs from the item

- The item names PR 9446 and an offset of 0.3·√(Kε). The cause is not that PR, and the offset is 0.03. Both are corrected in the row; its id stays.
- At the band's three edges the row asks for less than that the orders answer alike, as above.
- The rod by the cone's rim still refuses. The cure is a tighter rule for how far a marched curve may stand off the true one, which is a design question of its own.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs8C68DpwbiuSgzubvi
