# EMBEDCORNER: second review of horns-tip-to-tip (PR 9617), after the fix pass (sequential DUAL unit, letter M)

**What you review:** PR 9617, `embedcorner/horns-tip-to-tip`, frozen head `b2f3ade89c` (base main; the fix pass's head, which merged main after PR 9614 at `e181f4436d`).
Row: `work/embedcorner/two-plane-horns-meeting-tip-to-tip-at-a-vertex-shared-alone-are-not-parted.md` (P0).
Implementer brief: `briefs/horns-tip-to-tip.md`. Common terms: `briefs/review-duet-common.md`.

The unit makes two changes in `crates/topo/src/injective.rs`:

- **A wedge under O** at the end of `present_plane_corner`, with a new
  `rise_from_vertex`. When the zero is `Zero::Point`, `beside.is_empty()` and
  `second.is_none()`, `walk_from_vertex` reads O from V over R; each piece's run away
  from V must be decided positive by sign alone and its height/run ratio enclosed
  and finite; k is the largest upper end. By Cauchy's mean value theorem O lies
  under the k-ray in R, so the face lies in the parallelogram on E's ray and the
  k-ray (O's start conceded within the band). Two such wedges leave V along opposed
  rays, so the plane square to the line parts them. This changes what
  present_plane/present_corner present at a vertex alone (the wedge, not R's
  rectangle).
- **`present_vertex_corner`, Negative side:** gives `Local`, not `Structural`, when
  tier 3 tied the corner's own two edges (`tie_between`); the claim is that tied
  edges leave V along one ray, so a reflex reading there is a rounding
  (cos(−π/2) = 6e−17 on f64). Untied reflex corners stay `Structural`. This changes
  which arm after_quadrant/curved_walls reach (a tied corner now falls through to the
  line reading).

## Claims to falsify

1. **Every face point of a horn's cell at a vertex alone lies in the wedge** (within
   the band at V) whenever beside is empty and second is None. Try faces whose O
   leaves R through the top, turns, or has a piece the walk halves.
2. **`rise_from_vertex`'s k bounds O's height/run everywhere in R**, including on
   pieces the walk halves and near V where run → 0. Is the ratio's enclosure
   certified (no f64 division hiding a rounding), and is "decided positive by sign
   alone" really decided? A face point above the k-ray that the wedge certifies is a
   MAJOR.
3. **A tied corner whose side B reads Negative is never truly reflex beyond the
   band.** Is `tie_between` the tie of the corner's own two edges at this V, or could
   it be a tie read elsewhere? Build a genuinely reflex corner whose edges tier 3
   still ties, if you can.
4. **No body's verdict moves from Crosses to Embedded.** The whole-package probe at
   0e558b4427 lost its runner; editor-core and sweep were probed at 8e968c1182.
   Check what coverage the head actually has.
5. **The gate witness** `verbs_germarms::a_bar_tangent_to_the_wall_answers_at_its_closed_forms`
   fails without the fix and passes with it, measured on a MEASUREMENT ONLY merge into
   `embedgate/main-into-gate-1217` (8 conflicts resolved for the measure only). Is
   that measure fair?
6. **The sweep row** `a_bar_tangent_to_a_pipe_is_read_at_its_horns` certifies the
   tip-to-tip pair at both scalars in all five poses, and mutant M2 (quadrant in
   place of the wedge) reds it.
7. **Open design question (rule on it as evidence, don't ratify):** mutant M4 (wedge
   read with a second corner) survives; the implementer keeps `second.is_none()` as the
   argument's stated scope and asks whether the wedge should extend to second
   corners. Say whether keeping the guard is correct and whether M4 surviving is a
   test gap or an honest scope.
8. **Interaction with PR 9614**, now merged into main and into this head: it relaxed guards (2) and (3) of the same cut so the cut also happens with walls beside or a second corner past `V`'s line. Does the wedge's own guard still hold every premise it needs on the merged code?

## The first review and its adjudication

The first review is `review/horns-tip-to-tip.md` on `origin/embedcorner/review-horns-tip-to-tip`
(`f8220933ef`; read it whole; it reviewed `2a475dc84f`). It raised one MAJOR (the tied-corner `Local`
change alone moved a pinned slow-set row, `rest_nested_strut::a_horn_and_a_sector_at_a_fillets_joint_are_parted_in_every_pose`,
from `AtJoint` to `Embedded` on its two Interval cells, and the PR did not know it), four MINORs (the doc
sentence "a corner tier 3 tied is reflex by no rounding" was false for a full-turn tied corner; evidence
taken before a production change; two unscheduled deviations and an unpinned guard; the wedge's doc citing
the cut's guards by number), and six NOTEs. All MAJOR and MINOR findings were TAKEN, per
`briefs/fix-horns-tip-to-tip-1220.md`. The fix pass first merged main after PR 9614, which re-pinned the
same strut cells `Embedded` by its own cut. It reports: each path alone (9614's cut; this PR's tie reading)
certifies both cells, and neither alone leaves them refusing; the Negative arm now reads the tie by its own
ends (`LensVertex::tied`) and answers `Local` only where the tie's parting is decided onto the face side,
else `Structural`, with a new full-turn row; M7 (`k/2`) survived on the merged code until a curve bending
toward its line was added. The PR body goes through each finding.

## Your job

Review the WHOLE unit at `b2f3ade89c` against claims 1–8 above, not only the delta, and also confirm or
falsify each adjudicated fix:

9. **MAJOR 1 is closed honestly.** On the merged code, does each path alone really certify both strut
   cells (the fix pass reverted each in turn: runs 50573073800, 50575420070, 50573098012)? Is the tie
   path's certificate sound for that pair, not a rounding read as a parting? Does the row's doc now say
   what the code does?
10. **The narrowed Negative arm is sound and not a fresh instance of the defect** (style lane §1): is
    `self_intersection_departure_side` decided, not rounded, and is "the tie's parting is decided onto the
    face side" the right condition for `Local`? Find a truly reflex tied corner that still gets `Local`, or
    a tied corner whose reflex reading is a rounding that now gets `Structural` where main or the first head
    read it. The fix pass reports no row builds a closed curve with both ends at V, so the ends reading has
    no mutant.
11. **MINOR 2–4 and the corrections hold:** the refreshed evidence is on a head equivalent to `b2f3ade89c`;
    the filed P3 and P2 rows are honest; the wedge's `second.is_none()` row reds under M4; the doc now
    states the absence test.
12. **The added `k/2` row** reds under M7 and asserts what its name says.
