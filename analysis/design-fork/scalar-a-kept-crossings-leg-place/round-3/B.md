**Design lane B, round 2 of the leg-place fork.** I read A's and C's round-2 replies in full. I then settled both splits from the tree at `7a3fd5cdae8`; I did not take either from the other lanes' text.

**What moved me.** On both splits I now agree with A and C, but not on their argument alone. Three things the tree spells decide it.
1. **A looser band moves a steep straddle.**
   - Take a straddle on a coarse-parameter edge whose two bounds are definite and on opposite sides. A zero band wide enough to cover its enclosure reads both bounds `Zero`. The path then grazes, or at an open end the crossing reads off the leg.
   - So the reading depends on the band. That fails `Evidence`'s test for blocked: "a limit no tolerance moves, true of every reading it stopped whatever the band" (`ladder.rs:1014`).
   - It also fails `RayFault::Blocked`'s "met on definite decisions alone" (`ray_walk.rs:113`).
   - The question was whether a class records "was it decided" or "what cures it". Here both tests give the same answer: in band.
2. **The class does not change what the subdivision driver does.**
   - `k_stats::straddle` records the escalation on the frame the moment the bounds are decided, before the walk files any fault (`k_stats.rs:851–897`).
   - `editor_core::drive` reads that log first: "the FIRST escalation in decision order speaks: a sliver, or the cue to bisect" (`drive.rs:2163–2178`).
   - A straddle is never a sliver, so the driver bisects whichever class the walk files.
   - No other rung re-runs an `f64` point-in-solid refusal. `solid_contain` has no `Interval` rung of its own, and the ray walk climbs paths and rays at one arithmetic.
   - On the driver's `Sym<Interval>` leaves, a coarse edge's proved bracket is still a few ulps of its parameter wide. So it straddles on every leaf and the driver runs to its budget, under either class.
3. **The tree has one ending for every straddle.**
   - The hull is an enclosure across zero, so its reading is `Shows::Unresolved`: "Touching or straddling zero, its sign is not resolved, even where zero passes: a finer reading, not a tolerance, decides" (`predicate.rs:2621–2623`).
   - That ending offers no tolerance, only the lever (`Shows::ending` → `lever_recourse`). Steep and shallow straddles read the same to the user.

**Is my earlier argument answered?** Yes.
- I classed straddles by what cures them: a tighter ε for shallow, subdivision for `Interval`, a better-parametrized edge for steep.
- Point 1 shows the steep case is still band-dependent, so it is not "no tolerance moves".
- Point 3 shows the tree already treats every straddle as "a finer reading decides" and never offers it a tolerance. My round-1 table said a shallow straddle ends "with a tolerance recourse", which was wrong.
- **What the steep flag would change** (`Blocked(CrossingUnread)` → `SplineCrossingUnread` → `Refusal::Limit`, `solid_contain.rs:534–547`, against `Escalated` → `Refusal::Margin`):
  - The rank when no path settles: a limit outranks another path's in-band reading.
  - The words: the edge is named with "test a point farther from that edge", where in band names the face with "move the point clearly inside or outside the face".
- **What it would not change:** the walk (the path is set aside either way), the driver (the log decides), or the substance of the recourse (move the point).
- It would do this only on edges whose float step exceeds the band, so it does not earn a field on the reach.

**Split 2 (one bound `Zero`, the other definite).** The tree spells it as a straddle.
- `k_stats::straddle` lists "Zero against Positive, Negative against Zero".
- `decide_reaching` reads zero only "where `length` and the reach together are" (`solved.rs:158–184`).
- **Under my old graze rule:**
  - At a closed end the path is set aside and keeps nothing, so an exhausted walk ends in `RegionRayExhausted` and the margin is lost.
  - At an open end, `short_of_end` reads `Zero` as off the leg (`region.rs:934`). The crossing would be dropped and the path would answer, even though the other bound can put it definitely on the leg, up to the reach plus the band short of the end. That is a wrong count, not a refusal.
- **Under the straddle rule:** the path is set aside, the margin is kept, and the driver sees it.
- I concede. A reading is zero only where both bounds read `Zero`.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely).** A searched crossing should reach the region path as its point *with its reach*: an upper bound, in metres, on how far along the edge its proved bracket runs. The path then decides every question of place with the reach as an allowance: ahead of the leg's start, short of its end, and which of two crossings comes first. The co-surface arm (`OnSurface::meet`) reads a meeting's section side the same way, not at each scalar of its bracket. Where the allowance leaves a decision on both sides (a *straddle*), the path is set aside in band and the walk reads its next path. This applies DL5.2 ("carries the check's bound as an allowance", ratified on PR 7641) and the ratified rules for in-band readings. No ratified text changes, and nothing here asks you for a ruling.

**The premise, corrected.**
1. **The measured case shows no wrong answer.** (Sure for `far_spline`, by arithmetic; likely for the leg fixture, which I did not see.)
   - The bracket's other scalar is not a crossing the door could have stored. It stands 2.4·10⁻⁷ m off the ruling's plane, 240 zero bands, and the storing door's check refuses it.
   - The model's root is about 10⁻⁹ m from the candidate, so the candidate's "short of the end" is the model's answer.
   - The case is special because the edge's parameter, near 10⁹, steps 2.4·10⁻⁷ m per float, which is coarser than the band. On an edge whose parameter resolves the band, a steep bracket is about 10⁻¹⁶ m long.
2. **The real exposure is a long enclosure, and today none reaches the leg.** (Sure.)
   - A shallow `f64` bracket is about 2Kε ÷ sine long: 2·10⁻⁵ m at a sine of 10⁻³. It lies almost wholly along the leg.
   - PR 9176's section side refuses every bracket a few scalars do not cover: every shallow `f64` crossing and every `Interval` composite crossing.
   - So the leg's defect is latent, behind a refusal that is itself too broad (filed at P2). The two readers decide on one enclosure and are designed together.
3. **The defect is a type.** (Likely.)
   - `CoMeeting` is a point, so the enclosure is dropped as `meet` hands it on, and every later reader reads the candidate alone by construction.
   - The reach is a bound, and DL5.2's first table row lets a bound travel as an `f64` allowance. Reading at each scalar is not needed.
4. **The leg's start is no safer than its end.** (Likely.) A shallow reach runs along the leg about the band divided by the sine. The start takes the same rule.

**The final state.**
- **Who does what.** `geom-brep` states the enclosure, and `topo` asks the question.
  - `CoMeeting` holds its point and its reach as one value, with no accessor that gives the point alone.
  - The reach is `Proposal::along`'s arc. It is zero for a closed-form root or an end's meeting.
  - Only the region knows the leg, its end's kind and the path, so only it asks about them.
- **A place along a leg is an interval:** the point's place plus or minus the reach's image on the course.
  - Along a ruling, the image is the reach itself.
  - Round a circle, it is the arc the reach subtends, about `R ÷ (R − r)` times the reach. Past that, the reading refuses.
- **Each decision reads both bounds.**
  - Two bounds that agree are the answer.
  - Both `Zero` is today's zero: a graze at a closed end, off the leg at an open one.
  - Every other pair is in band. That covers a bound in band, a `Zero` against a sign, and opposite signs; the last two are the straddle the kernel already spells.
  - One rule covers the start, a closed corner, an open apex, `off_leg`, and `landings`' in-band window, which today is read at its middle.
- **Order.** `Crossings` decides the gap between two crossings with both reaches as its allowance, and certifies the closest crossing that way. A tie grazes, and a straddle is in band. The struct already holds spans for the solid's ray; the region's `closest` is its one fold that ignores them.
- **Section side.** `meet` decides each section margin (a distance, a dot product or a height) with the reach as its allowance, under the same rule.
- **Not in this class: the side read at the closest crossing.** Its sign is the residual's slope sign against the leg's plane, which the composite proves one-signed across the bracket. Where the leg's plane is tangent to the surface (a torus crest parallel), the walk grazes the tangential crossing.

**Why one class for every straddle.**
- A straddle is undecided, and a looser band reads it as zero. So it is never a limit "no tolerance moves", steep or shallow.
- The kernel records it as an escalation the subdivision driver acts on, whatever class the walk files.
- **What you see if no path settles:** the solid door's in-band refusal with its margin, and "move the point clearly inside or outside the face". No tolerance is offered: the kernel's ending for a straddle says "a finer reading, not a tolerance, decides".

**What it makes true.**
- At `Interval`, a spline edge's crossing is read on a path again. This closes the P2 row for `meet`.
- On sound edges, steep `f64` answers are today's.
- A shallow crossing is decided wherever its enclosure clears the corner, the start and other crossings by more than the band. Otherwise the walk reads another path, often one on the other family of legs, where the same crossing is steep.

**What it leaves possible.**
- A path can be set aside where the candidate alone was right: within a few escalations of the start, and on an edge coarser than the band. Another path reads it.
- A model with such an edge refuses in band rather than naming the edge. In a driven model, the driver bisects to its budget.

**Reversible:** yes. The change is local to `on_surface.rs`, `region.rs` and `ray_walk.rs`, and `meet` and `closest` each have one production caller.

**Worked example.** A spline edge on a cylinder crosses a ruling's plane at a sine of 10⁻³, at `f64` (band zero 10⁻⁹, escalation 10⁻⁸). Its bracket is 2·10⁻⁵ m long, nearly all along the ruling. The corner stands 5 µm past the candidate.
- **Candidate alone:** short of the corner by 5 µm. But the model's crossing may lie up to 15 µm past it, where the second leg's verdict would hold.
- **With the reach:** the bounds are −15 µm and +25 µm, a straddle. The path is set aside in band, and the walk reads the next path; on a circle leg the same crossing is steep.
- **Corner 50 µm on:** the bounds are 30 µm and 70 µm, both short, so the crossing is decided.

**Rejected.**
- **Hand on the `Place` and read each scalar.** It refuses every shallow and every `Interval` crossing, and ordering two crossings needs readings nested over two brackets.
- **Pass a closure into `meet`.** It ties the co-surface arm to the legs and cannot order two crossings.
- **Place each meeting on the leg's span inside `meet`.** The order still needs the region's interval, so one question would be read in two crates.
- **Ask the model which side of the corner the edge passes.** It decides under the same condition, at the cost of a second search per edge and corner.
- **Leave it as it is.** The leg's soundness would rest on another reader's over-broad refusal, which the P2 fix removes.
- **File a straddle on a coarse edge as a limit.** A looser band moves it, the driver acts on it regardless, and all it changes is which refusal ranks first and whether the edge or the face is named.
- **Graze where one bound reads zero.** At an open end it drops a crossing the other bound can place on the leg, a wrong count.

**Terms.**
- *Candidate:* the parameter a search proposes.
- *Bracket:* the stretch of the edge the search proved holds the model's root.
- *Reach:* an upper bound on the edge's length over the bracket.
- *Allowance:* a bound subtracted from and added to a margin, each result decided against the band.
- *Steep / shallow:* a steep crossing gets a bracket of two adjacent floats; a shallow one gets a band bracket about 2Kε ÷ sine long.
- *Leg:* one ruling or circle of a region path.
- *Graze / in band:* the path is set aside on a zero reading, or on an undecided one that is kept as evidence.

**Confidence.**
- The recommendation: likely.
- Premises 1 and 2: sure. Premises 3 and 4: likely.
- One class for every straddle, and zero only on both bounds: likely, read from the tree's own rules and endings.
- The side at the closest crossing: likely.

## For the orchestrator

- **Needs Ev? No.** The allowance is DL5.2, Ev's PR 7641. The class applies `RayFault`'s and `Evidence`'s rules as written. The layering and the sequencing are agents' calls.
- **Agreement.** All three reports now agree:
  - the reach rides with the point;
  - the region decides with it as an allowance;
  - every straddle is in band;
  - zero holds only where both bounds read zero.
  The flag on the reach is withdrawn.
- **Mechanics.**
  - **A signed door.** `decide_reaching` takes a nonnegative length, and the leg's `end.place − s` is signed. Add a signed sibling in `geom_core::solved`:
    - decide `d − a` and `d + a` under the end's row;
    - agreeing signs are the answer;
    - otherwise call `k_stats::straddle`, whose precondition (lower below upper) the allowance's monotonicity gives.
  - **PR 9176's reach windows** (`Unsettled::Reach` → `Blocked(CrossingUnread)`) move to in band. `RegionRefusal::CrossingUnread` and `SplineCrossingUnread` lose that producer; the unit deletes them if none remains.
  - **`Along::metres` needs `Bounds`,** which `meet`'s `T` lacks. Watch the `no-extra-real-bounds` gate; `joined_on_face` already carries `ScalarLanes + Bounds`.
- **Checked this round.**
  - `Escalated` → `Refusal::Margin` → `Kept::of` gives InBand. A straddle's ending is `Shows::Unresolved`, which offers no tolerance.
  - The driver reads the escalation log before any error arm.
  - `solid_contain` has no `Interval` re-run rung.
- **Still open, outside this design.**
  - `PointInSolidError::Escalated` names the face, not the edge. If the edge is wanted, carry it on the region's in-band refusal for every reading, not on the reach.
  - `Escalated`'s one-line summary says "undecided at this ε", which reads as tolerance-curable for a straddle.
- **Brief error.** "Two scalars the door could equally have stored" is false on `far_spline`: `admit_stored`'s `decide_admit` refuses the upper scalar. If the leg fixture's slope is under about 3·10⁻³, that scalar reads on, and premise 1 weakens to "within zero ÷ sine of the root".
- **The same class elsewhere.**
  - `landings`' escalated-window arm, read at the window's middle.
  - `carrier_distance::departure`, filed at P2.
  - `Place::value` and `Place::point` are the candidate-alone doors; enclosure accessors would close the class by type (`the-crossing-reach-left-second-homes`).
  - On the leg-across-edge arm, the leg's end is read twice, by chord in `meet` and by place in `offer`. Under this design only the path's reading remains.
- **`solid_contain`'s "candidate ± half its bracket" is sound.** The line × chart candidate is the advance's middle (`cross.rs`, `(lo + hi) / two`).
- **Sequencing.** The section side and the leg land together. PR 9181's Q3 is independent: a "yes" only shortens the shallow reach.
- **Not run.** Everything above is from reading and arithmetic at `7a3fd5cdae8`.
