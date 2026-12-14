# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely).** A searched crossing should reach the region path as its point *with its reach* (an upper bound, in metres, on how far along the edge the crossing's proved bracket runs). The path should then decide every question of place on that point, with the reach as an allowance: ahead of the leg's start, short of its end, and which of two crossings comes first. Where the allowance puts the two bounds of a decision on opposite sides (a *straddle*), the path is set aside in band, as a crossing in band of the corner is today, and the walk reads the next path. The co-surface arm (`OnSurface::meet`) reads a meeting's section side by the same allowance instead of at each scalar of its bracket. That is what lets a shallow or `Interval` crossing reach the leg at all. This is DL5.2's own rule ("carries the check's bound as an allowance", ratified on PR 7641), so no ratified text changes.

**The premise, corrected.**
1. **The measured case shows no wrong answer.** The bracket's other scalar is not a crossing the door could have stored. At the rows' slope (`far_spline`), it stands 2.4·10⁻⁷ m off the ruling's plane, which is 240 zero bands. The storing door's check (`admit_stored`: its point must read on the plane) refuses it. The model's root is 3·10⁻¹⁰ of parameter past the candidate, about 10⁻⁹ m, so the candidate's "short of the end" is the model's answer. What makes the case special is the edge itself: its parameter, near 10⁹, steps 2.4·10⁻⁷ m per float, which is coarser than the band. On an edge whose parameter resolves the band, a steep bracket's two scalars are about 10⁻¹⁶ m apart, and no leg decision outside the band tells them apart. (sure for `far_spline`, by arithmetic; likely for the leg fixture, which I did not see)
2. **The real exposure is a long enclosure, and today none reaches the leg.**
   - A shallow `f64` crossing's bracket is about 2Kε ÷ sine long: 2·10⁻⁵ m at a sine of 10⁻³. Shallow against a ruling's plane means the edge runs nearly along the ruling, so that length is almost all along the leg.
   - But PR 9176's section side refuses every bracket a few scalars do not cover (`Each::Stretch`), and blocks the path on that edge. That covers every shallow `f64` crossing and every `Interval` composite crossing.
   - So the leg's defect is latent, behind a refusal that is itself too broad (the `Interval` half is filed at P2). The two readers decide on one enclosure, and I design them together. (sure)
3. **The issue is evidence about a type, not a reader.**
   - `CoMeeting`, what `meet` hands on, is a point: the enclosure is dropped there. So every reader after it reads the candidate alone by construction: `landings`, `offer`, `Leg::place`, `off_leg`, `Crossings::push`.
   - PR 9176 framed the fork as "a topo decision inside `decide_each`, or the `Place` through `CoMeeting`". Both assume every reader enumerates the bracket's scalars.
   - Neither is needed. The reach is a bound, and DL5.2's first table row lets a bound travel as an `f64` allowance. So once the reach rides with the point, this is not a fork. (likely)

**The final state.**
- **Who does what.** `geom-brep` states the enclosure and `topo` asks the question.
  - `CoMeeting` carries its point and its reach as one value, with no accessor that gives the point alone. The reach is `Proposal::along`'s arc, or zero for a closed-form root and for an end's meeting.
  - `Landing` carries both on to the path.
  - Only the region knows the leg, the kind of its end and the path, so only the region asks about them.
- **A place along a leg is an interval:** the point's place, plus or minus the reach's image on the course.
  - Along a ruling the image is the reach itself, because a height is 1-Lipschitz in the point.
  - Round a circle it is the arc the reach subtends. That is slightly more than the reach while the reach is small beside the radius; past that, the reading refuses.
- **Each decision reads both bounds,** the way it reads a single place today.
  - The verdicts are: ahead of the start, or not; short of the end, at it, or past it. At the end, a closed end grazes and an open apex is off the leg.
  - If the two bounds agree, that is the answer. If either grazes, the path grazes. An in-band bound is in band.
  - On the leg at one bound and off it at the other is the straddle. It is the reading's escalation (`k_stats::straddle`, the signed form of `solved::decide_reaching`), and the path is set aside `InBand`.
  - One rule covers the start, the corner, an open apex, and `off_leg`'s drop of an unsided meeting. The start loses its argued exemption ("the pre-pass protects it"), because the type cannot carry that argument.
- **Order.** `Crossings` decides the gap between two crossings with both reaches as its allowance, and certifies the closest crossing against every other one that way. A tie grazes and a straddle is in band, as today. The struct already holds spans for the solid's ray (`push_span`, read by `first_count_as`); the region's `closest` is the one fold that ignores them.
- **Section side.** `meet` decides each section margin with the reach as its allowance. Each margin is a distance, a dot product or a height, so the allowance applies. A shallow or `Interval` crossing is then read wherever it clears the section's bound.
- **Not needed.** The side read at the closest crossing needs no reach. Its sign is the sign of the residual's slope against the leg's plane, and the composite proves that one-signed across the bracket.

**What it makes true.**
- At `Interval` the reach is a few ulps, so a spline edge's crossing is read on a path again. This closes the P2 row for `meet`.
- At a steep `f64` crossing the reach is about 10⁻¹⁶ m, and answers are today's.
- A shallow crossing is decided wherever its enclosure clears the corner, the start and the other crossings by more than the band, and is set aside only where it does not.

**What it leaves possible.** In two places a path is set aside where the model alone would decide; in both, the walk reads another path.
- Near the start, within a few escalations of an edge the pre-pass placed `p` clear of.
- On an edge whose parameter is coarser than the band, as in the measured case. Reading every scalar refuses there too.

**Reversible.** Yes. The change is local to `on_surface.rs`, `region.rs` and `ray_walk.rs`, and `meet` and `closest` each have one production caller.

**Why a straddle is in band, not a limit.** At a shallow crossing the reach is the band seen through the sine. A straddle therefore means the corner, or the other crossing, lies within a few escalations of the edge. Which side of the corner the model's crossing lies on is then ill-posed at this tolerance, and a tighter ε shortens the bracket. `RayFault`'s rule sorts such a case as in band, never `Blocked`. Asking the model directly (option D below) decides under exactly the same condition. (likely)

**Worked example.** A spline edge on a cylinder crosses a ruling's plane at a sine of 10⁻³ (`f64`, band zero 10⁻⁹, escalation 10⁻⁸). Its bracket is about 2·10⁻⁵ m long, nearly all of it along the ruling. The first leg's corner stands 5 µm past the candidate.
- **Candidate alone:** short by 5 µm, so the crossing is on the first leg. But the model's crossing may lie 15 µm past the corner, in which case the first leg meets nothing and the verdict is the second leg's.
- **With the reach:** the bounds are 5 − 20 µm (past) and 5 + 20 µm (short). That is a straddle, and the path is set aside. Along that stretch the edge is within 10⁻⁸ m of the ruling's plane: the corner is within a few escalations of the edge.
- **Corner 50 µm on:** the bounds are 30 µm and 70 µm, both short, so the crossing is decided.

**Rejected.**
- **B: the `Place` handed on and read at each scalar (`decide_each`).** It answers only where a few scalars cover the bracket, so every shallow and every `Interval` crossing refuses. Ordering two crossings needs a reading nested over both brackets. On sound parametrizations it gains nothing over the reach.
- **C: the leg's question handed into `meet` as a closure.** It ties the co-surface arm to the region's legs and ends, and it cannot order two crossings.
- **D: asking the model on which side of the corner the edge passes** (the edge crossed with the plane through the corner, square to the leg). At the band's bracket it decides under the same condition the allowance does, costs a second search per edge and corner, and gives no order.
- **E: leave it, since no wrong answer is reachable today.** That keeps the section side's over-broad refusal. The leg's soundness would also rest on that other reader's refusal, which the P2 fix removes silently.
- **A hybrid:** each scalar where a few cover the bracket, the reach elsewhere. It answers more only on parametrizations coarser than the band, at the cost of two paths in every reader.

**Terms.**
- *Candidate:* the parameter a search proposes.
- *Bracket:* the stretch of the edge that the search proved holds the model's root.
- *Reach:* an upper bound on the edge's length over the bracket.
- *Allowance:* a bound subtracted from, and added to, a margin before each result is decided against the band.
- *Steep / shallow:* whether the crossing's sine is large enough for its residual's rounding. A steep bracket is two adjacent floats; a shallow one is about 2Kε ÷ sine long.
- *Leg:* one curve of a region path, a ruling or a circle, from `p` or from a corner.
- *Graze / in band / `Blocked`:* the path is set aside on a zero reading, on an escalation, or on a limit no tolerance cures.

**Confidence.**
- The recommendation: likely.
- Premise 1: sure on `far_spline`.
- Premise 2: sure.
- That a straddle is the corner in band, argued on a ruling: likely.
- That the side at the closest crossing needs no reach: likely.
- That every section margin is a length the allowance applies to: likely. I did not read the chart-channel arms.

## For the orchestrator

- **Brief error.** "Two scalars the door could equally have stored" is false on `far_spline`'s geometry (y = 2(u − root), a step of 2⁻²³): `admit_stored`'s `on_residual` (`decide_admit` at the band) refuses the upper scalar. I did not see the leg fixture, which is in the item I was told not to read. I assumed it is `far_spline`-like; if its slope is under about 3·10⁻³, the upper scalar would read ON and premise 1 weakens to "within zero ÷ sine of the root".
- **Nothing was run.** All claims come from reading and arithmetic on the checkout at `7a3fd5cdae8`.
- **Same class, not in the brief: `landings`' escalated-window arm.** It decides `off_leg` and `on_leg` at the window's middle (`edge.at(mid_param(w.window))`). It should take the window's own arc as its reach. By inspection.
- **Two spellings of one straddle.**
  - `Along::decide_every`'s `Neither` becomes `Unsettled::Reach`, a typed limit, which `landings` turns into `Blocked(CrossingUnread)`.
  - `solved::decide_reaching` makes the same event a straddle escalation.
  - PR 9176's `Blocked` for a shallow bracket's two-sides read contradicts `RayFault`'s rule ("a reading a tighter ε could decide otherwise is never `Blocked`"), because the band bracket scales with ε.
  - Under the recommendation, `CrossingUnread` keeps only the composite's own `Reach` windows, and 9176's rows change their fault class (`Blocked` or graze become `InBand`). File it under `the-crossing-reach-left-second-homes`, or a sibling row.
- **Spelling of the reach.** DL5.2's first row makes a bound an `f64` allowance (`solved::Reach`), but `Along::arc` is a `T` and solid_contain's spans are value-channel numbers; `the-walks-reach-and-the-solved-doors-are-two-types` covers part of this. `Along::metres` needs `Bounds`, which `meet`'s `T` does not carry, and the `no-extra-real-bounds` gate may bite (`joined_on_face` carries `ScalarLanes + Bounds`, so there is precedent).
- **The class at its source (my lean, separable).** `Place::value` and `Place::point` are the candidate-alone doors onto the value channel. Their searched-root readers are `on_surface.rs` (this issue) and `carrier_distance::departure` (filed, P2). Enclosure accessors in their place would close the class by type. This fits the second-homes row and was not put to Ev.
- **Sequencing.** The section side and the leg should land together, because the leg change has no live case without the section change. PR 9176 is open, so its section-side primitive can change in place or in a follow-up unit. `joined_on_face` keeps `decide_each`: its reading is a walk, not a length.
- **PR 9181.** Independent of this. A "yes" on its Q3 (an `f64` run may read `Interval` to prove a shallow bracket) only shortens the reach the leg carries.
- **The start's pre-pass argument.** With the candidate alone it holds when the candidate reads ON: the candidate is within zero ÷ sine of the root, and the root is more than escalation ÷ sine from `p`. The recommendation drops it in favour of one rule; the cost is a path set aside within a few escalations of an edge.
