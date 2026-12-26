# Designer B: which side of its loops a face lies on, and where the loops run in the chart

## Recommendation

**A face's lift answers both questions, and nothing else does.** The lift (`topo::pcurves::Lift` for a loop, `FaceLift` for a face's loops in one sheet) already says where the loops run. It gains one reading, `FaceLift::side`, which says whether the face is what its loops enclose there. Tier 3, the embedding walk's window and the face covers all ask it. Code below `topo` is handed the placed chain and the side, and derives neither.

*Reason:* the side is a function of the placed loops and the face's sense bit, so its home is where the loops are placed. `topo` already has a reader of that shape, which obeys the ratified rule for loops, needs only `T: Decide`, and reads curved rims: `spline_trim::chart_side`. Today it is only the last of check 6's three readers, and the window does not ask it.

Confidence: **sure** that there should be one reader and that it reads the lift; **likely** that check 6's two earlier readers can go entirely (one count is owed, below).

## Premise check: what the rows say that is no longer so

1. **"The lane is the only reading of a cylinder face with a curved rim" is out of date.** `chart_side` now reads cylinders, cones, spheres and spindle sheets (`TrimChart::revolved`), as well as splines. It is bound on `Decide`, as the window's helpers are. So the window row's main obstacle, carrying the quadrature bound through every caller, is gone, and so is its proposed home in `props`.
2. **Check 6 has three readers, not two.** For an analytic face it takes the first that answers of `boundary_material_sign_holding` (closed form), `quad_lane::material_sign` (quadrature) and `chart_side` (a point that the loops wind round). `[one-way.readings]` allows stages that together prove one rule, and forbids "a method that decides a different rule, reached because the first declined". These are different rules:
   - The first two hold a mean width `2A/P` against the band. `chart_side` asks what `[topology.operators]` ratifies (Ev, PR 10034): read wherever no movement under ε could reverse the turn, and nowhere else. A patch 5ε wide is in band for the first two and is read by the third.
   - A loop that crosses itself has a net area, so the first two can answer. `chart_side` can call it `NoOneRegion`, but is not reached.
3. **The window's reading (`cover::stretches::area_sense`) is a fourth rule**: the bare sign of the area, with no band. It also reads turns that the ratified rule leaves unread. `bounded_side_loops` is now `is_bounded_side`, and serves every periodic chart, not cylinders alone.
4. **A fifth is `geom_brep::props::is_rest_of_torus`**, whose doc defends there being three such readers. The one it names in `cover` differs from it only in which trims it reads and what it does when unread.
5. **The rotational lane is already handed lifted images** (`quad_lane::rotational_face` calls `lifted_images`). What it repeats is the *counting*: `Junction::turns` takes the nearest whole turn at each joint, and `edge_branch` counts turns inside an edge. After lifting, the first is zero except at a chart singularity and at the closure of a winding loop, and the lift holds both integers. The second is zero for any certified projected image, since `projected.rs` proves it one continuous branch. It is non-zero only in hand-made rows (`swap_rows/framed.rs`).
6. **`walk_loop` is not a rival reader in tier 3 for most faces.** Tier 3 reaches it only for a spindle sheet's apex (`one_region::sheet_apex_side`). Its main caller is import, before a body exists, and that has its own row: `work/importgate/import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave.md`.

No wrong result on a finished body was demonstrated; I read code and ran nothing.

## What the side means

Material is on the left of every loop, seen along the outward normal (`[topology]`). So loops and sense bit together *define* the face, and there is no third fact to find. The question with content is: **is the region on the left the one the loops enclose in the chart (`Inside`), or the rest of the surface (`Rest`)?** The chart decides what `Rest` means:

| Chart | `Rest` would be | So |
|---|---|---|
| cylinder, cone, open spline | unbounded, or past the chart's end | no face; the bit is wrong |
| sphere, spindle sheet | a region holding both poles inside | no face, since a pole in a face is a vertex of it (`[topology.tiers]`), and the lift then runs along it |
| ring torus, spline closed both ways | a legitimate face | the bit is information, and C12 says so |

Two cases have no answer from one face's loops: a loop through both poles closes under either bit (its turn at a pole is taken by the bit), and a band between two rims on a torus. The neighbours decide those (the seam region and its cover count), as C12 ratifies. The reader must name them, not guess.

## The final state

```rust
/// Which region of its surface a face is, against what its loops enclose in the chart.
pub enum ChartSide { Inside, Rest, Unencoded(NoSide) }
impl<T: Decide> FaceLift<T> {
    pub fn side(&self, body: &Body<T>, band: Band) -> Result<ChartSide, CurvedSideWhy>;
}
```
(Names and exact arguments are today's means. The reader measures clearance in space, so it needs the edges as well as the images. It must not wait on ring placement, which can refuse where the side reads: `chart_side` counts over period copies, and needs none.)

- **One rule, in stages.** The rule is `[topology.operators]`'s. The point search is the proof. An area past what a movement under ε can change may run first, as the planar reader `loop_winding::turn` does. `area_sense`'s enclosure is the natural material for that stage, once it is held to that bound in metres and not to zero.
- **It gains the torus** (`TrimChart::revolved` returns `None` there today) and the spline closed both ways.
- **Tier 3** maps the answer. `Inside` passes. `Rest` is `CurvedSenseInverted`, except on a doubly closed chart, where it is today's `TorusFaceOutsideItsLoops` until the embedding gate retires that limit; a loop that runs a seam stays inverted. An error is `CurvedSideUnread`. `Unencoded` goes to the seam region.
- **The window and `chart_boundary`** use the loops' hull where the loops close and the answer is `Inside`, and otherwise what they use today (the latitudes where loops wind, else the whole turn), an error included. That is the row's "two postures": one three-way answer, two consumers. It does not need two readings.
- **Which poles a face holds** (`cover::poles_held`) follows from the lift's windings and this side. `held_poles` serves only the lane's side reading and goes with it.
- **The quadrature lane takes a placed chain**: each image, the turn at each joint, the loop's winding, and the side. It keeps checking that consecutive images meet within their slack, which is a residual and not a count. `Junction::turns`, `edge_branch` and the count in `loop_lifts` go. An edge whose integral and ends disagree by a whole turn becomes a refusal, no longer compensated.
- **Deleted:** `rotational_material_sign`, the `boundary_material_sign*` family as a decision, `is_rest_of_torus`, and `area_sense` as a decision. The area formulas stay where they measure area. The props door's `seam_refusals`, which also calls the family, asks the lift.
- **The spline flux lanes** (`quad::trimmed`'s `Winding`, `quad_lane`'s `Turn`) take their orientation from the same answer, which closes the third row.

**What it makes impossible.** Two readers cannot put one face on two sides, or one loop on two branches: the integers and the side exist once, and code below `topo` has no way to form its own.

**Worked example 1 (side).** A torus patch bounded by one closed loop, with a plane's section among its edges, and its bit turned. Today `is_rest_of_torus` cannot read that edge, so tier 3 passes the face with either bit (stated in `torus_rest_finding`'s doc). The lane measures the rest of the torus. The window reads the same loop by its area (`stretches::is_rated` admits a spiric's image, the usual such section), can find that the face is not its bounded side, and then keeps the whole turn. So one part of the kernel reads what the gate cannot. Under the proposal the gate gets the window's knowledge, and refuses the face by name.

**Worked example 2 (position).** On a torus of radii 3 and 1 the whole area is `4π²·3 ≈ 118.4`. The lane knows a face's area only up to multiples of that, and keeps every multiple that lands in `(0, 118.4]`. For a loop whose area enclosure still straddles zero, both "almost nothing" and "almost everything" survive. Given the side, the multiple is known before any quadrature.

## Alternatives

- **A. One door in `props`: closed form, else quadrature (the row's own proposal).** Loses. It puts a quadrature and its scalar bound into every window; it refuses the torus; it keeps the mean-width rule, not the ratified one; and it places loops below the crate that owns their position.
- **B. Read no side outside the gate; trust the sense bit.** The closest rival. On a finished body, a loop that closes on any chart but a doubly closed one *must* be `Inside` (table above), so the window could ask only "does it close?". Loses on two grounds. The torus still needs the reading. And covers and windows are also read on bodies the gate has not passed: the boolean's working copies, and tier 3's own checks. There the shortcut presumes what is being checked. It would be a sound optimisation inside `side`, never a second rule at a call site.
- **C. Keep separate readings and document their postures (today).** Loses. The difference in posture is what a consumer does with "undecided", which one three-way answer already carries.
- **D. Store the side on the face.** Loses. It is derived from the loops and the bit, so it would be a second copy to keep in step. Keeping it as a finished body's *fact* (`rest_facts`) is a cache, and is fine if cost asks for it.
- **E. Move the lift's core below `topo`,** so import and the lane build chains themselves. Not recommended now. The lane needs only to receive a chain, and import is better served by its own row. If that row finds that import must read a side before a body exists, this is the coherent way, and nothing here blocks it.

## Ratified text

- **`[one-way.places]`, the row "A loop's position in its face's chart".** Provenance: added by commit `ccd4828d6d4` (PR 6900), agent-written, carrying out the plan Ev approved on PR 6851 ("i think this plan is good"). Proposed:
  > | Where a face's loops run in its chart, and which side of them it lies on | its lift, today `topo::pcurves::Lift` and `FaceLift` | [edges], [topology.operators] |
- **`[topology.operators]`, "Which way a loop turns".** Its principle needs no change. Its means name planes and cylinder walls; add one sentence: "On a curved face it is read in the face's lift, and code that holds no lift is handed the answer." (Ev approved this clause on PR 10034: "looks good!".)
- **C12 (`crates/geom-brep/README.md`)** stands. "No loop of a torus's face says its side" is the table's third row. Retiring the seam region's pole read is a separate question with its own row (`the-cover-census-may-subsume-the-seam-regions-pole-read`).

**The question for Ev:** *may a face's lift be the one place that says which side of its loops the face lies on, with everything below `topo` handed the answer?* The rest is implementation.

## Order of work (sequencing only)

1. `FaceLift::side`, from `chart_side`, with the torus added; the window, `chart_boundary` and `poles_held` ask it.
2. Check 6 and `seam_refusals` ask only it; the two earlier readers go.
3. The lane takes placed chains and the side; then the spline lanes.
4. Import, on its own row.

**Before step 2, count** the sound faces in the fast sets that the closed form or the lane reads and `chart_side` alone does not. The point search is not proved complete (its module doc says so), and PR 11204's counts were taken with the earlier readers in front. A non-empty count means the area stage is needed first; it does not mean the old rules should stay.

## Confidence

- One reader, on the lift: **sure**. Scalar bound no obstacle: **sure** (signatures read).
- The mean-width readers decide a different rule from the ratified one: **sure**.
- `edge_branch` is always zero on certified images: **likely** (from `projected.rs`'s sector proof; not traced for a spiric's wall image, nor run).
- `chart_side` extends to the torus without a new idea: **likely** where every loop closes; **unsure** for bands, which stay `Unencoded`.
- Cost in covers: **unsure**. `stretches.rs` says a face's cover is read very often, so the area stage or a kept fact may be needed.

## For the orchestrator

- **Live overlap.** `work/scalar/a-ball-drilled-through-its-seam-less-a-wedge-over-both-poles-refuses-since-check-6-reads-its-side.md` (P0, 2026-12-26) is being fixed in `chart_side`'s both-poles rule. Its cause, by that row: an edge the face has on both sides makes the loop pass a pole twice. The one reader should count pole passages with such edges dropped. Land that fix first and build on it.
- **Brief errors:** `bounded_side_loops` no longer exists (`is_bounded_side`); check 6's third reader is missing from the brief and from both P1 rows.
- **Stale text, not filed by me:** `chart_side`'s doc says the trimmed flux lane reads its orientation uncertified, while `a-loops-signed-chart-area-is-read-in-three-homes` says that lane pays its lunes and pads. `is_rest_of_torus`'s doc argues for three readers, and should go with it.
- **Not checked:** nothing was compiled or run; the claims about which bodies reach which reader are from reading. I did not read PR threads, only the program log's quotations of Ev.
