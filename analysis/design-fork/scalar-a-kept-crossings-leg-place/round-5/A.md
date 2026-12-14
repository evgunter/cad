I settled the four questions from the tree, and the third one changed my lean on the cap from yes to no. The cap is sound, and every proposed crossing it touches loses its straddle. But it can only bind on edges where the walk already blocks most crossings before a leg reads them. That is too little to put back a term Ev approved removing.

**What moved me**
- **Question 2.** `walk::settle` proposes a crossing only where its candidate reads on the plane. Every other crossing reaches `landings` as `Unsettled::Meter`, which blocks the path on the edge (`region.rs:449–468`).
  - The cap can bind only where the float step's image along the edge is longer than 2·zero ÷ sine.
  - On such an edge the walk proposes at most half the crossings: about zero ÷ (sine × step image) of them. On the fixture's edge that is 1e-9 ÷ 2.4e-7, about 0.4%.
  - The cap shortens the reach of every proposed crossing on that edge, and of no other crossing anywhere.
  - Its whole gain is that some of that 0.4% answer on the first path instead of being set aside in band, and another path usually answers them anyway. Nothing the user sees without it is false.
- **The cost.** It puts back, as a cap, the band ÷ sine term Ev approved removing on PR 8145. It also rests at `f64` on the pose question PR 9181 still has open with Ev.

**Is my earlier argument answered?** In part.
- Two facts of mine stand:
  - The walk does require the middle to read on (question 1 below).
  - The cap removes every coarse-edge straddle. B's "the bracket and its straddle return" for a root halfway between two floats describes a crossing the walk blocks on the edge before any leg reads it.
- My case for asking Ev is answered by the arithmetic: the cap is sound and in line with DL5.2's principle, but it buys almost nothing.

**The four questions, from the tree**
1. **B's claim about `settle` is wrong** (sure). `closed` never reads the middle, but the walk does, on every crossing it returns.
   - `read` ends in `settle(net, shadow, band, meetings, &off)` (`walk.rs:398`).
   - For each `Meeting::Crossing(t, bracket)`, with `t = mid_param(lo, hi)` from `closed`, it decides `decide(ROOT_ON, off(t).1, band)`.
   - It proposes the crossing only on `Zero` (`walk.rs:1381–1382`). Otherwise it opens a window: `Unsettled::Meter { row: ROOT_ON }`, or `Escalated`.
   - So every proposal that `cross` → `co_surface` → `meet` hands on has passed this check. The region path never runs the storing door, and does not need to. C read this right.
2. **What fraction the cap changes: all proposed crossings on a coarse edge, none elsewhere** (likely, by arithmetic).
   - On a steep crossing with an ordinary parameter, the bracket's image (about 1e-16 m) is far below 2·zero ÷ sine, so the cap never binds.
   - Where the step's image exceeds 2·zero ÷ sine, the candidate (one of the two floats) reads on only if the root lies within zero ÷ sine of it. That is a share of zero ÷ (sine × step image) of the crossings, under one half, and 0.4% on the fixture's edge.
   - The rest are blocked on the edge as the composite's limit, with or without the cap.
   - So B's "under 1%" is the share the walk proposes at all, not the share the cap changes.
3. **`Reach::along`'s contract fixes the factor at two** (sure).
   - `solved::Reach`: "every candidate the check admits has its point … within `along` of the admitted candidate's point".
   - `Reach::along`: "How far another admissible candidate's point lies from the admitted one's".
   - `Proposal::along`: "how far along the carrier another candidate its check would admit lies".
   - DL5.2: "how far another admissible candidate could lie from it".
   - A leg needs only the root's bound (factor one), as C says. But the leg reads its reach through `Proposal::along`, and the storing door reads the same value, so one value has one contract.
   - A factor of one would need a second accessor with a root contract. That is not worth it: today's reach is already a whole bracket around a candidate at its middle, so the tree already carries a factor-two slack, and the factor changes no class.
4. **B's pose point changes the wording, not the lean on its own.**
   - I had already limited the cap to crossings closed on proved sides. At `f64` those are exactly the crossings posed steep, where PR 9181's sentence 1 reads the root as a real number. At `Interval` every closing is proved, and the bound is an enclosure.
   - So the cap must be worded "for a crossing posed steep", and at `f64` its soundness waits on PR 9181's pose.
   - Combined with question 2, the pose point narrows the cap's domain to steep crossings that the walk proposes on coarse edges. That narrowing is what moves my lean.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**The one question (lean: no, likely).** Should the ring composite's door state, for a steep crossing, the lesser of two lengths: its bracket, and twice the band's zero divided by a lower bound on the crossing's sine? Today it states the bracket alone.
- **It is sound (likely).** The walk proposes a crossing only where its candidate's point reads on the leg's plane. It also bounds the crossing's sine from below over the piece that holds it. So the model's crossing lies within zero ÷ sine of the candidate, and any other admissible candidate lies within twice that.
  - This holds only where the crossing is posed steep, which is where PR 9181's first sentence reads its root as a real number.
- **Why no.** It can bind only on an edge whose parameter steps, per float, farther than twice the zero over the sine (for example a parameter near 10⁹).
  - On such an edge no float reads on for most crossings, and the walk already blocks them on the edge. It proposes only about zero ÷ (sine × step) of them: 0.4% on the measured edge.
  - The cap shortens the reach of those few. The ones near a corner are set aside today and are usually read on another path.
  - The real cure for such an edge is its parametrization, which the cap does not touch.
- **The cost.**
  - It puts back, as a cap, the band ÷ sine term you approved removing on PR 8145.
  - It re-words DL5.2's "for a crossing parameter, the enclosure's length along the edge".
  - It waits at `f64` on the pose that PR 9181 asks you about.
- **If yes.** It is one value at one door. It never lengthens a reach, so nothing PR 8145 gained returns. The measured fixture would answer again.
- **What would change my lean:** coarse edges turning out to be common in real models.

**The unit, agreed by every analysis (no ruling needed).** A searched crossing leaves `OnSurface::meet` as its point *with its reach*, the door's bound along the edge. The region path places the crossing on a leg as an interval, `[s − r, s + r]`. It decides the leg's start, its end, and the order of two crossings on that interval, with the reach as an allowance (DL5.2's route, approved on PR 7641).
- `meet` reads the section side the same way, instead of at each scalar of the bracket.
- Where the allowance leaves a question open (a *straddle*), the path is set aside **in band**, with its margin kept, and the walk reads the next path. Every straddle takes this class. A reading is zero only where both bounds read zero.
- The leg part and the section-side part land together. The section-side move is what lets long brackets reach the leg, and there the candidate alone can be wrong.
- No ratified text changes.
- **What you would see if no path settles:** the solid's in-band refusal, naming the face and the straddle's reading, ending "move the point clearly inside or outside the face".

### Terms
- **Candidate:** the parameter a search proposes, which is the middle of its bracket.
- **Bracket:** the parameters the search proved hold the model's crossing.
  - At `f64`: two adjacent floats for a *steep* crossing, or a band bracket about 2Kε ÷ sine long for a *shallow* one.
  - At `Interval`: a few ulps plus the members' spread.
- **Reach:** how far along the edge another admissible candidate can lie, in metres.
- **Allowance:** the reach subtracted from and added to a margin, each result decided against the band.
- **Straddle:** those two decisions disagree.
- **In band:** the path is set aside on a reading a tighter tolerance may decide, and that reading is kept.
- **Graze:** the path is set aside on a zero reading, and nothing is kept.
- **Coarse edge:** an edge whose parameter steps, per float, farther along it than the band's zero over the sine.

### Premise check
1. **The defect is the hand-on** (sure). `CoMeeting` carries a searched meeting as its candidate's point alone. So `Leg::place`, `short_of_end`, `off_leg` and `Crossings::closest` all read the candidate.
2. **The measured case is not a wrong answer** (sure).
   - The candidate reads on, and the model's root is about 10⁻⁹ m from it.
   - The bracket's other float is 240 zero bands off the plane, and the door refuses it.
3. **The live exposure is latent** (sure). Today the section side refuses every shallow `f64` and every `Interval` crossing. Once it reads by reach, those crossings reach the leg.
4. **The start is no safer than the end** (likely). A shallow reach runs along the leg.
5. **The face side read at the closest crossing needs no reach** (likely). Its sign is the edge's slope sign across the leg's plane, which the walk proved constant.

### The final state
- **Layer.** `geom-brep` states the bound and `topo` asks the questions.
  - `CoMeeting` holds the point and the reach as one value.
  - Only the region knows the leg, its ends and the path.
- **Place along a leg.** The candidate's place plus or minus the reach's image on the leg: the reach itself along a ruling, and at most `R ÷ (R − r)` times it round a circle.
- **Each question reads both bounds, signed:** the start, a closed corner, an open apex, `off_leg`, and the in-band window.
  - Bounds that agree give the answer.
  - Both zero is today's zero.
  - Anything else is a straddle (`k_stats::straddle`), filed in band.
- **Order.** `closest` certifies the closest crossing on spans, as the solid's ray already does.
- **Section side.** `section_of`'s margin is read with the same allowance and filed the same way.

### Worked example
- **Shallow:** sine 10⁻³, zero 10⁻⁹, a reach of about 2·10⁻⁵ m along a ruling, and a corner 5 µm past the candidate.
  - The bounds are −15 µm and +25 µm: a straddle, so the path is set aside in band. Today it answers "short", which may be wrong.
  - With the corner 50 µm on, the crossing is decided short.
- **The measured fixture:** sine about 1, an end 1.2·10⁻⁷ m from the candidate.
  - With the bracket as reach (2.4·10⁻⁷ m), it is a straddle, filed in band.
  - With the cap (about 2·10⁻⁹ m), it is decided short.
  - The same edge, with its root halfway between two floats, is blocked on the edge either way.

### Alternatives
- **Read the `Place` at each scalar.** This refuses every shallow and every `Interval` crossing.
- **Place the meeting on the leg inside `meet`.** Order still needs the interval in the region.
- **Blocked, with a kind on the reach, for coarse-edge straddles.** A looser tolerance moves them, and "no way through yet" would be false. Withdrawn.
- **Graze where one bound reads zero.** At an open end this drops a crossing the other bound places on the leg.
- **Cap at zero ÷ sine, the bound on the model's crossing alone.** That breaks the reach's contract (every admissible candidate) for a factor that changes nothing.

**Reversible:** yes, both the unit and the cap.

**Confidence:**
- The unit: likely.
- Premises 1–3: sure. Premises 4–5: likely.
- The cap's soundness and its reach in practice: likely.
- That it changes what you approved: sure.
- The lean: likely.

## For the orchestrator

- **Where the lanes stand on the cap.** B leans no, I lean no, and C leans yes as a later unit. All three agree it is sound only for crossings posed steep, is worded `min(bracket, 2·zero ÷ sine)`, and is Ev's call.
  - B's grounds 1 (`settle`) and 3 (the straddle returns) are factually wrong.
  - B's grounds 2 (the share) and 4 (the pose) hold, read as above.
- **Where to ask.** Given two "no" leans, put it to Ev as one optional line on PR 9181. That PR is open, edits the same DL5.2 phrase, and its sentence 1 is the cap's premise. Do not open a PR of its own. It does not block the leg unit.
- **If Ev says yes, the mechanics.**
  - `closed` keeps `root_lever` (1 ÷ s) on a crossing closed on proved sides. A bracket spanning a knot takes the larger of its two pieces' levers.
  - `Held::along` states `arc = min(length, 2·zero·lever)`. `over` is unchanged.
  - The dual side carries the cap, and the storing door's reach follows it.
  - Only the ring composite needs it: a leg's section surfaces are planes. The conic and spline-chart doors keep their brackets.
- **The tree facts cited above:**
  - `walk.rs:398` and `:1381–1382` (`settle`, `ROOT_ON`);
  - `region.rs:449–468` (the composite's limits blocked on the edge);
  - `solved.rs` `Reach` / `Reach::along`, and `cross.rs` `Proposal::along`;
  - `posed` and `root_lever`;
  - `mid_param` gives `t`;
  - PR 8145's body and Ev's review ("otherwise looks good");
  - PR 9181's rejection of "main's ε ÷ sine reach".
- **The unit's mechanics (agreed).**
  - A signed sibling of `decide_reaching` in `geom_core::solved`: agreeing signs give the answer, otherwise `k_stats::straddle`.
  - PR 9176's reach windows move from `Blocked(CrossingUnread)` to in band. `CrossingUnread` keeps only the case where the walk bounds no reach.
  - Mutants M7 and M8 need restating.
  - `Along::metres` needs `Bounds`; watch the `no-extra-real-bounds` gate.
- **File it.** A straddle's ending says "subdivide the parameter box" and offers no tolerance at `f64`, even where a tighter one cures it (`Indeterminate::reading`). It belongs beside `the-crossing-reach-left-second-homes`.
- **Carried over.**
  - `Along::decide_every`'s `Neither` → blocked, at the edge's own ends: its own unit on `cross.rs`.
  - `landings`' window-middle arm.
  - The leg's end is read twice on the leg-across-edge arm.
  - `Escalated` names the face, not the edge.
  - `Place::point()` and `Place::value()` are bare.
- **Not run.** Everything above is from reading at `7a3fd5cdae8`, `git log`, and the bodies and reviews of PRs 8145 and 9181.