## Designer A, round 1: what an end in the band's gap is owed

### Recommendation (likely)
I hold S1 and add one part I had deferred. The final state has three pieces:
- **(i)** Delete the gap-end arm of `carrier_distance::run_within_reading`. The run then reads `Uncertified(Some(diag))`, and `place_by_runs` refuses wherever the place turns on it.
- **(ii)** Make every remaining two-valued run read three ways: the `three_ways` gate in `cross`, `place_past`'s located `read` closure, and `face_reading`'s apex.
- **(iii)** Add an end-first pass in `cross`, with **curve_pair's semantics, not B's**. An end read in the gap is satisfied only by a meeting that holds it (`End` or `Joined`) or one within the escalation width of it (curve_pair's `ringed`); otherwise it escalates on the end's own reading.

An inside crossing whose run to a gap end is nowhere decided off is owed a **refusal**, not `Inside`. The question goes to Ev as one question, with this as the recommended answer.

### 1. What moves me, and what does not
**Moves me: the end-first pass belongs in the final state.**
- In round 0 I held S3 back "until a door is shown where S1 misses", and marked "S1 suffices" as unsure.
- B points to the clause I had under-weighed: a stretch "holding no meeting … escalates" (README C5, commit `57d65871ec`, "Ev's definitions as given … (Ev on 5214)"). Under that clause, an end in the gap is owed a refusal whether or not some root's run happens to reach it.
- C5 also says "Each span's ends are read against the other span before anything else", and "A span meets a face along stretches as it meets a curve".
- curve_pair implements exactly this. `pose.rs` says "a span end within the band of the other span is a meeting, and one in the band's gap escalates". `Found::finish` refuses on a fault held at an end that no meeting rings.
- The guarantee should rest on that ratified order, not on my argument that the pose's graze windows always reach the end. That argument stays unsure: on the conic doors it probably does reach, but I have not shown that the windows always cover the end.
- So S3 moves from "later, if shown needed" to part of the final state. S1 is still the first step, since it is one arm, measured, and a subset.

**Also accepted from B:** `topo::boolean::face_reading`'s apex passes the boolean `run_on` (same defect class, I had missed it). The refusal's recourse should name the end's lever (move the vertex onto the face or clear of it), not only the tolerance.

**Does not move me: B's "report `Inside`" for an inside root.** My round-0 argument is unanswered: the answer flips inside the band. Start s 3ε off, a shallow crossing r 50ε inside, run nowhere decided off: at ε′ = 4ε the end is within the zero, the run certifies on, and the root is `Joined{Start}`; at ε′ = ε/4 the end is decided off, and the root is `Inside`. Reporting `Inside` decides inside the band, which `[verdicts]` forbids.

### 2. The three disputed points
**(a) Inside root with a gap end: refusal.**
- Stretch and meeting definitions (Ev's own words): "A stretch holding exactly one meeting is reported as that meeting, which takes the whole stretch." The stretch here runs from s past r, so the meeting it reports reaches the end. `RootPlace::Inside` is documented as "Inside the span, clear of both its ends", which is exactly what the stretch clause does not give. `Joined` asserts a run "everywhere decided on", which the end in the gap also does not give. Neither of `cross`'s report forms says what the stretch rule says.
- End rule (`aece98e459`, PR 7887): read literally, it places r `Inside` (the run is not everywhere decided on; the chord is past the gap). That is real text. But its code home says the end rule "owes an end a meeting or a refusal", and `place_by_runs` already refuses `Inside`-vs-`Joined` for a run with a middle in the gap.
- Sibling evidence: curve_pair refuses this exact case today (`end_rule_rows::a_root_near_an_end_no_run_joins_it_to_refuses`; the 50ε case follows from the same `ringed` path by code read; likely, not run).
- Verdict: the ratified text does not decide (a) by its letter. `[verdicts]` and the curve-pair precedent decide it for refusal (likely). A later refinement, an inside meeting carrying its stretch to this end, is compatible; not now.

**(b) End-first pass in `cross`: yes, in the final state**, after (i) and (ii). End decided off: nothing owed; end decided on: a meeting must hold it, else refuse; end in the gap: a meeting holds it or rings it, else escalate. With it, a quiet "none" at an end requires that end decided off, on every door (likely). The 140 arcs of `end_gap_edge_rows` keep their meeting (likely).

**(c) A question for Ev: yes, one.** Two readers of Ev's own stretch sentence reached opposite answers; both final states add a sentence to ratified C5; both create a newly refusing class (about 5.6k on R2's near-surface battery, each with an end 1–10ε off). The question: "Where a span's end reads in the band's gap and the one crossing in its stretch lies inside the span, farther from the end than the band's escalation width, is the answer a refusal (as `curve_pair::meet` gives today) or the inside crossing with the end left off the face?" Recommend: a refusal.

### 3. Final state and ratified text
- Code: (i) + (ii) + (iii). Update the oracle (`conic_oracle::settled_meetings`) and pin `slack_end_rows::an_arc_ending_in_the_bands_gap_reads_its_run_as_not_joined` to the new reading.
- C5 sentence, after the end rule's "…in the band's gap, escalates.": "An end the band reads in its gap owns no meeting and is owed one that holds it or lies within the band's escalation width of it; otherwise it escalates on its own reading, and a root whose place turns on a run the band reads neither on nor off escalates over that run."
- Separately: fix the stale "Implemented:" text citing two-valued `run_on` (doc fix, no Ev).

### Confidence
The fold is the only place a gap point of a run reads `Off`: sure. `Inside` for a gap-end inside root flips with ε′ inside the band: sure. curve_pair refuses that case: likely. Refusal is what ratified principle gives, and the letter alone does not decide it: likely. The end pass is needed beyond (i)+(ii) on the conic doors: unsure; it is right as the structural home either way: likely.
