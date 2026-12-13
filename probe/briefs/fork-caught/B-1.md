## For Ev

**Recommendation (likely).** Keep E6's sentence as written: an attempt that answers leaves no escalation. What is wrong is the walks, not the rule. Each place where a walk "answers past an undecided reading" is one of three different things, and none of them is a question the answer depends on. Fix each at its site so that the attempt's record holds only readings its answer rests on. Once they are fixed, make the reader door fail loudly (a kernel defect, like `Parted`) when an attempt answers over an escalation in its record. Until then, the PR head's behaviour, which keeps those escalations and so bisects the leaf, is the safe interim and should stay, under an open P1 row.

Terms. *Band*: margins within ε classify Zero; margins between ε and Kε classify as *in band* (the classifier's "sliver", undecided); margins beyond Kε classify definite. *Escalation*: an undecided reading entered on the node's log. E6 reads an escalation as "a question ended unanswered, so bisect". *Attempt*: one reading tried by a reader that tries several in turn, such as one ray aim of the side reader. *Frame*: what an attempt recorded while it ran. *Box*: the parameter box a leaf covers. A *member* is one parameter value in it.

### The premise, corrected
1. **This is not one phenomenon (likely).** The listed sites fall into three classes:
   - **(A) An instrument whose in-band outcome is its answer.** [verdicts] poses the ray so that no choice arises: within the band of an edge, the ray meets the edge, half a crossing for each face. That makes "the ray is within Kε of the edge" a reading of its own, the ray's *reach*. Reach is definite wherever the gap's enclosure lies below Kε at every member. The kernel has no door for that question, so it reads reach out of the sign classifier, which treats (ε, Kε) as undecided. The classifier mints an escalation, and `edge_gap::Reach` then reads that same escalation as "meets". The same pattern appears in the ray's ordering of crossings (crossings in band of each other are summed, never ordered), in `edge_gap::shown`, and in `line_patch::within`. Counts on the row: `side_at_infinity_edge` (10) and `spline_face_past_the_band` (1).
   - **(B) A sufficient reading superseded inside the same attempt.** A coarse bound comes out undecided and a finer reading then decides the question. Examples: `curved_edges::passes`'s `curve_carrier_clear` (4), the piece clearance in `on_carrier::walk_kept` before it halves, the Krawczyk boxes in `spline_face::isolate`, and `edge_meets`' span bracket, where the upper bound decided Negative settles what the lower bound left undecided. This is E6's own reader-in-turn shape, nested inside an attempt without going through the door. The kernel already has the idiom for it: `k_stats::splice_superseded`.
   - **(C) A reading the answer never reached.** `edge_meets`' `vertex` reads every vertex eagerly and leaves a set-aside mark. The mark matters only if the running count reaches it (`first_count_as`), and it often does not, because the answer was settled by an earlier cluster that lies definitely before it.
   - The other two counts, `curve_foot_polish` and `period_near_mark`, are choices that have already been taken off the door (F31/F32).
2. **The half crossing is a fact about the ray, not a decision the walk made (likely).** Worked example: a ray passes an edge between faces A and B at gap g, with |g| < Kε at every member. The walk counts ½ for A and ½ for B. Consider a member where the ray really pierces A. If the surface runs straight through the edge, the true count is A = 1 and B = 0; ½ + ½ is the same 1. If the ray grazes a ridge, the true count is 0, and ½ − ½ is 0. The walk's answer also does not depend on how crossings are grouped. The running count after any crossing is w(p) − w(x) ∈ {w, w−1}, where w(p) ∈ {0, 1} is the start point's winding number and w(x) the winding number at the ray's current point. So every nonzero running count has the sign of the answer, and summing a cluster cannot flip it. The answer therefore holds at every member. That is E6's first condition: "an answer proves itself at every member". The escalation on the log is a misrecord.
3. **The row's sentence ("in band of an edge wholly over the box is a definite meets") is right about the semantics and slightly off about the code (likely).** Today an enclosure that straddles ε but lies wholly below Kε, for example [0.5ε, 3ε], is sorted *unplaced* and the ray is set aside. That is conservative, not unsound. Only an enclosure that straddles Kε is genuinely undecided.
4. **The three f64 failures of the withdrawn rule all say the same thing (likely).** That rule read "the frame holds an escalation" as "the attempt did not answer". The cavity gate, the revolve kink and the 21ε needles each read rays that are in band of an edge. Those rays carry class (A) answers, and the f64 results depend on them. The withdrawn rule was wrong because it treated a reading as a failure. The PR head is wrong in the mirror direction: it treats the same reading as an unanswered question.

**What the issue is evidence of (likely).** The escalation channel has two meanings that disagree. The classifier writes "this margin came out in band". E6 reads "this node's question ended unanswered". These match where a build propagates the undecided reading with `?`. They come apart at every site that answers the question by other means. The funnel minting loudly by default is right, because it means no site can silently swallow an undecided reading. So the fix is not to mint less. It is for each site to *state* why an undecided reading does not stand: (A) by a door that asks the reach question directly, (B) by supersession, (C) by not reading the mark until the count reaches it.

### The answers, as final states
**1. E6 as written; walks fixed; door loud (recommended, likely).**
- (A) A reach door in `k_stats` that records a *verdict* rather than an escalation. It returns Within where the enclosure lies below Kε at every member (Zero, wholly in the sliver, or straddling ε), Past where it lies above Kε, and escalates only on a straddle of Kε. `edge_gap::Reach`, `shown`, `line_patch::within` and the cluster order read through it. At f64, a point in the sliver reads Within, which is a verdict, so all three f64 behaviours stay as on main.
- (B) Nested sufficient readings either go through `read_in_turn` or splice their superseded rung with `splice_superseded`.
- (C) The walk reads a vertex mark only when the count reaches it. Alternatively it holds the mark's reading detached and splices it only once the mark is reached.
- Then `read_in_turn` treats an answering attempt whose frame holds an escalation as a kernel defect. This is your 7700 ruling on `Parted` ("sure, as long as there are open rows at P1 to retire the typed refusal"). The state "answered over a caught reading" then fails loudly instead of being kept.
- Consequences:
  - The tilted cut certifies in 2 and 4 leaves.
  - The record is a function of the answer, not of the route.
  - The census's `nested` lines go to zero.
  - It is reversible: the loud check can be relaxed back to the head's behaviour.
- What it leaves possible: a site that catches a reading which really is undecided and guesses. The loud door is exactly what catches that.

**2. Keep the head; re-word E6 to "an answering attempt's undecided readings stand on the node".**
- Pros: no site work.
- Cons:
  - It makes E6 describe a misrecord. Class (A) readings are not questions.
  - It costs certifications, and worse than the counts show. A kept in-band escalation that is wholly in the sliver is flagged *terminal*, so the driver refuses such a leaf as `SliverTerminal` rather than bisecting it (likely). A body that every ray must pass in band (the needles) would never certify.
  - It keeps two meanings in one channel.
- I would not pick it except as the interim.

**3. The withdrawn rule (an attempt with a caught reading has not answered).** Refuted by the three f64 results above (sure).

**Ratified text.** E6's sentence is agent-written text that you approved conditionally on PR 7700: "i don't yet see why this is sound, but if it is then go ahead". It is sound on its two conditions, and they are the right two (likely). I would add one sentence stating what makes the first condition checkable: *"An attempt's frame holds only readings its answer rests on, so an answer over an escalation in it is a kernel defect."* I would also add one clause to [verdicts]: being within the band of an edge is a reading of the ray's reach, decided where the gap lies within the band at every member.

**One site I could not clear (unsure).** `curved_edges::fold` reads two passages of one edge whose spread is undecided as a single meeting. Where the spread straddles Kε, members on the far side would set the ray aside, while the leaf answers. Whether that answer holds at those members is the one possible unsound catch on the list. It should be measured before the door is made loud (below).

## For the orchestrator
- **Measurements that would decide this (for a probe lane):**
  1. On the tilted cut at ±0.025 and ±0.05, with the M20 drop prototype, list every dropped escalation by catch site and class:
     - (A) in band and wholly below Kε;
     - (B) superseded by a definite reading in the same attempt;
     - (C) a mark the count never reached;
     - straddling and caught: a genuine catch.
     Then run 50 f64 members per certified leaf and check that the side and the record match the leaf's. All A, B or C with members agreeing supports the recommendation. Any straddling catch is an unsound site to repair before the door goes loud.
  2. A box where `fold`'s passage spread straddles Kε, for example a curved rim of the cylinder rows: compare the leaf's answer with each member's.
  3. Re-run the three withdrawn-rule tests under a reach-door prototype (they should pass), and check that a kept terminal in-band escalation does refuse as `SliverTerminal` on the head.
- **Not checked:** `line_patch::row_parity`'s winding (`spline_face_line_winding` 5), which goes through a closure; I did not classify it. PR 9088 was not read.
- **Provenance:** this clone is shallow, so `git log -S` was not run. Provenance comes from the PR 7700 thread: Ev's own comments there are the 11-25 question, the 11-29 "should it be a panic?", and the 12-05 conditional approval. Every other `evgunter` comment on that thread is the orchestrator's.
- **Off-question defect:** `edge_gap::Reach::escalated` sorts an enclosure straddling ε (wholly below Kε) as unplaced, and so sets aside rays that could answer. It belongs with the reach-door unit.
- **Assumed:** the head's `read_in_turn` re-records the kept escalation with its `terminal_sliver` flag intact, and the driver refuses a terminal first escalation (read from the code, not run). I built nothing and pushed nothing. A scratch worktree of the branch exists at `/tmp/claude-0/s/352368693862/scratchpad/rd`.
