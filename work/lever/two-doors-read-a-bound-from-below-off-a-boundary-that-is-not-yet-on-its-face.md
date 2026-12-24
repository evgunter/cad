---
id: two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face
kind: issue
title: set_face_surfaces_certifying and the boolean's graft read a lever's bound from below off boundary points that stand off the face they are read for
status: open
opened: 2026-11-23
priority: P1
cost: M
refs: [a-turns-lever-is-read-from-below-for-every-caller]
---


Found by the turn-lever lane's unfolded recount (2026-11-23, sweep suite at ε 1e-9; its message of 19:33Z, the notes on `oneround/turn-lever` under `analysis/oneround/turn-lever/`) and named as a row by one of the fork's designers (round 15, on `analysis/design-fork/turn-lever-composite-verdicts`). Measured by the lane, not by me.

A lever's bound from below is read "off points known to lie on the region" (`crates/geom-core/README.md`, "Float rounding", the session-box bullet's phrase and the lever passage in front of Ev on PR 7619). At four doors a face is read mid-construction, with its surface or its boundary not yet its own. At two of them the stale side is the surface or the faces (a rebased run before its move lands; an edge certified onto a face still on its seed surface): the bound from below is read off the points the door holds, which are not all the finished face's either (the third and fourth doors, below). **At the other two the stale side is the boundary, so the points the bound from below is read off are not on the face:**

- `attach::set_face_surfaces_certifying` (offset and shell): the surface is set before the boundary moves, and the boundary stands exactly the offset distance (0.02 or 0.05 in the suites) off the new surface.
- the boolean's graft (`boolean/combine.rs`, `graft_solids_impl`, reading its working source body): a working face's boundary 0.16 to 0.56 off its own radius-0.2 cylinder. **560 `tangent_second_order` verdicts are served Positive there**, each a definite sign levered from below off such points.

Nothing is known wrong: tier 3 re-asks at rest, where the finished bodies pass, and no Zero is served at any of these reads. What is open is that a definite verdict is served mid-construction on a lever read off points that are not the face's. Not established: whether `set_face_surfaces_certifying` re-certifies its edges after the boundary moves or leans on tier 3 alone.

Owed, with the turn-lever unit's first step (the typed missing bound from above, entered from what each door knows): these two doors read their bound from below off the boundary as they leave it, or hold their definite verdicts as provisional by type until the face is its own.

## Added 2026-11-23: `set_face_surfaces_certifying` does not re-certify after the move

Read in `crates/topo/src/attach.rs` by the turn-lever lane (its message of 23:04Z). The door makes its `WedgeReach` on the body BEFORE the move (`WedgeReach::new(self, band)`), certifies each listed edge's new spec against the PLANNED surfaces at that reach's bound from below (`certify_stated`), has every moved face's boundary vouched for on its new chart by residuals (`unvouched`, refusing any not vouched), then mutates, with only `assert_tier1_postcondition` after it. So the lever its certificates read is the pre-move body's, and what stands at rest afterwards rests on the residual vouching and on tier 3, not on a certification of the moved body.

## Added 2026-12-01: a third and a fourth door of the same shape

PR 7262's reviews found that the sentence above was wrong, and that the
PR body contradicted it. The two other doors also read their bound from
below off points the finished face does not hold. Each reads the same
number on main and on PR 7262, since the PR's bound from below is main's
lever.

- **The rebased run** (`euler::certify_rebased_run`, `crates/topo/src/euler.rs`)
  reads its faces' vertices as the body stands before the move, with the
  moving vertex at its old point. In a fan `mev` (`euler.rs`'s `mev`), a
  face strictly inside the fan loses the old vertex, and the old point is
  still read into that face's bound from below.
- **`certify_edge_spec`** (`euler.rs`) reads the two faces as the body
  stands before the door. In a Boolean those are an operand's untrimmed
  faces, and a trimmed face does not hold its untrimmed face's far
  vertices. Likewise a chord or strut dividing a face reads the undivided
  face's vertices for the faces the door is about to cut.

Neither reviewer built an over-levered sign through a public door at
either. Reviewer r1 argues that none of size exists at the rebased run
(`oneround/turn-lever-review-r1`, M8):
- a run of one edge moves its vertex along that edge's own carrier, and
  the old point stays a vertex of both faces, the new edge's other end;
- a run of two or more edges has to pass through the new point on every
  carrier, so the vertex moves by about the band.

At `certify_edge_spec` the size is the trim's: the untrimmed face's far
vertices against the trimmed face's.

Owed with the first two: each door reads its bound from below off the
points of the faces as it leaves them.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

## Added 2026-12-24: the graft refuses by the order of its operands

The graft certifies each edge it copies from its second operand at the
faces' whole extent, while the operand's edge was certified over the
narrower of its two faces. A tangency that holds over the narrower face
can be off parallel past the band over the whole extent, so an operand
that builds is refused when it is the one copied. The first operand's
edges are not read again. **One operation must not answer by the order of
its operands.**

**It reaches ordinary bodies, and differences as well as unions.** At
ε = 1e-9, on PR 10486's head `f704d6d0c1`:

- A tangent line and arc, turned by 0.1 to 1.3 rad, its corners typed to
  nine decimals, extruded 0.5 (lines 0.02 to 0.2, radii 0.05 to 5):
  `profile ∪ block` builds for all 118 profiles that extrude, and
  `block ∪ profile` refuses for 78 of them. By radius: 9 of 29 at 0.05,
  15 of 29 at 0.2, 25 of 30 at 1, 29 of 30 at 5. Without PR 10486 and
  the meter under it (PR 10099), 15 of the 78 build in both orders.
- A line `w` into an arc of radius `r` and length `len`, the line's far
  end off by `k·ε`, extruded `depth`. `block ∪ profile` and
  `block ∖ profile` both refuse, from these `k` (0.25, 0.5 and 0.95
  tried; 0 always builds):

| w, r, len, depth | from k |
|---|---|
| 0.05, 1, 0.05, 1 | 0.25 |
| 0.5, 20, 10, 5 | 0.25 |
| 1, 5, 3, 10 | 0.25 |
| 5, 100, 50, 20 | 0.25 |
| 0.5, 1, 0.5, 1 | 0.5 |
| 2, 5, 3, 10 | 0.5 |
| 10, 5, 3, 10 and 50, 5, 5, 20 | never |

  The first four are pinned by
  `crates/sweep/tests/a_wall_arc_join_off_tangent_by_its_sizes.rs`
  (`the_operand_copied_second_refuses_its_own_tangent_join`). At
  (0.5, 20, 10, 5) and `k` 0.5 and 0.95, both blocks' unions build in this
  order without PR 10486 and the meter; the difference refuses there too.
- The unions of a boss and a holed plate whose rims are cut into arcs of
  a few 1e-6 and less (`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs`,
  the rows on short arcs at a tip, which pin it).

**Three doors stand one behind the other**, all of which read an
unfinished reach (`crate::wedge_reach::UnfinishedReach`), and curing one
moves the refusal to the next:

| door | refuses as |
|---|---|
| `boolean/combine.rs`, `graft_solids_impl` | `GraftRecertify` |
| `euler.rs`, `certify_rebased_run` | `Euler(RebasedCarrier)` |
| `attach.rs`, `set_face_surfaces_certifying` | `OneRecordUncertified` |

Tried in scratch trees with the finished faces' run at the door:

- **The graft alone is not the cure.** The 204 refusing unions of one
  sweep of drawn angles all build and stand at rest. In the typed set 91
  (78 at nine decimals, 13 at eight) move on to the rebased run, and of
  48 refusals of the table's kind 32 are left. **And 146 of the 17,615
  fast rows go red.** 135 of them show `ContactContrary`, "the faces
  touch along the whole edge, where its samples read them crossing"; 10
  log only that a union or a cut failed; and one is the source-text pin
  that lists these doors. Why the contact is read so is not traced. They
  are
  ordinary bosses, bores and tubes, and the fillets and chamfers that
  are united with their body. The kinds of row, with one file of each:
  sections that close into rings (`split_section_rings`,
  `ring_carry_through_by_piece`), bosses and bores
  (`review_m5_pr9_boss_probe`, `full_turn_bore_mate`), blends
  (`blend3_concave_chamfer`, `band_concave_bar`), and the editor's unions
  (`emit_union_borders`). Ordinary rows of
  `a_closed_conic_in_the_partners_face` are among them.
- **The graft and the rebased run**: none of the 48 is left.
- **All three**: the smaller boss inside the larger hole builds too.

## Added 2026-12-24: a cure that holds in a scratch tree, not built

Work on the cure stopped here: whether an edge whose curve its
construction knows stores a class at all is under discussion, and a no
would take these doors' question away. Tried on `f704d6d0c1`, all three
doors together:

- **The graft copies the source's certificate** and rewrites its handles,
  as the disjoint graft does (`Bridge::RemapKeys`). It asks nothing again,
  so the second operand is treated as the first is.
- **The rebased run lets a refusal stand that the edge gives without the
  move too**, as it does already for an endpoint, for the parallelism
  check. The endpoints are checked before it, so an endpoint the move puts
  off the carrier is still refused.
- **`set_face_surfaces_certifying` reads the narrower face's run** where
  the kernel writes, and the unfinished reach where a caller does.

| the refusals the rebased run lets stand | unions, differences and intersections of a tangent wall and arc, 144 | fast rows red beyond the head's own |
|---|---|---|
| any | 144 build at each of 1e-9, 1e-6, 1e-12 | 2 at 1e-9; not finished at 1e-6, not run at 1e-12 |
| parallelism, decided off (`ResidualExceeded`) | 139 build at each, 5 refuse at the rebased run | the same 2 at each |
| parallelism, decided off or in band (`Escalated`) | not run | not run |

The second line is not enough: the in-band form refuses the 5, and at 1e-9
a line 0.02 into radius 0.2 with corners typed to nine decimals. The third
is the rule to build, and lies between the two that ran.

The two rows red are `tier3_tests::a_grafted_arc_past_a_turn_is_a_kernel_bug`,
which expects the graft to certify again, and the source-text pin. Taking
the first would change the graft's contract (`boolean/combine.rs`, module
docs: "every certified carrier is re-certified").

Not closed by any of it: `certify_edge_spec`, the fourth door above, which
reads an operand's untrimmed faces.
