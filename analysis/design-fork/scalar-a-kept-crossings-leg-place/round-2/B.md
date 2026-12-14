**Lane B, reconciliation round 1.** I read A's and C's reports in full. I also read the rules that decide the straddle's class: `RayFault` and the walk in `ray_walk.rs`; the ladder's `Evidence`, `Kept::of` and `Refusal` in `geom-core/src/ladder.rs`; and DESIGN `[failure.taxonomy]`.

**What moved me.**
- **C was right about steep brackets.** A steep `f64` bracket is two adjacent floats. It does not narrow with ε, and at `f64` there is no narrower box. In round 1 I filed every straddle as `InBand`, citing `InBand`'s clause "an enclosure … which only a narrower box could". That clause does not cover a steep bracket, so a steep straddle is a limit.
- **The ratified taxonomy settles `Interval`.** `[failure.taxonomy]` row 1 says "a straddling `Enclosure` is generally curable by subdivision … a curable indeterminate unwinds to [the driver] and is not reported as invalid input". So an `Interval` straddle must stay an escalation. A and C both file it `Blocked`, which would stop the subdivision driver at a limit.
- **A's point that a crossing shallow to one family of legs is steep to the other.** It strengthens setting the path aside and reading the next one.

**What still stands.**
- **A shallow straddle is not a limit.** The band bracket shortens with ε. `RayFault`'s rule ("a reading a tighter ε could decide otherwise is never `Blocked`") forbids filing it `Blocked`, and so does DESIGN's "`Limit` … no tolerance moves". A's case for `Blocked` ("no tolerance moves the bracket at `f64` (steep) or at `Interval`") does not cover the band bracket. C names the same fact and leaves it open.
- **The measured case shows no wrong answer.** Neither report contests this; both call today's answer the candidate's, not a wrong one. It changes the urgency, not the design.

**What each class does, by the tree's rules.**
- To the walk the three classes are alike: the path is set aside and the next one is read.
- They differ only when no path settles:
  - `Blocked` ranks first. Its refusal is `SplineCrossingUnread`, which names the edge.
  - `InBand` keeps its escalation. The user sees `Escalated` with a sized tolerance recourse.
  - A graze keeps nothing. If every path grazes, the walk ends in `RayExhausted`, and the user is told to move the point.

So the class follows what would cure the straddle, and the door already records that.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely).** A searched crossing should reach the region path as its point *with its reach*: an upper bound, in metres, on how far along the edge its proved bracket runs. The path then decides every question of place with the reach as an allowance: ahead of the leg's start, short of its end, and which of two crossings comes first. The co-surface arm (`OnSurface::meet`) reads a meeting's section side the same way, not at each scalar of its bracket.

Where the allowance leaves a decision on both sides (a *straddle*), the path is set aside and the walk reads its next path. What the straddle is kept as follows what would cure it:
- **Shallow `f64` crossing:** kept in band, because a tighter tolerance shortens its bracket.
- **`Interval` crossing:** kept in band, because subdivision narrows it.
- **Steep `f64` crossing:** a limit naming the edge, because only a better-parametrized edge cures it.

This applies DL5.2 ("carries the check's bound as an allowance", ratified on PR 7641) and DESIGN `[failure.taxonomy]`. No ratified text changes, and nothing here asks you for a ruling.

**The premise, corrected.**
1. **The measured case shows no wrong answer.** (Sure for `far_spline`, by arithmetic; likely for the leg fixture, which I did not see.)
   - The bracket's other scalar is not a crossing the door could have stored. At the rows' slope it stands 2.4·10⁻⁷ m off the ruling's plane, 240 zero bands, and the storing door's check refuses it: its point must read on the plane.
   - The model's root is about 10⁻⁹ m from the candidate, so the candidate's "short of the end" is the model's answer.
   - The case is special because the edge's parameter, near 10⁹, steps 2.4·10⁻⁷ m per float, which is coarser than the band. On an edge whose parameter resolves the band, a steep bracket is about 10⁻¹⁶ m long.
2. **The real exposure is a long enclosure, and today none reaches the leg.** (Sure.)
   - A shallow `f64` bracket is about 2Kε ÷ sine long: 2·10⁻⁵ m at a sine of 10⁻³. It lies almost wholly along the leg.
   - PR 9176's section side refuses every bracket a few scalars do not cover. That is every shallow `f64` crossing and every `Interval` composite crossing.
   - So the leg's defect is latent, behind a refusal that is itself too broad (filed at P2). The two readers decide on one enclosure and are designed together.
3. **The defect is a type.** (Likely.)
   - `CoMeeting` is a point, so the enclosure is dropped as `meet` hands it on.
   - Every reader after it therefore reads the candidate alone, by construction: `landings`, `offer`, `Leg::place`, `off_leg`, `Crossings::push`.
   - The reach is a bound, and DL5.2's first table row lets a bound travel as an `f64` allowance. So reading at each scalar (`decide_each`) is not needed, and neither are PR 9176's two framings of the fork.
4. **The leg's start is no safer than its end.** (Likely.) The boundary pre-pass clears the query by the band across the edge, and a shallow reach runs along the leg about that distance over the sine. The start takes the same rule.

**The final state.**
- **Who does what.** `geom-brep` states the enclosure, and `topo` asks the question.
  - `CoMeeting` holds its point and reach as one value, with no accessor that gives the point alone.
  - The reach is `Proposal::along`'s arc. It is zero for a closed-form root or an end's meeting.
  - The reach also says whether it is the edge's own parameter step: a steep bracket at a rounded scalar (`Closing::Proved`).
  - Only the region knows the leg, its end's kind and the path, so only it asks about them.
- **A place along a leg is an interval:** the point's place plus or minus the reach's image on the course.
  - Along a ruling, the image is the reach itself.
  - Round a circle, it is the arc the reach subtends, about `R ÷ (R − r)` times the reach. Past that, the reading refuses.
- **Each decision reads both bounds,** as it reads a place today:
  - two bounds that agree are the answer;
  - a bound that reads zero grazes, as a zero does today;
  - a bound in band is kept in band;
  - definite bounds on opposite sides are the straddle, classed below.

  One rule covers the start, a closed corner, an open apex, `off_leg`, and `landings`' in-band window, which today is read at its middle.
- **Order.**
  - `Crossings` decides the gap between two crossings with both reaches as its allowance, and certifies the closest crossing that way.
  - A tie grazes, and a straddle is classed below.
  - The struct already holds spans for the solid's ray. The region's `closest` is its one fold that ignores them.
- **Section side.** `meet` decides each section margin (a distance, a dot product or a height) with the reach as its allowance, and classes its straddles by the same rule.
- **Not in this class: the side read at the closest crossing.** Its sign is the residual's slope sign against the leg's plane, which the composite proves one-signed across the bracket. The degenerate case is a torus crest parallel, whose plane is tangent to the surface. The walk grazes a tangential crossing there.

**What a straddle is.** The rules are `RayFault`'s "a reading a tighter ε could decide otherwise is never `Blocked`", and `[failure.taxonomy]`'s "`Limit`: a limit no tolerance moves" together with "a straddling enclosure … unwinds to the subdivision driver".

| straddle (both bounds definite, opposite sides) | what cures it | kept as | the user sees, if no path settles |
|---|---|---|---|
| a reach the band sets (shallow `f64`) | a tighter ε | `InBand`, the straddle's escalation | `Escalated`, with a tolerance recourse |
| a reach the input's enclosure sets (`Interval`) | subdivision | `InBand`, so the driver subdivides | the same |
| only reaches that are an edge's own float step (steep `f64`) | a better-parametrized edge | `Blocked(CrossingUnread)`, met on definite decisions alone | the edge, named, as a limit |

No straddle is a silent graze. A graze would end an exhausted walk on "move the point" and hide the edge. The last row occurs only on edges whose float step exceeds the band. It is PR 9176's own spelling for the same fact at the section side.

**What it makes true.**
- At `Interval`, a spline edge's crossing is read on a path again. This closes the P2 row for `meet`.
- On sound edges, steep `f64` answers are today's.
- A shallow crossing is decided wherever its enclosure clears the corner, the start and other crossings by more than the band. Otherwise the walk reads another path, often one on the other family of legs, where the same crossing is steep.

**What it leaves possible.** A path can be set aside where the candidate alone was right: within a few escalations of the start, and on an edge coarser than the band. Another path reads it.

**Reversible:** yes. The change is local to `on_surface.rs`, `region.rs` and `ray_walk.rs`, and `meet` and `closest` each have one production caller.

**Worked example.** A spline edge on a cylinder crosses a ruling's plane at a sine of 10⁻³, at `f64` (band zero 10⁻⁹, escalation 10⁻⁸). Its bracket is 2·10⁻⁵ m long, nearly all along the ruling. The corner stands 5 µm past the candidate.
- **Candidate alone:** short of the corner by 5 µm. But the model's crossing may lie 15 µm past the corner, in which case the second leg's verdict holds.
- **With the reach:** the bounds are −15 µm and +25 µm, a straddle.
  - Along that stretch the edge is within 10⁻⁸ m of the plane, so the corner is within a few escalations of the edge.
  - The straddle is kept in band, and a tighter tolerance shortens the bracket.
- **Corner 50 µm on:** the bounds are 30 µm and 70 µm, both short, so the crossing is decided.

**Rejected.**
- **B: hand on the `Place` and read each scalar.** It refuses every shallow and every `Interval` crossing, and ordering two crossings needs readings nested over two brackets.
- **C: pass a closure into `meet`.** It ties the co-surface arm to the legs and cannot order two crossings.
- **D: place each meeting on the leg's span inside `meet`.** The order still needs the region's interval, so one question would be read in two crates.
- **E: ask the model which side of the corner the edge passes.** It decides under the same condition, at the cost of a second search per edge and corner.
- **F: leave it as it is.** The leg's soundness would then rest on another reader's over-broad refusal, which the P2 fix removes.
- **One class for every straddle.** Any single class breaks one row of the table above.

**Terms.**
- *Candidate:* the parameter a search proposes.
- *Bracket:* the stretch of the edge the search proved holds the model's root.
- *Reach:* an upper bound on the edge's length over the bracket.
- *Allowance:* a bound subtracted from and added to a margin, each result decided against the band.
- *Steep / shallow:* whether the crossing's sine is large enough for its residual's rounding. A steep crossing gets a bracket of two adjacent floats; a shallow one gets a band bracket about 2Kε ÷ sine long.
- *Leg:* one ruling or circle of a region path.
- *Graze / in band / `Blocked`:* the path is set aside on a zero reading, on an escalation, or on a limit.

**Confidence.**
- The recommendation: likely.
- Premises 1 and 2: sure.
- Premises 3 and 4: likely.
- The straddle table: likely. It applies ratified rules, but what the `Escalated` ending says for a straddle is unchecked.
- The side at the closest crossing: likely.

## For the orchestrator

- **Needs Ev? No.** The allowance is DL5.2, Ev's PR 7641. The straddle classes apply `[failure.taxonomy]` and `RayFault`'s rule. The layering and the sequencing are agents' calls.
- **Agreement.** The three reports agree on the shape and split only on the straddle's class. The table settles that from the tree's rules:
  - A's and C's blanket `Blocked` breaks the shallow row (curable by a tighter tolerance) and the `Interval` row (the driver must see a curable escalation).
  - My round-1 blanket `InBand` broke the steep row.
  - A's graze for a bound that reads zero is kept.
- **Mechanics.**
  - The reach carries whether it is the edge's float step (`Closing::Proved` with `ScalarLanes::ROUNDED`).
  - A straddle is `Blocked` only when every reach in it is such a step.
  - `RegionRefusal::CrossingUnread`'s doc loses "or along a stretch" and gains "or on both sides of a leg's end or of another crossing".
  - PR 9176's rows move class: shallow and `Interval` reach windows go to `InBand`, and steep two-sided reads stay `Blocked`.
  - `Along::metres` needs `Bounds`, which `meet`'s `T` lacks. Watch the `no-extra-real-bounds` gate; `joined_on_face` already carries `ScalarLanes + Bounds`.
- **To check in the unit.**
  - What `k_stats::straddle`'s sized ending tells the user for a band bracket. The reach shrinks with ε, so a size read off the margin alone may understate the cure by the sine.
  - `Escalated` names the face, not the edge.
  - `SplineCrossingUnread`'s standing is `Limit` ("no way through yet"), while `[failure.taxonomy]` routes "a precision limit the model controls" to `KERNEL_LIMIT_RECOURSE`. Check which one a coarse edge is.
- **Brief error.** "Two scalars the door could equally have stored" is false on `far_spline`: `admit_stored`'s `decide_admit` refuses the upper scalar. If the leg fixture's slope is under about 3·10⁻³, that scalar reads on, and premise 1 weakens to "within zero ÷ sine of the root".
- **C's open points, answered.**
  - `solid_contain`'s "candidate ± half its bracket" is sound: the line × chart candidate is the advance's middle (`cross.rs`, `(lo + hi) / two`).
  - C's `Hit` reads are covered by the slope-sign argument, with A's torus crest guard.
- **The same class elsewhere.**
  - `landings`' escalated-window arm, read at the window's middle.
  - `carrier_distance::departure`, filed at P2.
  - `Place::value` and `Place::point` are the candidate-alone doors. Enclosure accessors would close the class by type; that fits `the-crossing-reach-left-second-homes`.
  - A's find stands: on the leg-across-edge arm, the leg's end is read twice, by chord in `meet` and by place in `offer`. Under this design only the path's reading remains.
- **Sequencing.** The section side and the leg land together. PR 9181's Q3 is independent: a "yes" only shortens the shallow reach.
- **Not run.** Everything above is from reading and arithmetic at `7a3fd5cdae8`.
