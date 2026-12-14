I checked the tighter bound against the tree. It holds for a steep crossing, and with it the row I argued over in round 2 goes away. I now file every straddle in band, with no kind on the reach, as B and C do. The cap itself is a change Ev approved removing on PR 8145, so it goes to Ev as one question.

**What moved me**
- **B's round-2 point.** A looser band also moves a steep coarse-edge straddle: a zero wide enough to cover its reach reads both bounds `Zero`. So `Blocked`'s own test fails too ("a limit no tolerance moves", `Evidence` and `RayFault::Blocked`). I had argued that `Blocked` was the nearest spelling of the ladder's `Unsettled`. It is no nearer than in band; both are misfits.
- **C's point.** A kind derived from `Closing::Proved` files `Interval` brackets wrongly. On a coarse edge an `Interval` bracket is a few of the same float steps, and subdivision does not narrow it. My table called it curable. C is right.
- **The tree.** The walk already proves what the tighter bound needs (question 1 below). With the bound, the band sets every straddle's reach, so in band is the class that names the actual cure for all of them, at `f64` and at `Interval`.

**Is my earlier argument answered?** Yes.
- My round-2 point stands as a fact about the reach as the door states it today: on a coarse edge no tighter ε decides it. But that does not make `Blocked` right.
- Its premise is a reach set only by the edge's float step. That is what the door states, not what the walk proved.
- I withdraw the kind on the reach and the `Blocked` row.

**The coordinator's three questions, settled from the tree**

1. **Is the tighter bound sound?** Yes, for a steep crossing (likely). What the tree proves:
   - **The candidate reads on.** `walk::settle` proposes a crossing only where its candidate, the bracket's middle, reads `Zero` on the plane's signed distance (`ROOT_ON`, `walk.rs:1381`).
     - `admit_stored` reads the same again (`on_residual` → `decide_admit`), plus `inside()` and the two ends' sign change.
     - So at `f64` the computed value satisfies |r(c)| ≤ zero. At `Interval` every member's does, because `Interval::sign_within` reads `Zero` only for an enclosure wholly within ±zero.
   - **The slope is bounded.** The piece's slope row is proved one-signed. `root_lever` bounds from below the distance's rate per metre of arc over the part of the piece within the band (`within_the_band`).
     - The bound is s = the least slope coefficient ÷ (divisor · max|D|² · speed · Δt). The divisor is one on the leg's plane (`divisor`, `Meters::Plane`).
     - The walk reads s only to pose the crossing (`posed(far × root_lever)`) and then drops it: `Bracket::Crossing(Bisected, Closing)` holds no sine.
   - **So the root is close.** The candidate and the model's root both lie in that monotone part. Hence the root lies within |r(c)| ÷ s ≤ zero ÷ s of the candidate along the edge. Any other admissible candidate also reads `Zero`, so it lies within zero ÷ s of the root, which is up to 2·zero ÷ s from the candidate.
   - **Only for steep crossings at `f64`.** There the bound holds as real numbers only inside the pose (L ÷ s within the box), where the residual's rounding over the sine stays under the admission floor. That is PR 9181's sentence 1: "within R the root is read as a real number".
     - A shallow crossing's place is not posed this way. PR 9181 holds it in a band bracket for exactly this reason, and rejects "main's ε ÷ sine reach".
     - At `Interval` every closing is proved and the enclosures carry their own rounding.
   - **Which bound the leg needs.** The leg needs the model's root, because it counts where the model's edge crosses the leg, and zero ÷ s suffices for that. DL5.2's reader rule asks for "the answer every admissible candidate gives", which is the 2·zero ÷ s bound. The factor of two changes no class. So the door should state the every-candidate bound: min(bracket, 2·zero ÷ s).

2. **Is it a faithful reading or a change?** Faithful to DL5.2's principle, but a change to the instance it gives and to what Ev approved (likely).
   - **The principle fits.** "How far another admissible candidate could lie from it" names min(bracket, 2·zero ÷ s), because the check admits only parameters inside the bracket whose point reads on.
   - **The parenthetical is looser.** "The enclosure's length along the edge" is a sound but looser instance. Its "enclosure" is the one the check's sentence names, "the enclosure of the model's root its search proved", which is the bracket.
   - **Provenance.** `git log --all -S'length along the edge' -- crates/geom-core/README.md` finds only 3606d1cebb7, "[ev] DL5.2: a searched crossing's check encloses the root" (PR 8145).
     - Ev's review there: "otherwise looks good".
     - The PR body says: "It is the enclosure's length along the edge and nothing else. No `zero × lever` term", and "`Along` … loses `lever`, the band ÷ sine term".
     - So Ev approved deleting the sine term, and bringing it back is Ev's call even though no word of the principle changes.
   - **How the cap differs from what was deleted.** The deleted term was added to the arc, so the reach was never shorter than the zero and nothing could read on a trim edge. A cap never lengthens today's reach, so none of what PR 8145 removed comes back.
   - **Where to ask.** PR 9181, an open `[ev]` PR, adds a clause after the same phrase, and its sentence 1 is the cap's premise. The question fits there.

3. **With the cap, does a steep straddle still arise, and in which class?**
   - Both bounds definite needs a reach of at least the escalation. With the cap that needs a sine under 2·zero ÷ escalate (0.2 at the rows' band) and a bracket at least that long.
   - It can arise. But its reach is then at most 2·zero ÷ s, the band's own stretch, which shrinks as ε tightens. A tighter ε decides it, unless the corner lies on the root itself, which is also true of any shallow straddle.
   - So it files in band, and in band then names the actual cure for every straddle. On ordinary edges the bracket is shorter than the cap and nothing changes.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely); this part needs no ruling.** A searched crossing should leave `OnSurface::meet` as its point *with its reach*: how far along the edge the door bounds the model's crossing from that point.
- The region path places the crossing along a leg as an interval, `[s − r, s + r]`. It decides the leg's start, its end, and the order of two crossings on that interval, carrying the reach as an allowance.
- `meet` reads the section side the same way, instead of at each scalar of the bracket.
- Where the allowance leaves a question open (a *straddle*), the path is set aside **in band**, its margin kept, and the walk reads the next path. There is one class for every straddle. A reading is zero only where both bounds read zero.
- Both parts land together: moving the section side onto the reach is what lets long enclosures reach the leg.

**One question for you (lean: yes; likely sound).** For a steep crossing, the door should state the lesser of two lengths: its bracket, and twice the band's zero divided by the crossing's least sine.
- **Why it holds.** The walk proposes a crossing only where its candidate reads on the plane, and it already bounds the crossing's sine from below. So the model's crossing lies within zero ÷ sine of the candidate, and any other admissible candidate within twice that.
- **What it buys.** On an edge whose parameter steps coarser than the band, the bracket is one float step, far longer than that bound. With the cap, every straddle's reach shrinks with the tolerance, so "in band" (a tighter tolerance may decide it) is true of every one. The measured fixture answers again instead of being set aside.
- **What it changes.** DL5.2's parenthetical gives the bound as "the enclosure's length along the edge", and on PR 8145 you approved deleting the sine term. The cap brings the term back as a limit, never a sum. It can only shorten today's reach, so none of the trim-edge refusals PR 8145 removed return. The principle sentence, "how far another admissible candidate could lie from it", already names the capped bound.
- **Where it belongs.** It fits beside PR 9181's clause on the same phrase, and rests on that PR's first sentence: within the rounding reach, a steep root is read as a real number.
- **If no.** Straddles on coarse edges still file in band. No tighter tolerance decides them (a looser one does), so the refusal's advice is wrong for that rare case. Filing them as blocked would be wrong too.

### Terms
- **Candidate**: the parameter a search proposes, which is the middle of its bracket.
- **Bracket**: the parameters the search proved hold the model's crossing.
  - At `f64`: two adjacent scalars for a *steep* crossing, or a band bracket about 2Kε ÷ sine long for a *shallow* one.
  - At `Interval`: a few ulps plus the members' spread.
- **Reach**: an upper bound in metres on how far another admissible candidate lies along the edge.
- **Allowance**: the reach subtracted from and added to a margin, each result decided against the band.
- **Straddle**: those two decisions disagree.
- **Graze**: the path is set aside on a decided zero, and nothing is kept.
- **In band**: the path is set aside on a reading a tighter tolerance may decide, and that reading is kept.

### Premise check
1. **The defect is the hand-on** (sure). `CoMeeting` carries a searched meeting as its candidate's point alone. So `Leg::place`, `short_of_end`, `off_leg` and `Crossings::closest` all read the candidate.
2. **The measured case is not a wrong answer** (sure, for the rows' fixture). The bracket's other scalar is about 240 zero bands off the plane, so the check refuses it. The model's root is within about 10⁻⁹ m of the candidate. The edge's parameter steps 2.4·10⁻⁷ m per float.
3. **The live exposure is latent** (sure).
   - Today the section side refuses every shallow `f64` crossing and every `Interval` crossing.
   - Once the section side reads by reach, those crossings reach the leg. There the candidate alone can put them on the wrong side of a corner.
4. **The start is no safer than the end** (likely). A shallow reach runs along the leg; the boundary pre-pass bounds only the distance across the edge.
5. **The face side read at the closest crossing needs no reach** (likely). Its sign is the edge's slope sign across the leg's plane, which the walk proved one-signed.
6. **The first part changes no ratified text** (sure). DL5.2 provides the allowance route, and `RayFault` and the ladder provide the class.

### The final state
- **Layer.** `geom-brep` states the enclosure and `topo` asks the questions. `CoMeeting` holds the point and the reach as one value. Only the region knows the leg, its ends and the path.
- **Place along a leg.** The candidate's place plus or minus the reach's image on the leg: the reach itself along a ruling, and at most `R ÷ (R − r)` times it round a circle. An interval that wraps a whole turn's start does not decide the start.
- **Each question reads both bounds, signed.** This covers the start, a closed corner, an open apex, `off_leg`, and the in-band window.
  - Bounds that agree give the answer.
  - Both bounds zero is today's zero.
  - Anything else is a straddle (`k_stats::straddle`), filed in band.
- **Order.** `offer` pushes spans. `closest` certifies the closest crossing by the gaps between intervals, as `first_count_as` does for the solid's ray.
- **Section side.** `section_of`'s margin is read with the same allowance and filed the same way.
- **The door (your question).** The ring composite keeps the sine bound it already computes. For a crossing on proved sides, it states min(bracket, 2·zero ÷ sine). Shallow brackets keep their band bracket.

### What a straddle is (likely)
- **The rule.** `RayFault`'s rule is that "a reading a tighter ε could decide otherwise is never `Blocked`". `Kept::of` keeps every escalation with a readable margin in band.
- **Every straddle has a margin.** It carries one, the hull of its two bounds, and the walk sets the path aside either way.
- **What you see if no path settles.** The solid's in-band refusal names the face and the straddle's reading, ending "move the point clearly inside or outside the face".
- **The driver is unaffected.** The subdivision driver bisects on the logged escalation whichever class the walk files.
- **With the cap, in band is exact for every straddle,** because every reach is then at most the band's own stretch.

### Worked example
- **Shallow** (sine 10⁻³, zero 10⁻⁹; the reach is about 2·10⁻⁵ m along a ruling; the corner stands 5 µm past the candidate):
  - The bounds are −15 µm and +25 µm: a straddle, filed in band, and the next path is read. Today the path answers "short".
  - With the corner 50 µm away, the crossing is decided short.
- **The measured fixture** (sine about 1; an end 1.2·10⁻⁷ m from the candidate):
  - With the bracket as the reach (2.4·10⁻⁷ m), it is a straddle, filed in band.
  - With the cap (about 2·10⁻⁹ m), it is decided short, which is the model's answer.

### Alternatives
- **Read the `Place` at each scalar.** This refuses every shallow and every `Interval` crossing.
- **Place the meeting on the leg inside `meet`.** Order still needs the interval in the region, so one place would be read in two crates.
- **File straddles on coarse edges as blocked, with a kind on the reach.** A looser tolerance moves them, so "no tolerance moves" is false too. The driver acts the same either way, and only the rank and the words change.
- **Graze where one bound reads zero.** At an open end this drops a crossing the other bound places on the leg, which gives a wrong count.
- **Cap at zero ÷ sine, the bound on the model's crossing alone.** It changes DL5.2's reader rule for a factor of two that changes no class.

**Reversible:** yes. The reach is one value, and the cap is one term at one door.

**Confidence:**
- The recommendation and the class: likely.
- Premises 1–3 and 6: sure. Premises 4–5: likely.
- That the cap is sound for steep crossings, and that it changes what you approved rather than DL5.2's principle: likely.

## For the orchestrator

- **Where the lanes stand.** All three now agree on the first part: the reach travels with the point; every straddle is in band; a zero needs both bounds zero; there is no kind on the reach. What remains is the cap, which is an Ev question and does not block the leg unit.
- **The tree facts** behind the three questions (cited above this report):
  - `ROOT_ON` in `walk::settle`;
  - `root_lever` / `within_the_band`;
  - `divisor` returns one on `Meters::Plane`;
  - `posed`;
  - `Bracket::Crossing` holds no sine;
  - `admit_stored`'s `on_residual`;
  - `Interval::sign_within`'s zero;
  - provenance via 3606d1cebb7 and PR 8145's body and review.
- **The cap's mechanics.**
  - `closed` keeps `root_lever` (1 ÷ s) on a proved crossing's `Bracket::Crossing`. A bracket spanning a knot takes the larger of its two pieces' levers. The band's zero is already in hand there.
  - `Held::along` states `arc = min(length, 2·zero·lever)`.
  - `over` is unchanged: parameter readers compare floats against an adjacent-float bracket and decide.
  - The dual side carries the cap, and `admit_stored`'s reach follows it.
  - The leg meets only the ring composite's searched crossings, because its section surfaces are planes. The conic and spline-chart doors are not this unit.
- **Coarse edges at a tighter ε.** The candidate may stop reading on. The walk then refuses the crossing as `Unsettled::Meter`, which is its existing limit and is unchanged.
- **Where to ask Ev.** Add it to PR 9181 (open `[ev]`, same DL5.2 phrase, whose sentence 1 is the cap's premise), or open its own `[ev]` PR. PR 8145's approval of deleting the sine term is why it waits.
- **PR 9176's rows.**
  - "Two halves" is in band.
  - "The axis beside one half" is in band unless both bounds read zero.
  - The shallow "stretch" is read where it stands clear, and is in band otherwise.
  - Mutants M7 and M8 need restating.
  - `CrossingUnread` keeps only the composite's own case of no bounded reach.
- **File the endings defect.** A straddle's ending offers "subdivide the parameter box" and no tolerance, including at `f64` where a tighter ε cures it. It belongs in `Indeterminate::reading` / `sized_recourse`, beside `the-crossing-reach-left-second-homes`. B and C flag the same.
- **Second spelling.** `Along::decide_every` turns `Neither` into `PlaceWhy::Reach` and then blocked at the edge's own ends. By this rule it should be in band. That is `cross.rs`'s own unit.
- **Carried over.**
  - The leg's end is read twice on the leg-across-edge arm.
  - `Crossings`' doc needs updating.
  - `Along::metres` needs `Bounds`.
  - `Escalated` names the face, not the edge.
- **Nothing was built or run.** Everything above is from reading at `7a3fd5cdae8`, plus `gh api` reads of PRs 8145 and 9181.
