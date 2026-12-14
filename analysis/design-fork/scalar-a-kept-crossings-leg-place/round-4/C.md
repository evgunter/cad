**Lane C, round 3.** I read A's and B's round-2 replies in full and settled the three questions from the tree at `7a3fd5cdae8`. Nothing was built or run.

**What moved me.**
- *A's tighter bound is the right destination, as a later unit.* For a steep crossing the walk already proves what is needed to say the model's root lies within `zero ÷ sine` of the candidate. With that as the reach, every straddle scales with the tolerance, and the one case the three of us kept splitting on is gone.
- *A's answer to my ranking argument is partly right.* `RayFault::Blocked`'s doc does say a limit is one "another ray might miss", so a blocked fault is per-ray by design. "True of that path only" is not a reason against blocked on its own. I drop that argument.
- *B's two findings.* A looser band reads both bounds zero, so the reading moves with the band. And the subdivision driver reads the escalation log first, so it bisects under either class. I take both.
- *Not moved on the class for this unit.* Every straddle is in band. A's own ground is "a coarser band settles it", which is the opposite of blocked's "no tolerance moves". The ladder's `Unsettled`, which A names as the exact class, ranks last and carries no margin. Blocked ranks first. So blocked is the farthest spelling of it, not the nearest.

**Is my earlier argument answered?** The ranking argument is answered as above. The other three stand: the tree classes by margin and cures by ending; the flag misfiles ordinary steep straddles and coarse `Interval` ones; and "no way through yet" is false for a coarse edge.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely).** A crossing a search found leaves `OnSurface::meet` as a point *with its reach*: the length in metres within which the door proved the model's crossing lies. The region path decides every question about where the crossing stands along a leg with that reach as an allowance of the margin: ahead of the start, short of the end, before or after another crossing. The section side that PR 9176 reads at every scalar moves onto the same reach. Where the allowance leaves a question open (a *straddle*), the path is set aside **in band** with its margin kept, and the walk reads its next path. Nothing in this needs your ruling. One follow-on does, and it is stated at the end.

**Terms.**
- *Leg*: one line or circle of a region path, from its start to an optional end. A corner is a *closed* end and a cone's apex an *open* one.
- *Candidate*: the one number the search proposes for a crossing.
- *Bracket*: what the search proved holds the model's crossing. At `f64` it is two adjacent scalars (steep) or about `2Kε ÷ sine` long (shallow). At `Interval` it is a few ulps.
- *Reach*: the edge's length over the bracket.
- *Straddle*: the margin less the reach and the margin plus the reach do not decide alike.
- *Graze / in band / blocked*: the three ways a path gives no verdict.
  - A graze keeps nothing.
  - An in-band fault keeps its margin.
  - A blocked fault is a limit no tolerance moves, and it ranks first when no path settles.
- *Coarse edge*: an edge whose parameter steps farther per float than the band. The measured fixture is one, at `2.4·10⁻⁷` m per step.

**The final state for this unit (agreed by all three analyses except the last bullet).**
- **Layer.** `geom-brep` states the point and its reach together in `CoMeeting`. The reach is zero for a closed-form crossing. `topo` owns the leg, its ends and the fold over all edges, and asks every "where along the leg" question.
- **Place along a leg** is a span: the candidate's place plus or minus the reach, scaled by the course's own bound.
- **Start, end, `off_leg`, and the in-band window** each read both bounds of the span.
  - Bounds that agree are the answer.
  - Both bounds at zero is today's zero.
  - Every other pair is the straddle.
- **Order.** The region's fold (`closest`) certifies the closest crossing on spans, as the point-in-solid ray's fold already does.
- **Section side.** Read on the reach, so shallow and `Interval` crossings are read wherever they stand clear.
- **The closest hit's face side** needs no reach. (likely)
- **Every straddle is in band.** Two analyses hold this. One files a straddle on a coarse edge as blocked.

**Why the coarse-edge straddle is in band too (likely).**
- All three analyses agree on the fact: a coarser band settles it, and a tighter one never does.
- Blocked means "a limit no tolerance moves". A reading that a coarser band settles is moved by tolerance. (sure, by the definitions)
- The ladder's class for "a coarser band may settle it" is `Unsettled`. It carries no margin and ranks *after* every in-band reading. A straddle carries a margin. Blocked ranks *before* every in-band reading. `RayFault` has no `Unsettled`, and of the classes it has, in band is the nearer by rank and by margin. (sure, as read)
- What the user sees differs only when no path settles:
  - In band: the face, the straddle's reading, and "move the point clearly inside or outside the face".
  - Blocked: the edge, and "There is no way through yet", which is false here.
- The subdivision driver bisects under either class.

**The follow-on that is yours: the door states a tighter reach for a steep crossing.**
- *What it is.* For a steep crossing the reach becomes the lesser of the bracket and `zero ÷ sine`. Here `zero` is the band's zero, and the sine is the lower bound the walk already computes to decide steep from shallow (`root_lever`).
- *Is it sound?* Likely yes, for the model's root. The walk proves three things:
  - the candidate reads on the surface within the band's zero;
  - the crossing lies on one monotone piece;
  - the sine has a lower bound over every point of that piece within the band.

  So the model's root is within `zero ÷ sine` of the candidate along the edge. Another candidate that also reads on can be twice that far away. A leg stores nothing and asks only about the model's root, so it needs the first figure.
- *It must not apply to a shallow crossing.* Shallow is defined as the case where that quotient cannot be read as a real number. PR 9181 lists "keeping main's ε ÷ sine reach" as rejected for exactly that case. (sure)
- *Is it a change to ratified text?* Yes, in its instance.
  - DL5.2's rule is "nothing is decided from an admitted proposal beyond what its check bounded". The check has two halves: inside the bracket, and on the surface within the band. The tighter reach is what both halves bound together, so it follows the rule's principle.
  - The same paragraph then names the bound: "for a crossing parameter, the enclosure's length along the edge". That sentence came in on your PR 8145, which is agent-written text you approved with one inline comment. It was written to *remove* the band-over-sine lever in favour of the bracket.
  - The tighter reach puts that lever back beside the bracket, as a second and smaller bound. It never loosens what PR 8145 gained. It does re-word that sentence and restore a mechanism that PR retired, so it is your call.
- *What it buys.* Every reach is then at most `zero ÷ sine`, which shrinks with the tolerance. So every straddle is one a tighter tolerance may decide, all three analyses agree on in band with no flag, and the measured fixture answers again. A coarse edge's real limit then shows at the door: at a tight tolerance no float reads on, and the door already refuses that as its own limit.
- *My lean.* Yes, as its own unit after this one. This unit is sound without it. It only sets some paths aside that the tighter reach would read.

**Worked example.** A spline edge crosses a ruling's plane at a sine of `10⁻³`, shallow, with a bracket about `2·10⁻⁵` m long along the ruling.
- Corner 5 µm past the candidate: the bounds are 15 µm past and 25 µm short. The path is set aside in band. Today it answers "short".
- Corner 50 µm past: both bounds are short, and the crossing is on the first leg.

The measured fixture (steep, coarse edge, end `1.2·10⁻⁷` m past the candidate):
- This unit: the reach is the `2.4·10⁻⁷` m bracket, so it is a straddle and the path is set aside in band.
- With the follow-on: the reach is about `10⁻⁹` m, and the path answers "short", which is the model's answer.

**No ratified text changes in this unit.** The follow-on changes one parenthetical of DL5.2.

**Confidence.**
- The recommendation: likely.
- In band for the coarse-edge straddle: likely.
- The tighter reach being sound for steep crossings: likely. I checked the argument but not the constants.
- It being a change to PR 8145's sentence: sure.

## For the orchestrator

**The coordinator's three questions.**

*1. Is the tighter bound sound? What does the door prove?*
- **The candidate reads on.** `walk.rs` module doc: the bracket's "middle must read ON (`spline_composite_root_on`)". That is `decide(ROOT_ON, …, band)` reading zero. So this holds for a meeting `cross` returns, not only for one that `admit_stored` stores.
- **Steep is `posed(far * root_lever(..))`.** `far` is `span_reach` (`L`). `root_lever` is the reciprocal of a lower bound on the sine "over the part of its monotone piece within the band" (`within_the_band`).
  - That part holds every in-band point of the piece: the halving discards only the half beyond a midpoint that reads past the band, and the piece is monotone.
  - So it holds both the candidate and the root.
  - Its doc states the derivation: a point that reads on has `|f| ≤ zero · divisor`, and the distance grows at least `slope ÷ (divisor · most² · speed)` per metre of arc.
- **So the root is within `zero ÷ sine` of the candidate**, in arc. Two admissible candidates are within twice that.
- **Which does a leg need?** The model's root. This is DL5.2's first route: the reader "asks its question of the model's own description, the proposal only saying where to look". Two readers at two admissible candidates each answer for a span that holds the root, so their answers cannot contradict. One may refuse where the other answers. A reader that stores needs the doubled figure.
- **Caveats, not checked.**
  - `root_lever` returns a pose quantity compared against the box. Nothing carries it out of `closed` today: `Bracket::Crossing(bisected, closing)` drops it.
  - At `f64` it is rounded arithmetic, read as real numbers by the same convention the steep pose itself rests on.
  - When the slope row is not one-signed it returns infinity. That makes the crossing shallow, so the lesser of the two falls back to the bracket.
  - For `Interval`, `posed` is always true (`!T::ROUNDED`), so every `Interval` crossing is steep, and the lever is an enclosure.
  - The conic's `Bisected` and the line's `Advance` have no `root_lever`. They keep the bracket.

*2. Faithful reading or change?*
- **Provenance.** `git log --all -S'length along the edge' -- crates/geom-core/README.md` gives `3606d1cebb7`, 2026-12-03, "[ev] DL5.2: a searched crossing's check encloses the root". That is PR 8145.
- **How it was ratified.** `work/scalar/log.md` (2026-12-04) quotes Ev: "added an inline comment; otherwise looks good". So it is agent-written text, approved in passing with one comment on a different sentence.
- **What the diff did.** It replaced "the reach along the edge" with "the enclosure's length along the edge". It also deleted the sentence on a root lying "by up to the band over the sine of the crossing angle". The log's own summary of that PR: "the band ÷ sine lever goes".
- **So:** the principle sentence admits the tighter bound, and the parenthetical and the PR's stated intent do not name it. A's `min` never exceeds the bracket, so it undoes nothing PR 8145 bought. It re-words a ratified sentence and restores a retired mechanism, and that goes to Ev. The `[ev]` PR should edit the parenthetical in place and say that PR 9181's rejection of `ε ÷ sine` stands for shallow crossings.

*3. With the tighter bound, does a steep straddle still arise, and in which class?*
- It arises only where a bound lies within `min(bracket, zero ÷ sine)` of the candidate's place. That distance is at most `zero ÷ sine`, which is proportional to ε. A tighter ε narrows it. That is in band by A's own table, row 1.
- The coarse edge at a tight ε: no float reads on, so the walk returns `Unsettled::Meter { row: ROOT_ON }` (`walk.rs`, near its line 1386). `landings` already blocks that on the edge, as the composite's own limit. That is the right home for it.
- So A's `Unsettled` argument has no case left to apply to.

**Without the follow-on (this unit alone).**
- The coarse-edge straddle exists, with the bracket as its reach.
- A: blocked, as the nearest spelling of `Unsettled`. B and C: in band.
- From `ladder.rs`:
  - `Rung::Unsettled` is "on no margin and in a way the band moves … ranked after every other kept reading";
  - `Evidence` ranks blocked, then in band, then unsettled;
  - `Kept::of` keeps any readable margin in band.
- If the orchestrator wants the exact class, the change is a `RayFault::Unsettled` variant mapped to `Rung::Unsettled`. That is a `ray_walk.rs` change of its own, and the follow-on makes it moot.

**Where the lanes stand, as I read them.**
- Agreed by all three: the reach rides with the point; `topo` decides; a zero bound against a definite one is a straddle; shallow and `Interval` straddles are in band; the section side moves onto the reach; the tighter reach is sound and desirable.
- Split: the coarse-edge straddle's class *in this unit only*. A blocked; B and C in band. A wrote before seeing B's or my round 2.
- A calls the tighter bound "optional, for you". I agree it is Ev's, and add that it must be restricted to steep crossings.

**Needs Ev?**
- This unit: no.
- The tighter reach: yes, as its own `[ev]` PR on DL5.2's parenthetical, sequenced after this unit and not blocking it.

**Carried over, unchanged.**
- A signed sibling of `decide_reaching` is needed. B's sketch in round 2 is the one to build.
- `Along::metres` needs `Bounds`.
- The straddle's ending says "subdivide the parameter box" at `f64` and offers no tolerance, even for a shallow straddle a tighter ε cures. That is a defect in `Indeterminate::reading`, not in this design. Not filed.
- `Escalated` names the face, not the edge.
- `landings`' window-middle arm.
- The leg's end is read twice on the leg-across-edge arm.
- `Place::point()` and `Place::value()` are public and bare.
- The second spelling at the edge's own span ends.
