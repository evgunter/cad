## For Ev

**Position now (likely).** This is two decisions, and the first can be
built before you answer the second.

1. **A direction drawn inside a region is read as far as that region
   runs along it.**
   - *Drawn between rays* (a wedge's middle, a probe, where a piece meets
     a plane, a parity arc's reference): the region is the segment joining
     the rays' far points.
   - *Inside a face's sector* (the end of a piece cut at a ray of another
     face): the region is that sector's far side along the ray.
   - *A nappe's centre*: the disc closing its rulings, at `l·cos α`.

   One formula serves all of these: for unit rays `ûᵢ` with arms `lᵢ` and
   weights `wᵢ ≥ 0`, the direction is `u ∝ Σwᵢûᵢ` and its extent is
   `|Σwᵢûᵢ| / Σ(wᵢ/lᵢ)`. That extent grows with every arm, and the
   direction depends on no arm, so reading it at all-below and all-above
   is sound. The 11:52Z counterexample stays answered: the arms move one
   positive scalar and never a sign. The code holds this by construction.
   One constructor makes the unit and its extent together, and
   `Dir::drawn` ("the lesser of the parents") goes.

   Each decision is then levered at the lesser of its two operands'
   extents, as built.
2. **Separable: a direction against a face's plane.** I recommend that
   where the direction lies over the face's sector, its side of the plane
   is read at the lesser of its own extent and that face's far side along
   it. A direction decidedly outside the sector keeps its own extent.
   Leaning, **likely**; the other designer leans the same way.

The build's rule is a clause your question on PR 7634 struck. `82762ba6bc`
wrote "has no extent of its own and takes that lever". `7a2fc7f949`
replaced it with "reads the extent it is used over". The 11:52Z ruling
put the struck clause back as `Dir::drawn` (verified by
`git log -S'takes that lever'`). So the build departs from text you
already corrected, and the approved text did not fail.

**What moved me.**
- The other report found the struck clause, and that settles (3) below.
- The trace confirms the first body's mechanism. It also shows the
  second body is not a lesser arm at all: it is how a probe is drawn,
  which my first report did not see.
- I withdraw my first report's claim that the base's piece ends always
  sat on the wedge's chord. The trace's second body has a base piece end
  at the long edge's own far vertex (0.3).

**(1) A cut. Disagreement narrowed; I still hold my version, likely.**
A cut is a ray of one face lying inside another face's wedge `W`, where
`W`'s pieces are split. We agree on these points:
- Its unit is the ray's own; nothing needs drawing.
- The build's `min(r, a, b)` is the first body's fault.

We differ on its extent as a piece end. The other report reads the ray's
own reach. I read `W`'s far side along it. The ray, as a ray, keeps its
reach everywhere it is read as itself (`closes`, the rays loop). As the
end of a piece of `W`, though, every verdict on it is about `W`'s face,
which runs along it as far as `W` does:
- A ray longer than `W` would claim `W`'s piece past `W`'s end.
- A short ray across a large `W` would bring the tables' class back,
  with the short ray in place of the short bound.

The second body separates the two readings (below). The first body does
not.

**(2) The cap. Agreed that it is a separate decision with its own
consequences, measured apart. I keep the lean to the cap (likely).**
- Without the cap, P1 reads `Out` and `Inside` for one direction against
  one sector, at two extents.
- An edge is given an extent although its line is exact, so "the plane
  is exact" does not justify the asymmetry.

**(3) The sentence. I now agree it is your decision, not a
clarification.** As written, "that same part" admits the lesser the
build took. Changing it rules that reading out, so it is a design
choice, and the cap is new content.

**The first body, worked from the trace (post height `h = 1e-3`).** The
one refusing decision is the turn between the box edge `r` (arm 0.3) and
a cut `x` in the wall's sector. The unit quantity is −1.0541e-6.
- *Head:* `x` inherited the vertical edge's arm, 0.001. The reading is
  −1.05e-9, in band, so the body is refused.
- *Base:* the cut point was on the wall wedge's chord at 1.599, drawn in
  to 0.3. The reading is −3.16e-7: Negative.
- *Under (1):* `x` lies 3.3e-7 off the arc's tangent toward the vertical
  edge, so `α ≈ 1` and `β ≈ 3.3e-7`. Its extent is
  `1/(1/1.6 + 3.3e-7/1e-3) = 1.599`, the base's number. The lesser with
  `r` is 0.3, and the reading is −3.16e-7: **Negative, as the base, at
  every `h` in the table.** The other report's rule also gives 0.3 here.

**The second body (Corner#135, lift 3e-8, short edge ×10), worked from
the trace.** This is what it means for how a probe is drawn.
- *The refusals:* 238 of 242 are `link_plane` sides of a sliver piece's
  middle and ladder probes. The sliver lies in the seat's bottom face,
  between the long box edge `e` (unit (−1, 0, 0)) and a cut `c` a lift
  away. The probes are unit interpolations hugging `e`, read at 0.3
  against the box's own face planes, which contain `e`. The unit
  quantities reach about 3.2e-8, times 0.3, giving at most 9.7e-9: in
  band. The base's probe was the midpoint of the segment from `e`'s far
  vertex (0.3) to `c`'s point at its own distance (about 1.6). That point
  leans to the far end, and its offset is about `0.8·(c·n)`, about 5e-8:
  decided.
- *Which direction the probe is:* any direction strictly inside the piece
  is a valid probe. The ladder chooses only how often a piece refuses.
  The probe is read by the far point it stands for: the segment's point
  along it, not its parents' lesser times a unit.
- *Under (1) with my cut:* both ends of the sliver are piece ends of the
  bottom face, each at that face's far side along it, about 1.6 (1.1 even
  in mid-wedge). The middle `unit(ê + ĉ)` then has extent about 1.6 and
  reads about `1.6 × 3.2e-8 ≈ 5e-8`. **Decided where the base decided,
  about five escalation widths clear (likely).**
- *Under the other report's cut:* the end `e` is at 0.3, the span along
  the middle is about 0.5, and the reading is about 1.6e-8. That clears
  the escalation width of 1e-8 thinly, and possibly not after the slack.
  This is the case that separates the two cut rules.
- *A sound option, if a margin is wanted:* weight the probe by the ends'
  arms from below, the direction of the segment's midpoint. That is one
  fixed direction, so 11:52Z does not reopen. Not needed for these bodies.

**Which bodies this answer newly refuses against the base.** The lane's
suite differential is 0 moves; these are classes the suite does not hold.

*From the drawn direction's extent alone (part 1, can be built now):*
- **A probe or middle of a piece beside a short bound, read against a
  plane through its long end.** The base's segment midpoint leaned to the
  long end. A unit-weighted probe reads at about twice the short arm.
  This can refuse where the base decided when the short bound is within
  about ten escalation widths of the vertex. With my cut rule this arises
  only at real bounds (a corner's short edge), not at cuts. The
  arm-weighted probe above removes it. (likely)
- **Nothing else.**
  - Deep middles of wide wedges and the nappe's axis read where the base
    read; they are new only against the head.
  - A cut read at its sector's far side where the base had the ray's far
    vertex reads farther out. That can only turn a base Zero into a
    decided sign, never a decision into a refusal.

*Only from the cap (part 2, waits for you):*
- **A direction lying over a face, within band of the face's plane along
  the face's whole far side, and off it only past the face.** The base
  and the head read it off the face. The cap reads it on the face, so
  the result is `Degenerate` or coincident in `sectors_material`, or `On`
  in a material reading. Example: a 0.3 m edge running up a wall 1e-4 m
  tall, its tip under 3e-5 m off. Probe P1 is this class (Out becomes On).
  At the band, that edge is on the face.

**The sentence (`crates/geom-core/README.md`, "The consumed extent").
Your sign-off.**
- Before: "A direction drawn between them has no extent of its own, and
  a verdict on it reads the extent it is used over: that same part, or
  the face the direction lies in."
- After, part 1: "A direction drawn between them has no extent of its
  own, and a verdict on it reads the extent it is used over along it: as
  far as the region it is drawn in runs along it — between two
  directions, the segment joining their extents' far points; inside a
  face, as far as the face runs along it — each read from below and from
  above."
- Added, part 2, signed separately: "A verdict on a direction's side of
  a face's plane, where the direction lies over the face, is levered at
  the lesser of the direction's extent and the face's along it."

## For the orchestrator

- **Reconciling with A.** Same formula (A's span is my chord). Same
  constructor discipline. Same nappe. The cap is separable and both lean
  to it. The sentence goes to Ev. One difference remains: a cut's extent
  as a piece end (`W`'s far side, against the ray's own reach).
  - The second body's trace is the deciding row. Under A's cut the 3e-8
    reading is about 1.6e-8 against an escalation width of 1e-8, before
    slack. Under mine it is about 5e-8.
  - Recommend the lane measure both on Corner#135 and on a short ray
    lying across a large face.
- **Unchecked: the face's far side along `e` in the second body.** I took
  about 1.6 (A's `min(0.3, 1.6, 1.6)` gives both of the wedge's bounds
  at 1.6). It is 1.1 if `e` sits mid-wedge. Either decides.
- **Unchecked: the base's piece end.** The trace has it at `e`'s far
  vertex, not on the chord. The trace does not say which base path put it
  there, so "the base read on the chord" is true of the first body only.
- **A's off-question points I endorse.**
  - `crosses` calls `meet` on same-signed offsets, which extrapolates.
    The constructor must refuse it.
  - `zero_over` should use the chord clearance.
  - `bound_side::first_order_as` takes the cap question too.
- **The trace's point 4.** The nappe's axis lies in no face, so
  "inside a face" does not cover it. That is why the after-sentence leads
  with "the region it is drawn in": the axis is drawn inside the disc
  closing the rulings.
