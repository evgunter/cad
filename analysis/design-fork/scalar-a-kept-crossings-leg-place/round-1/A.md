# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely):** treat a searched crossing's place along a leg as an interval, not a number. `OnSurface::meet` hands each meeting on with its point and its **reach**. The reach is how far along the edge any point of the door's bracket can be from the proposed candidate: zero for a closed-form root, and the bracket's length (`Proposal::along`) for a searched one. The region path then places the meeting along the leg as the interval `[s − r, s + r]`. It asks every question about that place on the whole interval, in `region.rs`: the leg asks whether the crossing is ahead of its start and short of its end, and `Crossings` asks which crossing comes first. (`Crossings` already holds such intervals for the solid's ray walk.) If the interval is decided one way throughout, the path answers. If a bound (the start, the end, or another crossing) lies within the band of the interval's end, the path grazes, as a `Zero` there does now. If the interval reaches past the bound on both sides, beyond the band, the path is blocked on that edge (`CrossingUnread`), as PR 9176 blocks a crossing whose candidates stand on both sides of the leg's section. In the same unit I would move that section-side reading onto the same reach. Then one rule decides where a meeting stands relative to its leg, across it and along it, and shallow and `Interval` crossings are read wherever they are clear, rather than all being refused.

### Terms
- **Candidate**: the parameter the door proposes for a searched crossing. **Bracket**: the parameters its search proved hold the true crossing. At `f64` that is two adjacent scalars for a steep crossing, or a band bracket about 2·escalate ÷ sine long for a shallow one. At `Interval` it is a few ulps.
- **Reach `r`**: an upper bound on the edge's length over the bracket, in metres. Every point the bracket holds, the true crossing included, lies within `r` of the candidate's point.
- **Graze**: this path is set aside and the walk tries the next one, silently. **Blocked**: also set aside, but kept as evidence that names the edge, and it becomes the refusal if no path decides.

### Premise check
1. **The defect is the hand-on, not the leg's end** (sure). `CoMeeting` carries a searched meeting as its candidate's point alone. The `Place` and its bracket stop inside `meet`, and every reader after it takes that point to be the crossing. The leg's end is one of four such readers in `region.rs`:
   - `Leg::place`'s start test (`advance_as` on a ruling, `apart_as` round a circle);
   - `Leg::short_of_end`;
   - `off_leg`, for an unsided meeting and for the centre of an in-band window;
   - `Crossings::closest`'s order.
2. **The start is not protected by the boundary pre-pass** (likely; by arithmetic, not measured). The pre-pass places the query point off the edge past the band. That bounds the *true* crossing's distance from the start by about the band, but the reach can be far longer: at least 2.4·10⁻⁷ m on the measured fixture against a zero of 10⁻⁹ m, and about 2·10⁻⁵ m for a shallow bracket. So a cylinder's endless ruling is exposed at its start just as a bounded leg is at its end, and so is every round leg.
3. **The face side read at the closest crossing is not in this class** (likely). `heading · (N × τ)` is the sign of the edge's slope across the leg's plane. The ring composite proved that slope one-signed over the monotone piece that holds the bracket, so no candidate reads the other sign.
4. **Today only steep `f64` crossings reach the path** (sure). `decide_each` reads a shallow band bracket, and every `Interval` bracket, as a stretch, and `meet` refuses those before they reach the path. A long enclosure reaches the leg only once the section side stops refusing stretches (part 2).
5. **No ratified text changes** (sure). DL5.2's paragraph, which Ev ratified on `[ev]` PR 7641, already names this route: a reader "carries the check's bound as an allowance".

### Part 1: the recommended final state
- **Stated once, by the door that knows it.** The reach comes from the composite (`Proposal::along`) and travels with the meeting: `CoMeeting` carries its point and its reach together. Nothing downstream holds the point without the reach.
- **The leg turns the reach into places.**
  - A ruling's advance moves no farther than the point moves.
  - A circle's arc moves at most `R ÷ (R − r)` times as far.
  - `Leg::place` returns the interval, decided against the start and against a bounded leg's end. An open end (a cone's apex) reads as today: any part of the interval at or past it is off the leg. A whole-turn circle reads its start as `apart_as` does, on the interval's near end.
- **Order is read on intervals.** `offer` pushes each crossing with `Crossings::push_span`. `closest` certifies the closest crossing only where every other crossing's interval starts definitely after its interval ends, which is the reading `first_count_as` already gives the solid walk. So one representation of "a crossing somewhere in `[from, to]` along a ray" serves both walkers.
- **Where the interval does not decide**, the path does what PR 9176's table does for the section side, so a reader never answers from the candidate:

| the interval against a bound (start, end, another crossing) | the path |
|---|---|
| decided one side throughout | answers |
| the bound within the band at one end, one side otherwise | grazes, as a `Zero` there does now |
| both sides, past the band | blocked on the edge (`CrossingUnread`). No tolerance moves the bracket at `f64` (steep) or at `Interval`, and another path's corner or start moves |

- **Meaning, for a long (shallow) enclosure or one that straddles an end.**
  - The crossing's place is every place its bracket holds.
  - "Short of the end" means the whole interval is short of it. "Before another crossing" means the two intervals are disjoint and in that order.
  - A long interval simply leaves more paths undecided near it. A crossing shallow against one family of legs is steep against the other: an edge running nearly along a ruling crosses the parallels nearly square. So the walk's other family usually decides it.

**Worked example (the measured fixture).**
- The candidate is placed at `0.5` along the ruling from `z = 0.3`, and the leg's closed end is at `0.5 + 1.2·10⁻⁷`.
- Today the path lands the crossing at `0.5`, short of the end, which is the candidate's answer.
- Recommended: the interval is `0.5 ± r`, with `r ≥ 2.4·10⁻⁷`, so it reaches past the end on both sides and the path is blocked on the edge. The next aimed path turns at a different corner and decides.
- With the end at `0.5 + 10⁻⁶`, the whole interval is short of it and the crossing lands as today.

**Costs and reversibility.**
- At `f64` on a steep crossing, the allowance is wider than reading the two scalars. A crossing within one scalar step's arc of a bound is refused where the two scalars might agree. That arc is 3·10⁻⁷ m at parameters near 10⁹, and about 10⁻¹⁶ m on a unit range.
- It is easy to reverse or tighten. The interval is one value behind one type, so a tighter enclosure (say, the hull of the bracket ends' places plus a curvature term) can replace the allowance later without touching a reader.

### Part 2: the section side on the same reach (lean: yes, same unit)
- **What changes.** PR 9176 reads the section side at every scalar of the bracket (`decide_each`). That refuses every stretch, so it refuses every shallow `f64` and every `Interval` crossing, however far it stands from the axis. Under part 2 the section side reads `section_of`'s signed margin (the distance from the section's bound) at the candidate, less and plus the reach. That is a signed form of `geom_core::solved::decide_reaching`. The verdict table stays as PR 9176 has it: a side, unsided, or unread.
- **Gains.**
  - One mechanism decides where a meeting stands relative to its leg, across it and along it.
  - `Interval` crossings are read wherever they stand clear. This answers the open P2 row on `Interval` stretches for this reader.
  - A shallow crossing is read wherever it stands clear by its band bracket.
- **Cost.** The same as part 1's: one scalar step's arc of conservatism at `f64` steep.
- `decide_each` stays where a reading is not a distance: `joined_on_face` walks a run at each scalar.

### Alternatives, as final states
- **B: `meet` places each meeting on the leg's span as well as the edge's** (lean against).
  - What it does: `meet` takes the bounded leg (it already takes the leg's span for its leg-across-edge arm) and decides start and end for every candidate, as `cross::place`'s `clear_of_ends` does for the edge.
  - For: the leg's extent is stated once inside geometry.
  - Against:
    - The order of crossings from different edges still needs the interval in `region`, so the place would be read in two crates.
    - The apex's open end, the whole turn and a leg running along an edge (`Leg::along`) are path semantics, and the last of these stays in `region` anyway.
- **C: hand the `Place` itself to the path and read every scalar** (lean against).
  - For: tightest at `f64` steep.
  - Against:
    - It refuses every shallow and every `Interval` crossing.
    - The order becomes a product of readings over two places.
    - `region` starts handling proposals.
- **Rejected patch: add the leg's end to `meet`'s `keep` fold.** It answers the end but not the start or the order, and it leaves the hand-on still dropping the enclosure.

Confidence: the recommendation, likely. Premises 1, 4 and 5, sure. Premises 2 and 3, likely.

## For the orchestrator

- **Assumptions.**
  - No probe was run. Premise 2 (the start) is arithmetic on the brief's numbers.
  - The `f64` value of `r` on the measured fixture is at least the 2.4·10⁻⁷ m the leg place moves per scalar. I did not see the fixture's y-component, so the edge's arc may be up to 3.4·10⁻⁷ m. The example's verdict holds either way.
  - I did not read the forbidden item file, `analysis/`, or other lanes' directories.
- **Brief corrections.**
  - "A ruling with no end has only its start, which the boundary pre-pass is argued to protect": this does not hold where the reach exceeds the band (premise 2). A row should check it: a query point between 10⁻⁸ and 10⁻⁷ m off `far_spline` on an endless ruling.
  - The brief lists three readers. There is a fourth in the same function: `landings`' in-band window arm reads `off_leg(edge.at(mid_param(window)))` and `on_leg` at the window's centre. That is a point standing for a window, which is the same class. Under the recommendation it places the window's whole extent.
- **Off-question findings** (file them as you see fit; none is fixed by me).
  - **The leg's span is read twice, on the leg-across-edge arm.** `meet` passes the leg's span through `Span` and its end rule (`Course::span`, read in `meet`), and then `offer` reads `short_of_end` on the same point. These are two readings of one end, by chord and by place, and they could disagree at the band. This affects solved roots only (circle, ellipse and spiric edges). It is the strongest argument for alternative B, and in the recommended state the path's reading becomes the only one.
  - **Doc text that changes with the recommendation.**
    - `Crossings`' doc says the fold "compares only one crossing's advance with another's".
    - `RegionRefusal::CrossingUnread`'s doc speaks only of the section's sides and stretches; it would also cover a bound along the leg.
    - The census, validate and refusal-text rows PR 9176 added for that variant would follow.
  - **Premise 3 needs a guard.** It rests on `heading × N` being plus or minus the leg plane's normal (rulings, great circles, meridians), or, on a parallel, on the sign of `τ`'s meridian component tracking `τ · axis` while `cos β ≠ 0`. A crest parallel of a torus, whose plane is tangent to the surface there, is the degenerate case. It is likely unreachable, because the walk grazes a tangential crossing, but it is worth a line in the doc where the side is read.
- **Relation to open rows.**
  - Part 2 answers `work/scalar/an-interval-crossings-bracket-is-a-stretch-at-every-reader-of-every-candidate.md` for `meet`, though not for `joined_on_face`.
  - It also weakens the case in `the-crossing-reach-left-second-homes.md` for keeping `decide_each` as the general door: within the leg path the allowance becomes the general form, and `decide_each` keeps the readings that are not distances.
- **Scope note.** Part 1 alone fixes the measured flip. Part 2 is what makes "a long enclosure" reach the leg at all. Without it, the brief's question about shallow and straddling enclosures is moot today.
