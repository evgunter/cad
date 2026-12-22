# Unit brief (re-scope): a crossing's side of a trim edge, as main stands

You stopped on a false premise, and your measurement is the ground for this re-scope. It is the last section of the row file (`a-spline-crossing-on-a-trim-edge-within-its-reach-refuses.md`, branch `cbcdfe5326`).

- **Branch.** Keep `scalar/a-crossings-trim-side-is-asked-of-the-curve-against-the-edge`. Merge main into it, and open the PR against `main`.
- **Read with this brief.** The first brief (`a-crossings-trim-side-is-asked-of-the-curve-against-the-edge.md`) still holds where this one does not replace it.

## What main gets wrong, by the ruling

DL5.2 (PR 9181): the side is asked of the model, "whether the curve comes within the band of the trim edge". Main reads it at the crossing's point alone. So main is wrong in two places:
- **#8145's example** (sine 1e-3, the curve 0.5ε over the edge, the root 500ε inside): main reads `In`, the ruling reads it on the edge.
- **The curve 1.5ε to 9ε over the edge:** main reads `In`, the ruling refuses as unresolved at the band.

## Your two questions, answered

**1. Where `meet` cannot read the edge and the crossing's own point reads on it, the point answers.**
- The stored point is a point of the curve, in the root's stretch (the part of the curve within the band of the surface around the root, inside the bracket). Its reading `OnEdge`/`OnVertex` is the model putting the curve within the band of the edge, with no sine in it. So the root and the edge are one meeting, at that point, and the body is split there, as today.
- The other direction does not hold: a point reading `In` does not show the curve apart from the edge, because #8145's curve reads `In` at its point.
- So the reading is, in this order:
  - **(a) The point reads on a boundary member:** that is the meeting, as today.
  - **(b) Within the band:** the curve, over the root's stretch, comes within the band of a boundary member (the boundary pass, `face_boundary` → `FaceBoundary::located`, or `meet`). The meeting it finds is the answer, and the body is split there.
  - **(c) Apart:** the pass shows the curve's stretch decided apart from every boundary member. The side is read at the stored number (`In`/`Out` as the point reads).
  - **(d) Neither:** refuse, typed, as unresolved at the band. This includes a member `meet` cannot read (your `cpair` row's `Interval` exhaustion) when the point did not read on it.
- On your counts, this keeps the rod crossings and the `Interval` landings that read `OnEdge` today.
- The `cpair` row is **not a blocker**. Count what (d) newly refuses because of it.

**2. `joined_on_face` is out of this unit.** SPLICE holds the same event as an open design question (`work/splice/a-joined-runs-boundary-meeting-is-not-read-as-its-event.md`, `design: true`). Leave `joined_on_face` as main has it, and say in the PR body that it is left for that row.

## The final state

1. **Both callers of the trim side read (a)–(d):** `face_crossings` (the `(OnSpan::Inside, MeetingKind::Cross)` arm) and `reduce`'s `meeting_on_rim`. What `placed_within_reach` still carries afterwards, and for whom, is said; if nothing, it goes.
2. **"Over the root's stretch" is read by the model.** On a spline an unread member's window is the whole span, so the "near" cannot come from the window. Read only the part of the curve within the band of the surface around this root.
   - If you prefilter edges for cost, the filter may only skip a member decided farther away than any point of that stretch.
   - It may not decide by a length with the crossing's sine in it unless the length is a conservative bound, said so at the site.
3. **Rows:**
   - #8145's example reads `OnEdge` at `f64` and `Interval`, for a line and a straight cubic;
   - 1.5ε, 5ε and 9ε over the edge refuse;
   - 0.5ε under and 15ε over read as the ruling says;
   - a mutant that skips (b) reds the #8145 row, and one that reads (c) at the point alone reds the 5ε row;
   - `a_spline_crossing_on_the_trim_reads_the_edge` re-baselined with its reason.
4. **The geom-brep README's `curve_face::Stored` paragraph** is re-worded to what the code does, as the first brief says.

**Not this unit:** PR 9147's root pose and stretch, which stay until the siblings land; `joined_on_face`; span ends; two close roots; DL5.2's text.

## Measure before landing

- **The refusal zone, completed:**
  - `demos/wild`, the slow sets, ε 1e-6, and the rest of `demos/tour` (its gallery, `eps_regression`, the whole-study drive);
  - the exact oracle on the 56-band body (PR 9147's review rows).
  - Name every row whose answer moves.
- **The cost:** the boundary pass per strict crossing, in a release build, over the tour and `wild`, before and after.
  - Run it only where (a) did not answer.
  - If either suite's wall time grows by more than 10%, report before landing.

**Stop and report** if:
- (b) or (c) cannot be read over the root's stretch without a new type outside `topo` and geom-brep's `curve_face`/`curve_pair`;
- the refusal zone holds more than 5% of the tour's strict crossings.

**Review tier.** DUAL, letter H, as before.
