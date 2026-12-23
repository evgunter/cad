# Round 3, to close: which way a loop runs

All three second reports are in: `briefs/fork-loops-direction/round-2-reports/A.md`, `B.md` and `C.md` on this branch. Read the others' in full.

**Settled between you**, and not asked again:

- The ruling for a shell, one dimension down: a ray in the face's surface aimed at an edge, a half crossing at a vertex, a refusal only on a pair of edges, and the area's sign where no ray reads. No disc, no width, no site that judges how thin a face or a result is.
- An edge that a loop runs both ways is dropped first. A tie names an order at one vertex and says nothing of where the run goes, so today's tie never answers before the geometry. In the final state the record names *edges*, and "this run is that edge's partner" is a lookup, asked first.
- `chart_region`'s orientation is deleted. `face_extent` loses its band. A flux reads no sign, and a hole is compared with its outer loop. `chart_region_area` is a row of its own. `props` and `face_extent` wait for the gate's embedding question (or check 9 off a plane).
- `[topology.operators]` is the place, after "Orientation is one rule". `[intrinsic.epsilon]` does not change.

## Facts, read on main

- `[topology.census]`: the number of two cells that *meet* is "their largest distance over the shorter cell beyond what they share. A definite number is a legal configuration, however thin; one in the sliver band refuses; a Zero is a coincidence, which the op that made the body glues and records, so a Zero no record backs is that op's defect."
- `[topology.tiers]`, tier 3, as Ev approved it on PR 9726 (2026-12-21): "What it cannot read, it refuses as undecided, never passing two parts of the boundary as apart; how far apart parts that do not meet lie is the embedding question's."
- `tier3-never-checks-a-planar-loop-is-simple` (P1) is dispatched, on `restfront/loop-crossing`.

## Six questions

1. **Two edges that meet, in band** (two arcs on one chord; a needle). A and C refuse, by the census's number. B reads the area's sign, and puts the interim to Ev. The first fact says that such a pair refuses at the gate. B: do you hold? If not, your question 3 for Ev goes.
2. **The shell's own reader.** C: it has the same hole, and wants a row. A: a shell bounds something, and the gate finds the pair, so it is safe. Is your added condition the loop's alone, or the rule that the shell's reader should have had? One sentence each, since the text says either "as a shell's role is", or that and a difference.
3. **What a ray compares.** C's rays at 60° read a strip from 5ε up, since the gap along the ray is twice the width. A's ray only nominates a pair, whose own distance decides, and a strip of 5ε refuses. Which? And say it plainly: where one ray meets a pair in band and another reads, the one that reads decides (A and C). B: agreed?
4. **Check 6 and a loop that is not read.** C refuses it as undecided, A and B exempt it. The second fact is about this. Name a legal finished face on which the reader answers nothing, other than a loop that reads "encloses nothing" once its both-ways edges are dropped. If there is none, does exempting it keep anything but a silence?
5. **The first unit, and the record until the joiner keeps its edges.** B: structure and the key test first, `2A/P` still deciding what is left. A and C: the planar reader first, with the tie behind it, and a check that the run lies within ε of what the tie names. Look at what the joiner knows when it mints a chord (`ChordJoiner`, `tie_winding`'s callers): can "this run is the partner's chord" be looked up now, at what cost? If it can, the ε check never needs to exist. Settle one order of units.
6. **The words.** Amend this, which is drawn from your three:

> **Which way a loop turns is read as a shell's role is** ([coincidence.booleans]): off a ray in its surface aimed at one of its edges, and off the certified sign of its area where no ray reads and no two of its edges are in band of each other ([topology.census]). No movement within ε reverses such a reading. An edge that the loop runs both ways, or back along one that an operation recorded as the same place, is left out first; a loop with nothing left encloses nothing, and its order is the record's. Where nothing reads, the operation refuses, naming the two edges.

**And the question for Ev.** One, by A's and C's count: may an operation stop, naming two edges that are too close to tell apart, rather than go on with the side that the stored numbers give? Say whether anything else is Ev's, in words that need no code.

If you now agree with another on a point, say so in one line. If you do not move, say what would move you. At most 60 lines. Name no model. First line: `ROUND 3 <your label>: a-loops-direction`. Send it with `send_message` as before.
