Item 4: the five tolerances (1e9, 1, 0.3, 0.2, 0.1), removal off. Probe e6d48d4d41, with SPINDLE and FLOORRUN on (neither touches the torus cells).

Three arms:
- run = DIV2 run-wide;
- noends = DIV2 with no end lines;
- main = today's main.

The cells:
- one-rim: the 10 cells, LANE_YLO −2 (50 runs);
- two-rim: the 4 cells r 0.1 c 0.8 and 0.85, r 0.05 c 0.8 and 0.85, LANE_YLO 0 (20 runs);
- cell A: the quarter-arc, y > 0.3r; r 0.05 and 0.02 × c 0.9238, 0.8798, 0.9062 (30 runs).

Outcomes (runs that mesh with check_mesh ok):
| arm | one-rim | two-rim | cell A |
|---|---|---|---|
| run | 50/50 | 20/20 | 30/30 |
| noends | 50/50 | 12/20 | 3/30 |
| main | 17/50 | 8/20 | 3/30 |

Rounds under run:
- no fold or correction round on any one-rim or two-rim face;
- cell A: 6 runs take exactly 1 fold round on 1v11 and then mesh. These are r 0.05 c 0.8798 at all five δ (at δ 0.1 face 2v5 also takes one round), and r 0.02 c 0.8798 at δ 0.1. That is the item-2 pair: two lattice nodes and a B-rep vertex whose column is there but whose node the clearance dropped.

Two-rim cells that fold without end lines: 2 of the 4 cells, 8 runs.
- r 0.05 c 0.8 and r 0.05 c 0.85 refuse FoldedTriangle at δ 1e9, 1, 0.3 and 0.2, on face 1v7, after 21 and 20 fold rounds;
- both mesh at δ 0.1;
- r 0.1 c 0.8 and c 0.85 mesh at all five δ with no round.
- Cell A without end lines: 27 of 30 refuse on 2v5 (18–19 rounds). Only r 0.05 at δ 0.1 meshes.

Triangles where main meshes, run against main:
- one-rim: +12 to +44 per body. For example r 0.1 c 0.56, δ 0.2: 136 against 108; δ 0.1: 184 against 156. r 0.1 c 0.8, δ 0.1: 188 against 178.
- two-rim: r 0.1 c 0.8 is 210/210/210/222/262 against main's 134/134/134/150/194, which is +57% at δ ≥ 0.3. The +12 per rim set that end lines add on one-rim bodies is about +70 here, because each face takes the other rim's ends and the section ends too.
- cell A, δ 0.1: 286 against 198, 290 against 188, 286 against 204.
- noends sits a constant 12 below run on every one-rim body; that is the end lines' cost there.
- No body doubles. The largest ratio is cell A r 0.05 c 0.8798 at δ 0.1: 290 against 188, ×1.54.

Logs: /tmp/claude-0/s/898065150899/scratchpad/t5-{run,noends,main}-{one,two,ca}.{txt,log}.

Next, unless you redirect: the code-only count of u-holding edges along v on the ci set (straight against curved, and whether the curved ones' rows are counted against their chords), then the near-threshold slivers.
