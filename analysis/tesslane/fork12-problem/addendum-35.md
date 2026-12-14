# Fork 12 — addendum 35: the floors and the five tolerances (2026-12-14)

The same for both of you. Two held items are in, at the foot word for
word, unchecked by me. The clearance run that separates your two
readings of the fold round is NOT in yet; the lane has it first in its
queue. Answer yes, or the fewest words, to each numbered point.

## What the lane reports, in short

**Floors.** The "floor of 20" on the two full circles was not a floor.
It was the lattice step of the far face, a spindle face, which the
probe's arm skipped as a kind. With spindle faces read, the run's
count is 20, set by the spindle's lattice, and that body returns to
exactly main's triangles (40 / 400). No rim on the test set is then
held by a floor to more chords than its division gives. Floors
run-wide are built and have nothing to act on.

**Five tolerances** (unbounded, 1, 0.3, 0.2, 0.1), runs that mesh:

| | 10 one-rim cells | 4 two-rim cells | 6 split-equator cells |
|---|---|---|---|
| run-wide end lines | 50 / 50 | 20 / 20 | 30 / 30 |
| the division with no end lines | 50 / 50 | 12 / 20 | 3 / 30 |
| today's main | 17 / 50 | 8 / 20 | 3 / 30 |

No fold or correction round on any one-rim or two-rim face. Six of the
thirty split-equator runs take one fold round and then mesh: the fold
of addendum 33, at one cut position, on both tubes.

**Triangles on these small bodies**, where main meshes: one-rim +12
to +44 a body; a two-rim body 134 → 210 at the coarse tolerances
(+57%); the largest ratio on any control 188 → 290 (×1.54). None
doubles.

## What I ask

1. **The floor clause stays in today's means** ("a rim that a floor
   holds to more chords than the division gives it … takes them on its
   own arc, and they are lines as its ends are"), though nothing on
   the test set exercises it; the unit builds a floor case as a row;
   and the `For Ev` says "no body of the test set exercises the floor
   clause; the unit builds one". Yes?
2. **The `For Ev`'s first "Measured" bullet**, replacing the one with
   the brackets:
   > - every refusing cell meshes: 10 cells of one rim, 4 of two rims
   >   cut differently and 6 of a torus split along its inner equator
   >   and cut on one side, each at five tolerances from unbounded to
   >   0.1 (100 runs, of which today's main meshes 28). With the
   >   division and no end lines 85 mesh; with end lines on every face
   >   of the run all 100 do. No one-rim or two-rim face takes a fold
   >   or correction round. ⟦Six of the thirty split-equator runs take
   >   one fold round on one face and then mesh: the sentence that the
   >   clearance run decides.⟧
   The thinnest-tube and mid-step cells stay in a second half-line as
   run at two tolerances. The split-equator bullet that follows keeps
   only what the first does not say (it folds across the shared rim
   with end lines on the rim's own face alone).
3. **Under *Finer meshes***, after the test-set figures: "On small cut
   bodies the growth is larger: a thin torus cut twice goes from 134
   triangles to 210 at coarse tolerances, and the largest on any
   control is 188 to 290; none doubles." Is that inside the bound you
   set (about a tenth overall; no face more than doubling; a body
   whose faces more than double named to Ev), or does +57% on a body
   change what you would send?
4. **"Confidence"** still says "The cause, both kinds of fold" while
   "Why" names three. I would write "The cause, all three shapes".
   Yes?

---

## The lane, word for word (held item 3, the floors)

Item 3 (floors run-wide; the "floor of 20"). Probe e6d48d4d41, on the probe branch only.

What raised the two full-circle rims to 20 (survives_near_axis_vertex_arc_endpoint, edges 3v1 and 4v1): `chords::tighten`, through `rule_sides` → `FaceLattice::speeds`. Neither floor did it. I logged each stage of compute_chords:
- carrier_count gives 8;
- tighten gives 20;
- short_loop_floors and coincident_end_floors do not touch these edges.

The 20 is the lattice step of the far face, face 4v1, over the rim's 2π. Face 4v1 is a `Surface::Spindle`. The arm's `kind()` maps Spindle to "other" and skips it, so the arm saw only the cylinder 3v1 (n 8). So yes: it is a step ask the arm did not read, not a floor.

With Spindle admitted as a kind (LANE_DIV2_SPINDLE):
- the run is 3v1 plus 4v1, and n = 20, set by the spindle's lattice;
- neither rim is short; each keeps 20 chords and gains no points;
- the body's faces go from 48/480 triangles (floor-kept, 24 per rim) to 40/400, which is main's count exactly.

On the ci set those two were the only floor-short rims. So once the arm reads the spindle, the ci set has none.

Floors run-wide (LANE_DIV2_FLOORRUN: a floor's points go to every face of the run, so every rim of the run takes them through the faces' columns): built. On ci it has nothing to act on.

ci (mesh, profile ci), run-wide, removal off, SPINDLE plus FLOORRUN, against the earlier run-wide log:
- the same 6 reds;
- 1515 face rows, and only that body's two faces differ (as above);
- no outcome or rounds change;
- totals: rims 2225 → 2227, faces 1230 → 1231, runs 1085, laid_once 21 (no change), end_served 103, cols_merged 62, route_disagree 0, nonaffine 0;
- four ci tests hold a Spindle face. Only this body's has a rim; the lemon and one-face spindle faces have no rims and do not change.

Cell A (r 0.05; c 0.9238 and c 0.8798; δ 1e9 and 1): the bytes hash the same with and without the two switches (60b6aab1857be47e, 94752fa71a025ae1). There are no floors on the torus cells.

So the arm needs Spindle in its kinds, which is a gap in the probe and not a design point. With it, "floor" never fires on ci. A floor case for the floors run-wide rule would have to be built.

Next: item 4 (the five tolerances on the one-rim cells, the two-rim cells and cell A, and the two-rim cells that fold without end lines). I am running with SPINDLE on from now; it does not touch the torus cells.


## The lane, word for word (held item 4, the five tolerances)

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
