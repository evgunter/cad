**Design lane B, round 3 of the leg-place fork.** I read A's and C's round-2 replies in full. I settled the three questions from the tree at `7a3fd5cdae8` and from the history of DL5.2. Nothing was built or run.

**What moved me.**
- **A's driver correction is right.** I had already withdrawn the claim it answers in round 2. `classify_replay`'s read (2) bisects any failure that has not turned (`drive.rs`, the `_ => LeafVerdict::Bisect { .. Failed }` arm), and read (1) bisects first on the straddle's logged escalation. The driver bisects under either class, so the class is not observable there.
- **A's tighter bound made me pin down what the door proves.** The answer is below. The bound is sound only as `min(bracket, 2·zero ÷ sine)`, and only where the crossing is posed. It changes ratified text, and it does not remove the steep straddle.
- **On the class, nothing moved me.** The ladder's own definitions answer A's `Unsettled` reading.

**Is my earlier argument answered?**
- All three accept my round-2 fact: a looser band moves a coarse-edge straddle, and a tighter band never does.
- A's reply is that this is the ladder's `Unsettled`. The ladder rules that out on three counts, from its own text:
  1. **`Unsettled` has no margin.** `Rung::Unsettled` is a reading that "did not settle, on no margin and in a way the band moves". A straddle has a margin: `k_stats::straddle` builds the hull of its two bounds and logs it. `Refusal`'s doc reads `[failure.taxonomy]` 1(b) in a fixed order: "ranked by its margin where it carries one, kept in band where a tighter tolerance may decide it, and a limit otherwise". The margin test comes first, and `Kept::of` puts every readable margin in band.
  2. **`Blocked` sits at the opposite end of the ranking.** `Evidence` ranks blocked first, in band second, and unsettled last, "so a margin in band, which says how far the question is from deciding, is the refusal ahead of it". Filing an Unsettled-like reading as `Blocked` moves it from last place to first, ahead of every other path's margin. The `RayFault` spelling next to `Unsettled` is `InBand`.
  3. **Neither ending fits a coarse edge, and in band's does.**
     - `Blocked` here becomes `SplineCrossingUnread`, then `Refusal::Limit`, then `NOT_YET_ENDING`: "There is no way through yet". That is false for a coarse edge.
     - `KERNEL_LIMIT_RECOURSE` does not fit either. Its doc says it is "for the site that would otherwise name none", and that a refusal naming "a geometry lever ... names that instead, and no loosening at all". The region names a geometry lever: move the point.
     - In band's ending for a straddle is `Shows::Unresolved`, which gives that lever alone, and the lever is true.
- The tree's prose does have a gap: "a margin that only a looser band moves" fits neither `Kept` doc exactly. But both of the tree's functions, `Kept::of` and the 1(b) order, put it in band, and `Unsettled`'s own rationale ranks such readings below margins, never above them.

**Q1: is `min(bracket, zero ÷ sine)` sound?**
- **What `admit_stored` proves** (`certify.rs:3010–3110`):
  - the candidate lies inside the walk's bracket;
  - the residual's signs at the bracket's ends are read again (proved for steep, decided past the band for shallow);
  - `decide_admit` decides the candidate's residual `Zero` against the band.

  It then states `Reach { across: zero, along: the bracket's arc }`.
- **The door proves nothing about the sine.** The walk computes a lower bound only to pose the crossing (`posed(far * root_lever(..))`, `walk.rs:267`). `Along` carries `arc` and `over`, and PR 8145 deleted its `lever`.
- **The walk does not require the middle to read on.** `closed` (`walk.rs:723–795`) never reads it; only the storing door does. A region path never runs the storing door, because `meet` hands on `Place::point()` as a place.
- **What a sine bound would give.** Take an on-reading candidate and a sine bound `s` over the in-band part (`within_the_band` keeps every point not past the band). Then the root lies within `zero ÷ s` of the candidate, and every admissible candidate within `2·zero ÷ s`.
- **At `f64`, `s` is a rounded lever,** read as a real number only where the crossing is posed (steep). Shallow means exactly that the quotient residual ÷ sine is not read as a real number (`walk.rs:735–742`; PR 9181, sentence 1). So `zero ÷ sine` is no bound at `f64` on the very crossings where it would undercut an ordinary edge's bracket. On a steep crossing of an ordinary edge, the bracket (about 10⁻¹⁶ m) is already far shorter. The cap only changes anything on an edge whose float step's image is longer than `zero ÷ sine`.
- **Which bound a leg needs.** A leg decides about the model's crossing, which is the root (PR 8145: "the crossing is the model's root"), so `zero ÷ s` would make its answers true. But the reach is stated as "how far another admissible candidate's point lies from the admitted one's" (`Reach::along`, `solved.rs`), and DL5.2 has a reader give "the answer every admissible candidate gives". That needs `2·zero ÷ s`. A reach of `zero ÷ sine` breaks its type's contract by up to a factor of 2.

**Q2: is the tighter bound a reading of DL5.2 or a change to it? A change.**
- The parenthetical was written by Ev's own `[ev]` commit `3606d1cebb7` (PR 8145, merged 2026-12-04). It replaced "the reach along the edge" with "the enclosure's length along the edge". It also deleted "which lies elsewhere by up to the band over the sine of the crossing angle".
- The PR body Ev approved says: "It is the enclosure's length along the edge and nothing else. No `zero × lever` term", and "`Along` keeps `arc` and `over` and loses `lever`, the band ÷ sine term".
- Open `[ev]` PR 9181 lists "keeping main's ε ÷ sine reach, which #8145 retired" among its rejected options.
- The principle sentence on its own would allow `min(bracket, 2·zero ÷ sine)`, because the admissible set is where both of the check's conditions hold. But the parenthetical is not a loose example. It is the choice 8145 made: the proved enclosure rather than any band ÷ sine quantity. And the sine's standing at `f64` is the pose that PR 9181 still has in front of Ev.

**Q3: does a steep straddle survive the tighter bound? Yes, on almost every crossing where it arose.**
- Where the candidate does not read on, no check tightens the bracket. On a coarse edge the candidate reads on only when the root lies within `zero ÷ sine` of that float: about `zero ÷ (sine × the step's image)` of crossings, under 1% on `far_spline`'s edge.
- The fixture is in that 1% by construction: its root is `lo + 3·10⁻¹⁰`. With the root mid-step, no float reads on, and the bracket and its straddle return.
- With the cap, a straddle with both bounds definite can also arise where `2·zero ÷ sine` is past the escalation. That one shrinks with the band, so it is in band on every reading.
- The surviving case takes the class above: in band.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**Recommendation (likely).**
- A searched crossing should reach the region path as its point *with its reach*: an upper bound, in metres, on how far along the edge its proved bracket runs.
- The path then decides every question of place with the reach as an allowance:
  - ahead of the leg's start;
  - short of its end;
  - which of two crossings comes first.
- The co-surface arm (`OnSurface::meet`) reads a meeting's section side the same way, not at each scalar of its bracket.
- Where the allowance leaves a decision on both sides (a *straddle*), the path is set aside in band and the walk reads its next path.

This applies DL5.2 ("carries the check's bound as an allowance", ratified on PR 7641) with the reach your PR 8145 fixed: the enclosure's length. No ratified text changes, and nothing here asks you for a ruling.

**The premise, corrected.**
1. **The measured case shows no wrong answer.** (Sure for `far_spline`, by arithmetic.)
   - The bracket's other scalar stands 2.4·10⁻⁷ m off the ruling's plane, 240 zero bands, so the storing door's check refuses it.
   - The model's root is about 10⁻⁹ m from the candidate.
   - The edge's parameter, near 10⁹, steps more coarsely than the band. On an edge that resolves the band, a steep bracket is about 10⁻¹⁶ m long.
2. **The real exposure is a long enclosure, and none reaches the leg today.** (Sure.)
   - A shallow `f64` bracket is about 2Kε ÷ sine long: 2·10⁻⁵ m at a sine of 10⁻³.
   - PR 9176's section side refuses every such crossing, and every `Interval` one (filed at P2). The two readers are designed together.
3. **The defect is a type.** (Likely.) `CoMeeting` is a point, so the enclosure is dropped as `meet` hands it on. Every later reader reads the candidate alone, by construction.
4. **The leg's start is no safer than its end.** (Likely.) A shallow reach runs along the leg for about the band divided by the sine.

**The final state.**
- **Who does what.** `geom-brep` states the enclosure, and `topo` asks the questions.
  - `CoMeeting` holds its point and reach as one value, with no accessor for the point alone.
  - The reach is `Proposal::along`'s arc. It is zero for a closed-form root or an end's meeting.
- **A place along a leg is an interval:** the point's place, plus or minus the reach's image on the course.
  - Along a ruling, the image is the reach itself.
  - Round a circle, it is about `R ÷ (R − r)` times the reach; past that, the reading refuses.
- **Each decision reads both bounds.**
  - Bounds that agree are the answer.
  - Both `Zero` is today's zero: a graze at a closed end, off the leg at an open one.
  - Every other pair is a straddle, in band: a bound in band, a `Zero` against a sign, or opposite signs.
  - The rule is the same at the start, a closed corner, an open apex, `off_leg`, and `landings`' in-band window, which today is read at its middle.
- **Order.** `Crossings` decides the gap between two crossings with both reaches as its allowance, and certifies the closest crossing that way. A tie grazes, and a straddle is in band.
- **Section side.** `meet` decides each section margin with the reach as its allowance, by the same rule.
- **Not in this class: the side read at the closest crossing.** Its sign is the residual's slope sign, which the composite proves one-signed across the bracket.

**Why one class for every straddle.**
- A straddle has a margin, the hull of its two bounds. The kernel ranks a refusal by its margin where it has one.
- Its alternatives fit worse:
  - A limit ranks first, and ends on "there is no way through yet". That is false: a looser band turns a straddle into a graze, and moving the point avoids it.
  - The "a coarser band may settle it" class is for readings with no margin. It ranks last, and its ending is for sites with no geometry lever.
- **What you see if no path settles:** the solid door's in-band refusal with its margin, and "move the point clearly inside or outside the face". No tolerance is offered.
- The subdivision driver bisects on the straddle whichever class the walk files.

**What it makes true.**
- At `Interval`, a spline edge's crossing is read on a path again. This closes the P2 row for `meet`.
- On sound edges, steep `f64` answers are today's.
- A shallow crossing is decided wherever its enclosure clears the corner, the start and other crossings by more than the band. Otherwise the walk reads another path, often on the other family of legs, where the same crossing is steep.

**What it leaves possible.**
- A path can be set aside where the candidate alone was right: within a few escalations of the start, and on an edge coarser than the band.
- A model with such an edge refuses in band rather than naming the edge. In a driven model, the driver bisects until its budget runs out.

**Reversible:** yes. The change is local to `on_surface.rs`, `region.rs` and `ray_walk.rs`.

**Worked example.** A spline edge on a cylinder crosses a ruling's plane at a sine of 10⁻³, at `f64` (band 10⁻⁹ / 10⁻⁸). Its bracket is 2·10⁻⁵ m long, and the corner stands 5 µm past the candidate.
- **Candidate alone:** short by 5 µm, but the model's crossing may lie up to 15 µm past the corner.
- **With the reach:** the bounds are −15 µm and +25 µm, a straddle. The path is set aside in band, and the next path is read.
- **Corner 50 µm on:** the bounds are 30 µm and 70 µm, both short, so the crossing is decided.

**Rejected.**
- **Read each scalar of the `Place`.** It refuses every shallow and `Interval` crossing, and order would need readings nested over two brackets.
- **Pass a closure into `meet`, or place meetings on the leg inside `meet`.** Either splits one question across two crates and cannot order two crossings.
- **Ask the model which side of the corner the edge passes.** It decides under the same condition, at the cost of a second search.
- **Leave it as it is.** Soundness would then rest on an over-broad refusal that the P2 fix removes.
- **File a coarse edge's straddle as a limit.** It has a margin, a looser band moves it, and the limit's ending would be false.
- **Graze where one bound reads zero.** At an open end that drops a crossing the other bound can place on the leg.
- **Cap the reach at band ÷ sine (yours to rule; I lean no).**
  - It is sound only as `min(bracket, 2·zero ÷ sine)`, and only for a steep crossing whose candidate reads on the plane.
  - It would re-state the band ÷ sine term your PR 8145 retired, and it touches PR 9181's open question.
  - It changes nothing on an ordinary edge, and on a coarse edge it helps under 1% of crossings.

**Terms.**
- *Candidate:* the parameter a search proposes.
- *Bracket:* the stretch of the edge the search proved holds the model's root.
- *Reach:* an upper bound on the edge's length over the bracket.
- *Allowance:* a bound subtracted from and added to a margin, each result decided against the band.
- *Steep / shallow:* a bracket of two adjacent floats, or a band bracket about 2Kε ÷ sine long.
- *Graze / in band:* the path is set aside on a zero reading, or on an undecided one that is kept as evidence.

**Confidence.**
- The recommendation: likely.
- Premises 1 and 2: sure. Premises 3 and 4: likely.
- One class for every straddle, and zero only on both bounds: likely, read from the kernel's own ranking and endings.
- The cap's analysis: likely. The soundness argument is by reading; the frequency is by arithmetic.

## For the orchestrator

- **Needs Ev? No, unless the cap is pursued.** The allowance is DL5.2 as fixed by Ev's `[ev]` commit `3606d1cebb7` (PR 8145). The class applies `Refusal`'s 1(b) order, `Kept::of` and `Evidence` as written.
- **If the cap is pursued,** it is a DL5.2 change. It goes to Ev in an `[ev]` PR together with PR 9181/9001, worded as `min(bracket, 2·zero ÷ sine)` where posed and on. It would need:
  - the walk to state its sine bound to the door;
  - the region's path to run the on-check, which `meet` does not do today.
- **Agreement.** All three reports agree on:
  - the reach on `CoMeeting`;
  - the allowance at every place decision;
  - zero only on both bounds.

  On split 1, C and I file every straddle in band. A files the coarse-edge case `Blocked` as the nearest spelling of `Unsettled`. The ladder answers that on three counts (top of this reply): `Unsettled` has no margin, `Blocked` ranks at the opposite end, and neither ending fits. The flag on the reach stays withdrawn. C's point also stands: a kind derived from `Closing` would misfile a coarse edge at `Interval`.
- **Mechanics.**
  - **A signed door.** Add a signed sibling of `decide_reaching` in `geom_core::solved`:
    - decide `d − a` and `d + a` under the end's row;
    - agreeing signs are the answer;
    - otherwise call `k_stats::straddle`, whose lower-below-upper precondition holds because the allowance is monotone.
  - **PR 9176's reach windows** (`Unsettled::Reach` → `Blocked(CrossingUnread)`) move to in band. `CrossingUnread` and `SplineCrossingUnread` keep only the case where the walk bounds no reach, or go if no producer is left.
  - **`Along::metres` needs `Bounds`.** Watch the `no-extra-real-bounds` gate.
- **Still open, outside this design.**
  - `Escalated` names the face, not the edge.
  - Its one-line summary says "undecided at this ε".
  - A straddle's ending offers no tolerance even where a tighter one cures it (`Shows::Unresolved`). Worth a row beside `the-crossing-reach-left-second-homes`.
- **Brief error.** "Two scalars the door could equally have stored" is false on `far_spline`: `decide_admit` refuses the upper one. A's premise "the walk requires the middle to read on" is the storing door's check; a region path never runs it.
- **The same class elsewhere.**
  - `landings`' escalated-window arm.
  - `carrier_distance::departure` (P2).
  - `Place::value` and `Place::point`.
  - The leg end read twice, in `meet` and in `offer`.
  - `Along::decide_every`'s `Neither` → blocked, a separate unit on `cross.rs`.
- **Sequencing.** The section side and the leg land together. PR 9181's Q3 is independent: a "yes" only shortens the shallow reach.
- **Not run.** Everything above is from reading and arithmetic at `7a3fd5cdae8`, plus `git log` and the PR 8145/9181 bodies.
