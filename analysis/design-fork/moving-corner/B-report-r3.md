# Moving corner, round 3: designer B

**1. The candidate means: I agree**, with one sentence tightened in (ii). It reads: "read from check 5's pass where the corner is presented from the separator's own carrier on a plane". I would add: "**and the bound includes the plane frame's departure from orthonormal.**"
- Why: |P(L_e) − L_e| = dist(L_e, plane) holds only for an exactly orthonormal chart frame.
- A stored frame is orthonormal only to rounding. The gap is ~1e-16·|L_e − O|, negligible against the band, but fail-loud means the bound carries it and does not assume it.

Everything else stands as stated:
- (i) is keyed by constructor, never by `on.holds`, and excludes `Banded`;
- (ii) reads by value wherever check 5 does not reach;
- no sum is ever conceded.

**2. Text.** Yes, it must change, and with the code.
- It is the **means side** of Ev's PR 9181 ruling. The principle ("the proof reads it as on a separator through it where its offset is decided within ε") is untouched, and the offset is still decided.
- The "Today's means" sentence describes how, and it becomes false the day the code lands. By CLAUDE.md's merge rule, a clause re-worded because an approved code change moved what it describes "lands with the change that caused it".

The sentence, in one:
> "Today's means: the separator's implicit at the presented corner, over its gradient's length, is read as two parts: its part along the carrier the separator is built through, zero by that construction, and the corner's offset off that carrier, decided zero at the band, read from tier 3's containment of that carrier where the corner is presented from it on a plane, and as the value's enclosure elsewhere."

**Nothing in this fork needs Ev's decision.** It can go to Ev as a report: why families at a moving corner now certify, and that it is an instance of PR 8421's lane at the pair.

**One thing for Ev, separately:** the principle says "decided within ε", while its means and check 5 decide at the band (K·ε). That mismatch predates this fork. File it as its own row, or ask it in its own `[ev]` PR; it is not this unit's.

**3. If ask 11's corner is presented from 13v1** (the other edge) against the plane through 14v1:
- The offset gains a cross-carrier term, n·(L₁₃(t_v) − L₁₄(t_v)): two carriers' ends at one vertex. That is a sum of two endpoint residuals, which "not summed" forbids conceding.
- **First choice, at `Interval`:** a small presentation unit. Where the corner has a leg on an edge the separator lists, `two_edges` takes the frame's origin from that leg's carrier end. The corner is then presented from the separator's own carrier, and (i)+(ii) apply.
  - Today `o` is simply e1's end (:8133–8138). Its validity as the origin of the face's sector already rests on each leg lying along its edge within the edge's residual.
  - The unit must show the quadrant still holds the face's part of the cell when `o` comes from the other leg's end. It has to be checked, not assumed.
- **If that cannot be shown:** the cross term reads by value, which means E12's door with T values of both carriers carried into the walk. It cancels by normal form only where both lines are spelled from one profile vertex. The unit then becomes PR 9639's `pair_vertices` shape, the larger one.

**4. Confidence:**
- the decomposition, and term 2 exact by construction: **sure**;
- the candidate means as the right final-state means: **likely**;
- check 5 bounding term 1 for the `chart_line` / two-edges spelling on a plane: **likely**;
- that ask 11 takes the listed edge's route: **unsure**, until the measurement;
- that nothing needs Ev's decision: **likely**.

— designer B
