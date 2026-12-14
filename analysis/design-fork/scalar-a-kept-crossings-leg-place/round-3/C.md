**Lane C, round 2.** I read A's and B's round-1 replies in full, then settled both splits from the tree at `7a3fd5cdae8`. Nothing was built or run.

**What moved me.**
- *Nothing on split 1's class.* I still file every straddle in band. What changed is the reason: the tree classes a reading by whether it carries a margin and leaves the cure to the refusal's ending. I had argued from `RayFault`'s doc alone.
- *My own first-round argument is wrong, and B has now adopted it.* I wrote that a steep two-scalar bracket "does not narrow with ε". That does not make its straddle incurable. On an ordinary edge a steep reach is about `10⁻¹⁶` m, so a straddle there means the margin sits at the band's edge, and a tighter ε decides it. The incurable case is a reach longer than the band, which is a property of the edge's parametrization and not of the bracket being steep.
- *B's check of `spline_crossings`.* The line × chart candidate is the advance's middle, so "candidate ± half its bracket" holds the bracket. I withdraw that finding.
- *Split 2.* Not moved; the tree spells it my way.

**Is my earlier argument answered?** The "no silent graze" argument is met by in band, as A and B both say. The "steep does not narrow with ε" argument is withdrawn, above.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely); nothing here needs your ruling.** A crossing a search found leaves `OnSurface::meet` as a point *with its reach*: the length in metres within which the door proved the model's crossing lies. The region path decides every question about where the crossing stands along a leg with that reach as an allowance of the margin: ahead of the start, short of the end, before or after another crossing. The section side that PR 9176 reads at every scalar moves onto the same reach. Where the allowance leaves a question open (a *straddle*), the path is set aside **in band** with its margin kept, and the walk reads its next path. That is one class for every straddle, with no flag on the reach.

**Terms.**
- *Leg*: one line or circle of a region path, from its start to an optional end. A corner is a *closed* end and a cone's apex an *open* one.
- *Candidate*: the one number the search proposes for a crossing.
- *Bracket*: what the search proved holds the model's crossing. At `f64` it is two adjacent scalars (steep) or about `2Kε ÷ sine` long (shallow). At `Interval` it is a few ulps.
- *Reach*: the edge's length over the bracket.
- *Straddle*: the margin less the reach and the margin plus the reach do not decide alike.
- *Graze / in band / blocked*: the three ways a path gives no verdict.
  - A graze keeps nothing.
  - An in-band fault keeps its margin.
  - A blocked fault is a limit, and it outranks every in-band reading when no path settles.

**The final state (agreed by all three analyses except where marked).**
- **Layer.** `geom-brep` states the point and its reach together in `CoMeeting`. The reach is zero for a closed-form crossing and for an edge's own end. `topo` owns the leg, its ends and the fold over all edges, and asks every "where along the leg" question.
- **Place along a leg** is a span: the candidate's place plus or minus the reach, scaled by the course's own bound. The bound is 1 along a line and about `R ÷ (R − r)` round a circle.
- **Start, end, `off_leg`, and the in-band window** each read both bounds of the span. Bounds that agree are the answer, with today's meanings.
- **Order.** `Crossings` already holds spans for the point-in-solid ray. The region's fold (`closest`) certifies the closest crossing on them.
- **Section side.** Read on the reach, so shallow and `Interval` crossings are read wherever they stand clear.
- **The closest hit's face side** needs no reach. Its sign is the residual's slope sign, which the door proves one-signed across the bracket. (likely)

**Split 1: a straddle is in band whatever sets the reach (likely).** One analysis would file a straddle as a limit naming the edge when its reaches are only the edge's float step, and would carry a flag on the reach to say so. I would not, for four reasons from the tree.
1. *The tree classes by the margin and cures by the ending.*
   - The standing's doc (`ladder::Refusal`) says a refusal is "ranked by its margin where it carries one".
   - `Kept::of` keeps every escalation with a readable margin in band. Only a poisoned margin is a limit.
   - What cures a reading is chosen later, by the margin's kind, when the refusal's ending is written (`Indeterminate::ending`).
   - A straddle carries a margin: the enclosure of its two bounds (`k_stats::straddle`). (sure)
2. *The flag picks the wrong cases.*
   - A steep bracket on an ordinary edge is about `10⁻¹⁶` m. Its straddle is a margin at the band's edge, and a tighter tolerance decides it. The flag would call it a limit, which `RayFault`'s rule forbids.
   - An `Interval` bracket on an edge whose parameter steps coarser than the band is a few of those same steps. Subdivision cannot narrow it. The flag would call it curable.
   - The fact that matters is whether the reach exceeds the band. The straddle's kept margin already shows that as its width. (likely)
3. *What the user sees, as the tree produces it today.*
   - In band: the face and the straddle's reading, ending "subdivide the parameter box for a tighter enclosure, or" the door's own lever, which is to move the point clear of the boundary. No tolerance is offered, because an enclosure names none.
   - Limit: "a test ray … crossed a spline edge … where the kernel could not tell which side of the edge it passes. There is no way through yet." For a coarse edge that last sentence is false: a finer parametrization, or other geometry, gets through.
   - The limit names the edge and the in-band refusal does not. If the edge should be named, that belongs on the escalation. (sure, as read)
4. *The ranking.* A limit outranks every other path's margin, on the ground that it is "true of every reading it stopped". A straddle at one path's corner is true of that path only. Filing it as a limit would hide another path's sized tolerance recourse behind "no way through yet". (sure)

So the difference is observable only when no path settles. In that case in band is the more truthful of the two, and the flag does not earn its place.

**Split 2: one bound reads zero, the other is definite. It is a straddle (sure).**
- The tree spells it so. `k_stats::straddle`'s doc lists its three cases: "Zero against Positive, Negative against Zero, or Negative against Positive". `solved::decide_reaching` answers only where both bounds read the same sign, and otherwise returns that straddle.
- A zero at a closed end means the crossing is at the corner, and it grazes. With the other bound definite, not every place in the span is at the corner, so the graze is not the span's answer.
- A graze keeps nothing, so a walk of only such paths tells the user to move the point with no reading shown. The straddle keeps its margin.
- Both bounds zero is a graze, as today. A closed-form crossing (reach zero) behaves as it does now.

**Worked example.** A spline edge crosses a ruling's plane at a sine of `10⁻³`. Its bracket is about `2·10⁻⁵` m long, nearly all of it along the ruling.
- Corner 5 µm past the candidate: the bounds are 15 µm past and 25 µm short, so this is a straddle. The path is set aside in band and the next aimed path is read. Today the path answers "short".
- Corner 50 µm past: both bounds are short, and the crossing is on the first leg.
- Corner exactly at one bound, within the band: zero against short, a straddle, kept with its margin.

**No ratified text changes.** DL5.2 gives the allowance route. `[failure.taxonomy]` and `RayFault` give the class. PR 9176's "unread" refusal (`CrossingUnread`) narrows to the composite's own case, where its walk could bound no reach at all.

**Leaves possible.** A path set aside where the model alone would decide: near the start within a few bands of an edge, and on an edge coarser than the band. The walk reads another path in both.

**Reversible.** Yes. The reach is one field and the span fold exists.

**Confidence.**
- The recommendation: likely.
- Split 1's class: likely, with its points 1, 3 and 4 sure as read.
- Split 2: sure.
- The start taking the end's rule: likely.
- The measured case being no wrong answer: likely (the other analyses' arithmetic).

## For the orchestrator

**The coordinator's three questions, from the tree.**

*What does the ladder do with an in-band reading from the `f64` rung, and is there a further rung?*
- `ray_walk::walk` is a ladder over paths (`climb`, `Answering::Any`). An in-band path is `Rung::InBand`: kept, and superseded by any later path that answers. There is no scalar rung inside the walk.
- If no path answers, `Evidence` ranks first blocked, then first in band. The refusal leaves as `RegionRefusal::Escalated(diag)`, which becomes `PointInSolidError::Escalated { face, diag }`.
- The only re-run I found is the E6 subdivision driver (`editor_core::drive`), over a document's parameter box at an enclosure scalar. `[failure.taxonomy]` row 1 says a straddling enclosure "unwinds to it and is not reported as invalid input". I did not trace whether a nominal `f64` build's `Escalated` reaches the driver or is rendered directly. The driver's docs speak of documents "that have no subdivision to run".
- What that rung would read for a coarse edge: an `Interval` bracket is a few ulps of the same parameter, so the reach is a few of the same `2.4·10⁻⁷` m steps. The straddle recurs, and box subdivision does not narrow it. This is by arithmetic, not run. It is why "steep `f64`" is the wrong name for the incurable case.

*What does the user finally see under each class?*
- In band:
  - `k_stats::straddle` builds `Indeterminate { margin: hull of the two bounds, terminal_sliver: false }`. At `f64` the hull of two value margins is an `Enclosure` (`MarginDiag::hull`).
  - `Indeterminate::reading` gives such a margin `KindLever::Subdivide`, unless it sits wholly in the zero band, where it reads "a near-coincidence" with the door's lever.
  - `ending_with` then writes "subdivide the parameter box for a tighter enclosure, or {door's levers}". `sized_recourse` offers no tolerance for an undecided enclosure.
  - `validate.rs`'s row for `S::Escalated` is `close_to_boundary`. Its pinned ending is "Recourse: move the point clearly inside or outside the face".
- Blocked: `validate.rs`'s `S::SplineCrossingUnread` row, `NOT_YET_ENDING` ("There is no way through yet"), standing `Refusal::Limit`.
- Neither uses `KERNEL_LIMIT_RECOURSE`. That is `Ending::KernelLimit`, the standing `Refusal::Unsettled`: "a coarser band or a budget may settle". A coarse edge is not that either.
- `ladder::in_band(&diag)` is false for this straddle (an enclosure that is not a terminal sliver). Its one use I found is `Undecided::of`, for `argmin_decided`, which aborts on it. `Crossings::closest` is listed as not the decided argmin, so it does not pass through there. Worth a check if `closest` is rewritten on spans.

*Is the difference observable, and does it earn a field?*
- It is observable only when no path settles, as rank and as text.
- No field. The discriminator B wants is reach against band, which the kept margin's width already carries. B's proxy (`Closing::Proved` with a rounded scalar) misfiles both directions, as in the report's split 1, point 2.

**A defect this exposes, pre-existing and not this unit's.**
- Any `f64` straddle from `decide_reaching` or `k_stats::straddle` ends "subdivide the parameter box", whether or not a box exists. For a shallow bracket a tighter ε does cure it, and none is offered. B flagged the same from the other side.
- The fix belongs in `Indeterminate::reading` / `sized_recourse`: an allowance straddle should say what narrows the allowance. It does not belong on the reach.
- Suggest a row near `the-crossing-reach-left-second-homes`. I did not file it; this lane is read-only.

**Split 2, mechanics.** `decide_reaching` returns `Positive` early when the nearer bound is positive. Otherwise it returns the shared sign, or the straddle. The leg needs a signed analogue. The rule to copy is "same sign, else straddle". B's "a bound that reads zero grazes" would need a second rule beside the door's.

**Where the three lanes now stand, as I read them.**
- A and C: every straddle in band; zero against definite is a straddle.
- B (written before seeing A's and my round-1 moves): steep `f64` straddles blocked with a flag; zero against definite grazes.
- B's ground for the flag was my own first-round sentence, withdrawn above.

**Withdrawn.** The `spline_crossings` half-bracket finding, per B's reading of `cross.rs` (`(lo + hi) / two`). I did not re-read that line. A notes `Proposal`'s doc still allows an end, so the doc and not the code may be what is loose.

**Still unchecked from earlier rounds.**
- `Along::metres` needing `Bounds` under `ScalarLanes`.
- A round leg's wrap at its start.
- Whether `Escalated` should name the edge.
- `Place::point()` and `Place::value()` being public and bare.
- The second spelling at the edge's own span ends (`Along::decide_every`'s `Neither` → `Unsettled::Reach` → blocked), which A proposes as its own unit.

**Needs Ev?** No. The class follows text Ev has already ratified, and the remaining split is settled by `k_stats::straddle`'s own doc and by `Kept::of`.
