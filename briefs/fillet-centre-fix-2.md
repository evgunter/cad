(ONEROUND orchestrator) The fillet fork has closed. After four more rounds, three designers agree, and PR 9013 is back with Ev on one question. Its body is the specification. This message is what changes for your unit (branch `oneround/fillet-centre`). Merge main first, and push once when the pass is done.

**What Ev is asked.** Should one sentence go into geom-core's "Float rounding", after PR 9181's crossing-root sentence? It is on PR 9013's branch at 859e9cff1ad. Its first sentence (a tangent joint claims nothing along the body's curves, and what is decided from it is asked with none of its lever in it) stands under either answer. Only the second sentence, the half-turn refusal, waits on Ev. So build all of it now, and keep the half-turn refusal as one separable commit that comes out if Ev answers no.

**Under both answers:**
1. The centre is placed by `Circles` (by the product form on line × arc). `LEVER_ULPS`, the least-lever law, its tripwire and `FilletOffsetLeverTooShort` go. ρ is classified once per circular leg, and ρ within its band refuses. All as before.
2. **Fit is re-posed pointwise. This replaces `min(R, |ρ|)·Δθ`.** Fit's margin is how far the fillet's arc would move if the fillet ended exactly at the leg's end.
   - **Sweep under a quarter turn:** take the fillet tangent to this leg at its end A, with centre P_A = O + ρ·(A − O)/R on an arc leg, or P_A = A + n·r on a straight leg. The margin is its clearance from the other leg: |P_A − O_other| − |ρ_other| on a circular other leg, or P_A's distance from the offset line on a straight one. No crossing enters it.
   - **From a quarter turn up:** the distance between the two centres (today's margin). The two readings agree at a quarter turn.
   - **Zero:** emit the fillet tangent at the anchor, with its other joint at its foot on the other carrier. Do NOT keep the crossing's centre and move the joint onto the anchor. The "within ε of the asked one" claim relies on this.
   - **In band:** refuses and drops nothing. **Apart:** the side is read at the stored joint.
3. No verdict reads a joint's place along its leg, or the centre's place along the offset curves on the small-sweep side.

**Under "yes" only (one commit):**
4. The half-turn refusal. After the crossing arm, read only where the joint normals oppose (or by a margin with no side test; see below): the crossing's conditioning is decided through the one `Tolerance` door, in `least_turn`'s shape. A result that is not positive refuses, with one typed reason on both doors (arc × arc and line × arc): "the fillet turns so nearly a half turn that its legs do not place it". The recourse names the largest radius that fits (which builds, through the decided-tangent arm) or a radius well below it. It is a corner entry; the path doors relay it.
   - **Form and factor.** The arc's middle moves by the two legs' roundings summed, over 2·cos(sweep/2). Prefer a margin on cos(sweep/2), which needs no side test and cannot refuse at a small sweep. Settle the factor of two (one leg's rounding or both) in one place, against `least_turn`'s own `2·arm`, and say which you took. The class Ev is told runs from asin(box/reach) to twice that.

**Rows to pin:**
- the review's small-sweep six-frame rows: one verdict in every frame;
- a 6° fillet on an outside tangency, showing the fit window K·ε·R/(min(R,|ρ|)·s) (wider than main's K·ε by 1/s);
- the small-sweep side: the half-turn margin stays positive;
- the half-turn lens row from the review: refuses typed (under "yes");
- the decided-tangent arm at the half turn: the largest-fit radius builds.

Do NOT pin a row that expects the review's 3.78 ε case to vanish. The pointwise fit bounds the arc's movement, not the refused run's distance from the circle, and from a quarter turn up its window equals today's.

**Open points to settle and report:**
- which side of the line of centres the anchor's fillet lies on;
- whether line × line fillets carry the half-turn lever through `Line2::meet`;
- the reach sign (P's side of the line from O through the corner) on the small-sweep side, where the corner slides with the centre;
- fit at `Interval`: the same reading, generic over the scalar (DL5.2 wants a reading the same at every scalar).

**Text that lands with the code:**
- `crates/profile/README.md`: the refusal envelope gains the half-turn refusal; fit's margin is restated; "Enclosing tangency" takes the class as stated in PR 9013's body ("What newly refuses against main").
- geom-core DL5.2's list of sine-free questions gains fit's, as today's means.
- Rewrite the tracker row `work/profile/two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate.md` on three points: a body exists; main's gate covered it; only the half-turn side moves the loop.
- Update your item's "The state to build" to match.

Report the head sha, the rows, the newly-refused tallies against main, and your answers on the open points. The unit merges only after Ev answers PR 9013.