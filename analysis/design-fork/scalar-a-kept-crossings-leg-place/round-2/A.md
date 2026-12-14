I've read both other reports, and B is right on two points. A straddle is in band (`InBand`), not blocked: `RayFault`'s own rule says so, and so does DESIGN's ratified failure taxonomy. And the measured case is not a wrong answer, because the storing door's check (`admit_stored`, its `on_residual`) would refuse the bracket's other scalar. The updated report follows.

# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely):** treat a searched crossing's place along a leg as an interval, not a number. `OnSurface::meet` hands each meeting on with its point and its **reach**. The reach is how far along the edge any point of the door's proved bracket can be from the candidate: zero for a closed-form root, and the bracket's length (`Proposal::along`) for a searched one. The region path places the meeting along the leg as `[s − r, s + r]` and asks every question about that place on the whole interval, in `region.rs`: ahead of the leg's start, short of its end, and before or after another crossing. `meet` reads the leg's section side with the same allowance, instead of at each scalar of the bracket. Where the reach leaves a question open (a *straddle*), the path is set aside in band (`InBand`) and the walk reads its next path. That holds for a steep straddle and a shallow one alike. Both parts land together: the section-side change is what lets shallow and `Interval` crossings reach the leg at all, and once they do, reading the leg at the candidate alone gives wrong answers.

### Terms
- **Candidate**: the parameter a search proposes for a crossing.
- **Bracket**: the parameters the search proved hold the model's crossing.
  - At `f64`: two adjacent scalars for a steep crossing, or a band bracket about 2·escalate ÷ sine long for a shallow one.
  - At `Interval`: a few ulps.
- **Reach `r`**: an upper bound on the edge's length over the bracket, in metres.
- **Allowance**: a bound subtracted from, and added to, a margin before each of the two is decided against the band.
- **Straddle**: those two decisions disagree.
- **Graze / in band / blocked**: the three ways a path is set aside.
  - **Graze**: on a decided `Zero`, kept as no evidence.
  - **In band**: on an escalation, kept as evidence with its diagnostics.
  - **Blocked**: on a limit no tolerance moves.

### Premise check
1. **The defect is the hand-on, not the leg's end** (sure).
   - `CoMeeting` carries a searched meeting as its candidate's point alone, so every reader after `meet` reads the candidate by construction.
   - In `region.rs` those readers are:
     - `Leg::place`'s start test;
     - `Leg::short_of_end`;
     - `off_leg`, which reads both an unsided meeting and the centre of an in-band window;
     - `Crossings::closest`'s order.
2. **The measured case is not a wrong answer** (sure, by arithmetic on the rows' fixture).
   - The bracket's other scalar is not a crossing the door could store: its point stands about 240 zero bands off the leg's plane, and the storing door's check (`admit_stored`) refuses it.
   - The model's root is within about 10⁻⁹ m of the candidate, so the candidate's "short of the end" is the model's answer.
   - Under this recommendation that case is set aside, conservatively: the edge's parameter steps 2.4·10⁻⁷ m per scalar, coarser than the band. Reading every scalar would refuse it too.
3. **The live exposure is a long enclosure, and it is latent** (sure).
   - `decide_each` reads every shallow `f64` bracket and every `Interval` bracket as a stretch, and `meet` refuses them before they reach the leg.
   - Once the section side reads by reach, they do reach it. At a sine of 10⁻³ the bracket runs about 2·10⁻⁵ m nearly along the ruling, and the candidate alone can then put the crossing on the wrong side of a corner.
4. **The start is not protected by the boundary pre-pass** once the reach exceeds the band (likely).
   - The pre-pass bounds the query point's distance across the edge.
   - A shallow crossing's reach along the leg is that distance over the sine. The start takes the same rule as the end.
5. **The face side read at the closest crossing needs no reach** (likely). Its sign is the sign of the edge's slope across the leg's plane, which the composite proved one-signed over the bracket.
6. **No ratified text changes** (sure).
   - DL5.2 (ratified on `[ev]` PR 7641) names the allowance route.
   - DESIGN's `[failure.taxonomy]` row 1 settles the straddle's class (below).

### The final state
- **Layer.** `geom-brep` states the enclosure, and `topo` asks the question.
  - `CoMeeting` holds the point and the reach together, with no accessor for the point alone.
  - Only the region knows the leg, its ends and the path, so it asks about them.
- **Place along a leg.** It is the candidate's place, plus or minus the reach's image on the course.
  - Along a ruling the image is the reach itself.
  - Round a circle it is at most `R ÷ (R − r)` times the reach.
  - A whole-turn circle's interval that wraps its start does not decide the start.
- **Each question reads both ends of the interval, signed:** the leg's start, a closed corner, an open apex, `off_leg`, and the in-band window, which should take its own arc as its reach.
  - Both ends one way: that is the answer.
  - Both ends at the bound within the band: graze, as a decided `Zero` does today. Behaviour for a closed-form root (reach zero) is unchanged.
  - Otherwise, including the bound within the band at one end only: the straddle. The tree already spells this as an escalation, through `k_stats::straddle`, the signed form of `solved::decide_reaching`. The path is set aside in band.
- **Order.** `offer` pushes spans (`Crossings::push_span`), and `closest` certifies the closest crossing by the gap between its interval and every other's. That is the reading `first_count_as` already gives the solid's ray. A tie grazes and a straddle is in band.
- **Section side.** `section_of`'s signed margin is read with the same allowance. `decide_each` stays only where a reading is not a distance: `joined_on_face` walks a run at each scalar.

### What a straddle is: in band, steep or shallow (likely)
- **`RayFault`'s rule.** Its own doc (`ray_walk.rs`) puts "an enclosure reaching past the band's edge, which only a narrower box could" decide under `InBand`. It keeps `Blocked` for "a limit … met on definite decisions alone". A straddle is an undecided decision, so it is not met on definite decisions.
- **DESIGN `[failure.taxonomy]` row 1 (ratified)** agrees: "a straddling `Enclosure` is generally curable by subdivision". `Limit` is reserved for a limit no tolerance moves.
- **What each class does to the walk.**
  - Each of the three sets the path aside, and the walk reads the next path.
  - `Graze` keeps nothing. If every path grazes, the user is told to move the point. That is the case for not using a silent graze here.
  - `InBand` and `Blocked` are both kept as evidence. `Blocked` ranks first.
- **What the user sees if no path decides.**
  - In band: `Escalated { face, diag }`, standing `Refusal::Margin`. The diagnostics name the straddle's own reading. Because its margin is an enclosure, no tighter tolerance is offered (`ladder::in_band`), and the door's lever ends the sentence.
  - Blocked: `SplineCrossingUnread`, standing `Limit`, which names the edge.
  - So in band loses only the edge's key from the refusal, and does not tell the user something false.
- **Steep and shallow should not differ.** Both are one reading that its enclosure leaves open.
  - A shallow band bracket narrows with ε; a steep two-scalar bracket narrows only with a finer parametrization or scalar. Both are "a narrower box".
  - The difference shows in the escalation's margin, not its class.
  - Splitting them would give one fact two refusals, chosen by the pose.
- **`CrossingUnread` keeps only genuine limits.** That is the composite's own `Unsettled::Reach`, where its walk could not bound a reach. PR 9176's section-side "both sides" case (open, not merged) becomes in band under the section-side change.
- **One spelling is left, on the edge's own ends.** `cross::place` turns an end its reach straddles into `Unsettled::Reach` (`Along::decide_every` answering `Neither`), which the region reads as blocked.
  - The same rule says it should be the straddle escalation.
  - It is a change to `cross.rs` that every reader of the crossing table sees, so it is a separate unit.

### Worked example
- **Shallow** (sine 10⁻³, band zero 10⁻⁹, reach about 2·10⁻⁵ m along a ruling). The corner stands 5 µm past the candidate.
  - Candidate alone: "short", but the model's crossing may be about 15 µm past the corner.
  - With the reach: the interval runs from −15 µm to +25 µm against the corner. That is a straddle, so the path is set aside in band.
  - With the corner 50 µm on, the crossing is decided short.
- **The measured fixture.** `0.5 ± r` with `r ≥ 2.4·10⁻⁷`, against an end at `+1.2·10⁻⁷`: a straddle, set aside where the candidate was right. That is the cost on edges whose parameter is coarser than the band.

### Alternatives
- **The `Place` handed on, read at each scalar.**
  - It refuses every shallow and every `Interval` crossing.
  - The order needs a product of readings over two brackets.
- **`meet` placing the meeting on the leg's span.**
  - The order across edges still needs the interval in `region`, so the place would be read in two crates.
- **The leg's end added to `meet`'s fold.**
  - It answers neither the start nor the order.

**Reversible:** yes. The reach is one field. A tighter enclosure, or a tighter reach from the door, can replace it later without touching a reader.

**Needs Ev:** nothing.
- The rule is DL5.2's, and the straddle's class is the taxonomy's.
- The user-visible change is a choice of evidence inside an open PR's unit: a straddle reads "undecided at this band" rather than "spline crossing unread".

**Confidence:**
- Recommendation: likely.
- Premises 1–3 and 6: sure.
- Premises 4–5 and the straddle's class: likely.

## For the orchestrator

- **What moved me.**
  - **The straddle's class.** B's rule-based argument for `InBand` is right. I had read `Blocked` from "a limit no tolerance moves" and missed two things:
    - `RayFault::InBand`'s own clause for "an enclosure reaching past the band's edge";
    - `Blocked`'s "met on definite decisions alone".

    DESIGN `[failure.taxonomy]` row 1 ("a straddling `Enclosure` is generally curable") settles it.
  - **The graze case.** My earlier "graze where a bound is within the band at one end" is the silent case C warned against. It also contradicts `k_stats::straddle`, which spells Zero-against-sign as an escalation. I dropped it: a graze now needs both ends to read `Zero`.
  - **B's rule here.** B's report reads "if either grazes, the path grazes", which differs from the straddle door in the same way. Reconcile on the door.
  - **C's concern** (a silent graze turning into "move the point") is met by in band as well, since in band is kept evidence.
- **Is my earlier argument answered?** Yes.
  - Its premise was that a steep bracket is a limit because ε does not narrow it.
  - The tree classes by "undecided enclosure" against "definite limit", not by what narrows the enclosure.
- **The measured case.** I verified that `admit_stored` reads `on_residual` (`decide_admit`) at the candidate, so B's correction holds: the brief's "two scalars the door could equally have stored" is false on `far_spline`'s geometry.
  - This flips my earlier scope note. Part 1 alone fixes no live wrong answer.
  - Part 2 alone would open one: a shallow crossing reaching the leg read at its candidate.
  - Sequence them in one unit, or the leg change first.
- **Second spelling (file it).** `Along::decide_every`'s `Neither` becomes `PlaceWhy::Reach`, then `Unsettled::Reach`, then `Blocked(CrossingUnread)` in `landings`. Against that, `decide_reaching`'s straddle escalation.
  - The fix: `decide_every` hands back `k_stats::straddle`'s `Indeterminate`, and `every_candidates` maps it the way `PlaceWhy::End` maps a chord in the gap.
  - That is splice's `cross.rs`. Every reader of the table's `Reach` would change class, so it is its own unit, near `the-crossing-reach-left-second-homes`.
- **Fallout in PR 9176's rows if the section side moves onto the reach.**
  - "Two halves" blocked becomes in band.
  - "The axis beside one half" graze becomes in band, unless both ends read `Zero`.
  - The shallow "stretch" blocked is read where it is clear, else in band.
  - `CrossingUnread`'s doc and its `validate`, census and refusal-text rows narrow to the composite's own reach limit.
- **Unchanged from before.**
  - Nothing was run.
  - The in-band window's centre is a reader of the same class.
  - The leg's span is read twice on the leg-across-edge arm: `meet`'s `Span` end rule, then `short_of_end`, for solved roots.
  - `Crossings`' doc ("compares only one crossing's advance with another's") changes with the recommendation.
- **Agreed from C, off-question.** `solid_contain` `spline_crossings` charges half the bracket about the candidate. That holds the bracket only where the candidate is its middle. The composite's is, but `Proposal`'s doc allows an end. Worth a check under the same "point with its reach" type.
- **Mechanics left open.** `Along::metres` needs `Bounds`, which `region`'s `T` does not carry (precedent: `joined_on_face` takes `ScalarLanes + Bounds`). A signed `decide_reaching` may already exist; C points at `cover.rs`'s `allowance.metres()`.
