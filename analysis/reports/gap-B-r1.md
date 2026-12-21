# Designer B, round 1: what an end is owed when the band reads it in its gap

## Where I land

I change position on two of the three points and now recommend A's final state, completed on every door. An end read in the gap is owed a refusal wherever the answer turns on it, including when the root lies inside the span. The end-first pass in `cross` should not be built now. I hold that the result needs one short question to Ev, because the ratified stretch sentence and the code read differently on the inside-root case. Nothing was built or run this round.

## 1. What moved me, and what did not

**Moved: the inside-root case (I change to refusal).**
- Curve pairs already refuse this case. `curve_pair::closed` reads each end first (`pose::end_candidates`, then `Found::read`). An end in the gap is held as a refusal, and `Found::finish` drops a held refusal only where a found meeting lies within the escalation width of it (`ringed`). A root 50ε inside from a gap end does not ring it, so the pair refuses. The `pose.rs` module doc: "a span end within the band of the other span is a meeting, and one in the band's gap escalates."
- The ring composite refuses it on faces too (README C5: "an end it reads in the band's gap, over the stretch on which its meeting may lie").
- Independent argument: the sentence says the one meeting "takes the whole stretch". `OnSpan::Inside` carries no extent, so a bare `Inside` reports the meeting without the stretch that reaches the end, which reads downstream as "the end vertex is not on the face", which the band did not decide. A's point that `Inside` and `Joined{Start}` differ topologically is right.

**Moved: the end-first pass (I withdraw it for now).** My only case that the run change misses was "root before the start, run decided off in between, start still in the gap". A's continuity argument answers it: from a gap end, following the carrier toward the surface, the distance either reaches a root without leaving the band (that root's run to the end is uncertified, so `place_by_runs` refuses) or turns at an in-band minimum (a graze the pose already windows). I cannot name a door where the completed run change leaves a quiet "none" at a gap end, and `docs/prompts/designer.md` asks what breaks without a thing before building it.

**Held:**
- The run change must cover every reader, not only the fold: the `three_ways` gate in `cross` (`Uncertified → Off` on every door but ConicTorus and ConicQuadric) and `place_past`'s located roots read two-valued. The continuity argument only works if every root is placed three ways.
- "A run nowhere decided off joins" stays rejected. The 17 rows refuse.

## 2. The three differences

**Inside root, run to a gap end nowhere decided off: refusal.** The ratified texts do not all point one way: the stretch sentence, by its letter, reports; "each span's ends are read against the other span before anything else" gives the end a reading of its own but the README does not say what a gap reading there yields (only the `pose.rs` doc and the composite's clause do, both escalate); the end rule covers a chord in the gap and is silent on a chord past the band with a run neither on nor off. No ratified sentence decides this case alone. What decides it is `[verdicts]` applied to the end's own reading, as curve pairs already apply it.

**End-first pass in `cross`: no, only the run reading change, on every door.** It is the general form and matches curve pairs' order, but nothing is shown to need it. The cheap way to find out is the oracle: change `conic_oracle::settled_meetings` so that "no meeting" at a gap end scores wrong and a refusal scores right, then run the batteries. Any quiet "none" that survives at a gap end is the door that needs the pass. File that as the trigger, not build ahead of it.

**A question for Ev: yes, one, with the code change not waiting on it.** "An end the band reads in its gap, whose stretch holds exactly one meeting inside the span: does the end escalate (as curve pairs and the ring composite do today), or is that meeting reported as taking the stretch up to the end?" Recommended: escalate. If Ev prefers reporting, meetings would have to carry their stretch, and curve pairs and the composite would change too. Disclose, not ask: the newly refusing class (5,745 on R2's end battery by the lane's count, not re-run).

## 3. Recommendation as a final state

1. `run_within_reading` loses the `an_end_in_the_gap` fold. A run's point in the gap, end or middle, reads `Uncertified(Some(that point's diagnosis))`. `RunReading::Off` means one thing.
2. Every root on every door is placed by `place_by_runs`: the `three_ways` gate goes, and `place_past`'s located roots read their runs three ways.
3. `face_reading`'s apex placement takes the reading, not a bool; best by having `Span::place_root`'s `joined` return the three-valued reading, so the both-ways rule has one home (could be a follow-up row).
4. One sentence added to C5's curve × face clause: "An end the band reads neither on nor off the surface is owed a refusal wherever a root's place turns on its run to that end; a run with a point in the band's gap, an end included, or one whose certificate did not finish, joins neither way." The stale "Implemented:" line naming `run_on` is fixed with it.
5. The oracle and the pinned row flip, and the oracle becomes the detector for whether an end-first pass is ever needed.

## Confidence
Curve pairs refuse an unringed gap end regardless of an inside meeting: likely. The stretch sentence's letter reports the inside case, and no ratified README sentence says a gap end escalates: likely. Refusal is the right final state for the inside case: likely. The completed run change reaches every gap end on doors with a distance: likely for the conic doors, unsure elsewhere (rests on in-band graze windows being complete, not checked per door). The end-first pass is not needed now: likely.
