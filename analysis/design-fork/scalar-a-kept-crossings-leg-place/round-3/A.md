I've read B's and C's round-2 replies and checked the tree on both splits. On split 1 I've moved to B's position, with one refinement. On split 2 I hold my position.

**What moved me.**
- **Split 1: I was wrong in round 1.** I filed a steep straddle in band. I read `RayFault::InBand`'s phrase "an enclosure … which only a narrower box could" decide as if it covered a finer parametrization. In the tree, "box" means the E6 parameter box: the ending for an enclosure margin is literally "subdivide the parameter box for a tighter enclosure". The ladder also defines "in band" by its cure. `Rung::InBand`, `Kept::InBand` and `Refusal::InBand` each mean "a margin a tighter tolerance would decide".
  - A steep `f64` straddle whose reach is the edge's own float step fails that test. Both its bounds are decided past the band, so it is "met on definite decisions alone".
  - Neither the pose nor the bracket reads ε, so no tighter tolerance changes it.
- **My two round-1 arguments are answered.**
  - My argument was "one fact, two refusals, chosen by the pose". The answer is that the tree classes a refusal by what cures it, and the two cures differ.
  - C argued a straddle at one corner should not outrank other paths' margins. `RayFault::Blocked`'s own doc covers this: a limit "another ray might miss" is per-ray by design. `Evidence` ranks a limit first because it is "true of every reading it stopped whatever the band", and an ε-independent straddle is exactly that.
- **A refinement to B.** The ladder has an exact class for this case: `Rung::Unsettled` / `Refusal::Unsettled`, "a coarser band may settle it", which ends in `KERNEL_LIMIT_RECOURSE`. Loosening ε past the edge's step does settle the straddle; tightening ε never does. `RayFault` has no such variant, so `Blocked` is the closest class it can spell.
- **B's driver argument does not hold.** B says `Blocked` would stop the subdivision driver at an `Interval` leaf. It would not: `drive.rs` `classify_replay`'s second read bisects any failure it cannot prove definite. So at `Interval` the class is not observable in the driver. In band is still the right class there, by `[failure.taxonomy]` row 1.
- **Split 2: not moved.** The tree spells a bound reading `Zero` beside a definite bound as a straddle.
  - `k_stats::straddle`'s doc lists "Zero against Positive, Negative against Zero".
  - `solved::decide_reaching` returns that escalation when its nearest bound reads `Zero` and its farthest does not.
  - A tighter ε can decide the `Zero` bound, so this case is never `Blocked`.
  - It is not "a `Zero` on the ray's row" either, because only one bound is `Zero`.
  - A graze stays only where both bounds read `Zero`. That reproduces today's reading exactly when the reach is zero.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely):** treat a searched crossing's place along a leg as an interval, not a number. `OnSurface::meet` passes each meeting on with its point and its **reach**: how far along the edge the door's proved bracket can put the crossing. The reach is zero for a closed-form root and the bracket's length (`Proposal::along`) for a searched one. The region path places the meeting along the leg as `[s − r, s + r]`. It then decides the leg's start, its end, and the order of crossings on that interval, with the reach as an allowance. `meet` reads the section side the same way, instead of at each scalar of the bracket. Where the reach leaves a question open (a *straddle*), the path is set aside, the walk reads its next path, and the straddle is kept according to what would cure it:
- **Shallow `f64` or `Interval` straddle:** kept in band. A tighter tolerance, or a subdivided box, may decide it.
- **Steep `f64` straddle whose reach is the edge's own float step:** blocked on the edge (`CrossingUnread`). No tighter tolerance decides it.
- **One bound at the bound and the other definite:** in band, as the tree's straddle door spells it.

Both parts land together. Moving the section side onto the reach lets long enclosures reach the leg, and reading the leg at the candidate alone is then wrong. Nothing here needs your ruling. There is one optional door change, offered at the end.

### Terms
- **Candidate**: the parameter a search proposes.
- **Bracket**: the parameters the search proved hold the model's crossing.
  - At `f64`: either two adjacent scalars, for a *steep* crossing, or a band bracket about 2·escalate ÷ sine long, for a *shallow* one.
  - At `Interval`: a few ulps plus the members' spread.
- **Reach `r`**: an upper bound on the edge's length over the bracket.
- **Allowance**: `r` subtracted from and added to a margin before each result is decided against the band.
- **Straddle**: those two decisions disagree.
- **Graze / in band / blocked**: the path is set aside, and
  - graze: on a decided `Zero`, with nothing kept;
  - in band: on an escalation a tighter tolerance may decide, which is kept;
  - blocked: on a limit no tolerance decides, which is kept and ranked first.

### Premise check
1. **The defect is the hand-on** (sure). `CoMeeting` carries a searched meeting as its candidate's point alone, so every reader after it reads the candidate: `Leg::place`'s start test, `short_of_end`, `off_leg` (including the in-band window's centre), and `Crossings::closest`.
2. **The measured case is not a wrong answer** (sure, for the rows' fixture).
   - The bracket's other scalar stands about 240 zero bands off the leg's plane, so the storing door's check refuses it.
   - The model's root is within about 10⁻⁹ m of the candidate.
   - The case is an edge whose parameter steps 2.4·10⁻⁷ m per float, which is coarser than the band.
3. **The live exposure is latent** (sure).
   - Today every shallow `f64` crossing and every `Interval` crossing is refused at the section side as a stretch.
   - Once the section side reads by reach, those crossings reach the leg. There the candidate alone can put them on the wrong side of a corner.
4. **The start is no safer than the end** (likely). The boundary pre-pass bounds the query point's distance *across* the edge. A shallow reach runs *along* the leg about that distance divided by the sine.
5. **The face side read at the closest crossing needs no reach** (likely). Its sign is the edge's slope sign across the leg's plane, and the composite proved that sign constant over the bracket.
6. **No ratified text changes** (sure).
   - DL5.2 (`[ev]` PR 7641) provides the allowance route.
   - `[failure.taxonomy]` row 1 and the ladder's definitions provide the classes.

### The final state
- **Layer.** `geom-brep` states the enclosure, and `topo` asks the questions.
  - `CoMeeting` holds the point and the reach as one value, with no accessor for the point alone.
  - Only the region knows the leg, its ends and the path.
- **Place along a leg.** The candidate's place, plus or minus the reach's image on the course. Along a ruling that image is the reach itself. Round a circle it is at most `R ÷ (R − r)` times the reach. An interval that wraps a whole turn's start does not decide the start.
- **Each question reads both ends of the interval, signed:** the start, a closed corner, an open apex, `off_leg`, and the in-band window (on its own arc).
  - Both ends one way: that is the answer.
  - Both ends within the band of the bound: graze, as a `Zero` does today.
  - Otherwise: a straddle (`k_stats::straddle`, the signed form of `decide_reaching`).
- **Order.** `offer` pushes spans. `closest` certifies the closest crossing by interval gaps, as `first_count_as` does for the solid's ray. A tie grazes; a straddle is classed as below.
- **Section side.** `section_of`'s signed margin, read with the same allowance and classed the same way.
- **The reach says what moves it.** This is derived from how the door closed the bracket, not stored as a second fact:
  - the band, for a band bracket;
  - the box, for an enclosure scalar;
  - the edge's own step, for a proved bracket of adjacent floats at a rounded scalar (`Closing::Proved` with `ScalarLanes::ROUNDED`).

### What a straddle is (likely)
The tree classes a kept reading by its cure.
- `RayFault`'s rule is "a reading a tighter ε could decide otherwise is never `Blocked`". "Met on definite decisions alone" is how a reader knows ε cannot decide it.
- `Rung::InBand` is "a margin a tighter tolerance would decide".
- `[failure.taxonomy]` gives `Limit` as "no tolerance moves" and calls a straddling enclosure "curable by subdivision".

| straddle | cure | kept as | user sees, if no path settles |
|---|---|---|---|
| both bounds definite; reach set by the band (shallow `f64`) | a tighter ε | in band | `Escalated`, naming the face and the straddle's reading |
| both bounds definite; reach set by the box (`Interval`) | subdivision | in band | the same; the driver bisects |
| both bounds definite; reach only the edge's float step (steep `f64`) | loosening ε past the step, or a finer parametrization | blocked: `CrossingUnread` | `SplineCrossingUnread`, naming the edge |
| one bound within the band, the other definite | a tighter ε | in band | `Escalated` |

- **Why steep is not in band.** Its bounds are decided past the band, and neither the pose nor its bracket reads ε. An in-band filing would also end on "subdivide the parameter box", which narrows nothing at `f64`.
- **Strictly, steep is the ladder's `Unsettled`.** A coarser band settles it, and its ending is `KERNEL_LIMIT_RECOURSE`. `RayFault` cannot spell that, so `Blocked` is the nearest class it can.
- **No straddle is a silent graze.** If every path grazed, the walk would tell the user to move the point and hide the cause.
- **The steep row is rare.** It can only arise on edges whose float step exceeds the band.

### Worked example
- **Shallow** (sine 10⁻³, band zero 10⁻⁹; reach about 2·10⁻⁵ m along a ruling). The corner stands 5 µm past the candidate.
  - The candidate alone says "short", but the model's crossing may lie about 15 µm past the corner.
  - The interval runs from −15 µm to +25 µm against the corner: a straddle. It is kept in band and the next path is read.
  - With the corner 50 µm on, the crossing is decided short.
- **The measured fixture.** The crossing is `0.5 ± r`, with `r ≥ 2.4·10⁻⁷` (the float step), against an end at `+1.2·10⁻⁷`.
  - This is a steep straddle, so the path is blocked on the edge even though the candidate was right.
  - The optional change below would answer it instead.

### Alternatives
- **The `Place` read at each scalar.** This refuses every shallow and every `Interval` crossing. Order would also need nested readings over two brackets.
- **`meet` placing the meeting on the leg's span.** Order still needs the interval in `region`, so one place would be read in two crates.
- **Every straddle in one class.** Any single class misfiles one of the rows in the table above.

**Reversible:** yes. The reach is one value, and its kind is derived.

**Optional, for you (lean: yes, as a later unit; likely sound).** The steep row exists only because the door states the whole bracket even where the walk has proved a tighter bound. The walk requires the bracket's middle to read on the plane, and it already bounds the crossing's sine from below (`root_lever`). So the model's crossing lies within zero ÷ that sine of the candidate.
- **The change:** the door would state `min(bracket, zero ÷ sine)`.
- **What it buys:** every straddle becomes curable by ε or by the box. That leaves one class (in band), no kind on the reach, and the measured case answers again.
- **What it costs:** it amends DL5.2's "the enclosure's length along the edge", which you approved on PR 8145, so it is your call.

**Confidence:**
- The recommendation: likely.
- Premises 1–3 and 6: sure.
- Premises 4–5, the straddle table and the optional change: likely.

## For the orchestrator

- **Moved and answered** (see the top of this reply):
  - Split 1 moved to B's three rows, refined: the steep row's exact class is `Unsettled` / `KERNEL_LIMIT_RECOURSE`, which `RayFault` lacks.
  - Split 2 held.
  - My round-1 arguments are answered.
- **What the tree does with each class** (read, not run).
  - **The walk** (`ray_walk::walk`):
    - A graze or an unread path becomes `Passes`. If every path passes, the refusal is `RegionRayExhausted`: "move the point".
    - `InBand` is kept. It becomes `Escalated { face, diag }` with standing `Margin`, and `Kept::of` gives in band.
    - `Blocked` is kept and ranked first. It becomes `SplineCrossingUnread` with standing `Limit` (confined).
  - **The ending for a straddle's escalation.** Its hull touches zero, so `MarginDiag::shows` gives `Unresolved` and `Indeterminate::reading` gives `KindLever::Subdivide`: "subdivide the parameter box for a tighter enclosure, or …".
    - No tolerance is offered, even for a shallow straddle that a tighter ε cures.
    - That is a defect of `k_stats::straddle`'s diagnostics at a rounded scalar (B flagged the same). File it beside `the-crossing-reach-left-second-homes`.
  - **The driver** (`editor_core::drive`, at `Interval` leaves):
    - The first logged escalation speaks. A straddle is not a sliver, so it is `Refinable` and the leaf bisects.
    - A `Blocked` with no logged escalation falls to `classify_replay`'s read (2), which bisects it as `Failed`.
    - So both classes bisect, and on a coarse edge both run to budget. The class is observable only at `f64` and in the refusal's text.
  - **No scalar ladder re-runs an `f64` in-band refusal at `Interval`** that I can find in the tree. The `f64` pass and the driver's leaves are separate runs.
- **The kind on the reach is earned.**
  - It is observable at `f64` in the refusal's identity, text, standing and rank.
  - It is derived from the `Held` bracket's `Closing` and `ScalarLanes::ROUNDED`.
  - The conic's `Bisected` and the line's `Advance` need the same reading. I did not check them.
- **`CrossingUnread`'s text for the steep cause** should name the true levers: loosen ε past the edge's step, reparametrize the edge, or test another point. Its doc should drop "or along a stretch".
- **PR 9176's rows.**
  - "Two halves" is blocked only on steep step reaches, and in band otherwise.
  - "The axis beside one half" becomes in band unless both ends read `Zero`.
  - The shallow "stretch" is read where clear, and in band otherwise.
  - Mutants M7 and M8 need restating.
- **Second spelling (carried over).** `Along::decide_every`'s `Neither` goes to `PlaceWhy::Reach` and then to blocked, at the edge's own ends. Classed by cure, it should follow the table above. That change is in `cross.rs`, so it is its own unit.
- **Carried over.**
  - For solved roots, the leg-across-edge arm reads the leg's end twice: by chord in `meet` and by place in `offer`.
  - `Crossings`' doc ("compares only one crossing's advance with another's") needs updating.
  - `Along::metres` needs `Bounds`.
  - Nothing was built or run.
