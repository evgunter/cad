# Designer report: a torus face's reflex corner

## Recommendation
**Read the corner as the plane's two-line corner is already read: the face's sector at the vertex, in pieces, each under a straight angle, cut by rays the proof draws from the vertex into the face, each piece with a zero of its own that lies on what the pair shares. Never read the section curve past its end.** (`likely`; the soundness argument `sure`.)

Terms: a *row* is an edge's curve in a face's chart; the section spline's row is a projected spline with no formula past its end. A *piece* is a region holding part of the face's share of a cell. A piece's *zero* is where its separator vanishes on it.

At the statement's corner, with the row a graph over `u`, today's means would be three pieces:
- **the strip**: the face's side of the row, over the columns up to the vertex's column and no further. Zero: the row itself. This is the existing fold-back's region (`graph_read`, "a curve with no form past the vertex"), minus its premise that the other edge folds back.
- **a coordinate quadrant** at `V`: past the vertex's column, on the row's face side of the parallel through `V`. Zero: `V`.
- **a leaned quadrant** at `V` between that parallel and the spiric, holding the spiric strictly (`present_quadrant`, as `notch_wedge` calls it). Zero: `V`.

The strip is parted from the partner by the shared edge's graph, built over the row's own span; each quadrant by a plane through `V` (`parted_at_its_vertex`, as the notch's second piece is today).

**Where it lives:** in `present_corner`, as the reading of any corner decided reflex whose shared curve is a graph over a chart axis, keyed by no pair of edge kinds. `present_plane` already states the rule for two lines ("read in pieces… each a convex corner of its own… each piece has its own zero"); this is that rule on a curved chart.

**What it concedes.** At the vertex: only the two concessions the module already has — the two edges' chart ends at `V`, within ε of each other, are read as one point (`on_vertex`), and a corner's offset off its separator is read by value within ε. Past the vertex: nothing. No stored curve is continued, the cuts lie in the torus's own surface where its chart is exact, and every face point past the vertex lies in a piece signed strictly.

## Premise check
1. **Does this corner need reading at all? Yes, but the statement doesn't say why.** `first_order` tries the torus's own surface as separator first, with only the plane face presented; that would certify the pair with the torus's corner unread. It fails because a carrier signs no side that a row bounds (`unsigned_by_row`'s doc): the section spline lies on the torus only to within its tolerance. So across a section spline the graph separator is the only arm, and it needs both faces presented. That is the cause; "no corner reading takes it" is the symptom.
2. **The issue is evidence of a missing concept, not a missing table entry.** `reading_in` picks a reading by the two edges' kinds and the chart's kind; each hole is a tracker row. The plane has the concept (a sector in pieces); curved charts have one instance of it, the notch, tied to two wall images with a closed-form continuation.
3. "The plane is stuck there too" is, I believe, `unsigned_by_row` (stuck *against* an unpresented partner), not an unread plane corner. Not traced; see "Not checked".

## Why no crossing pair passes (my argument)
Let `R` be the cell's rectangle: under a turn wide, chart regular, `V` its only vertex, the row `E` and the spiric `O` its only boundary, one lift of each (the existing guards).
- **Cover.** Take a face point `p` of `R` in no piece. The segment from `p` to `V` stays out of every quadrant (each is a cone at `V`), so it misses `O`, which the leaned quadrant holds. If it meets `E` first, at a point other than `V`, it arrives from `E`'s far side through face points, so the face would lie on both sides of `E`: false for an edge with one use. Otherwise it reaches `V` through points outside every piece, which near `V` lie in the sector between `O` and `E` on the hole's side, since the leaned quadrant holds `O`'s tangent strictly. So `p` does not exist. Which rays are drawn decides what is certified, never soundness (the same remark `LEANS` makes).
- **Parting.** A pair is certified only if every piece of one face and every piece of the other have a separator strictly positive on one off its zero and strictly negative on the other off its zero. A common point lies in some piece of each, so the separator is zero there, so its torus chart point is on the row's own span or is `V`: the shared cell. No argument about a continuation's other points is needed, because no zero extends past the vertex.

## Tested (f64 samples in a script; the kernel was not run)
Surfaces from the statement; cell ±0.003 rad in `u`, ±0.008 in `v` about each corner.
- Corners reproduced: `V = (0.01, 0.092117, 1.508526)`, 270.193°; the others 269.788°, 269.910°, 270.097°. Row 0.08°–0.13° off a parallel, spiric 0.07°–0.18° off a meridian.
- **Cover:** about 19,400 face samples per corner, none outside the pieces, at all eight corners.
- **The valid partner** (the bar's side, leaving either way, its corner 89.57°–90.43°): parted at all four angles. Graph: at least +0.50 per metre from the row on the strip, at most −0.50 on the partner. Planes through `V`: quadrants at least +0.43 per metre from `V`, partner at most −0.37.
- **Must refuse**, the partner run on 2 mm past `V`: (a) its edge lying in the torus face on the section's continuation; (b) crossing the torus there; (c) crossing off the continuation, bent 27° either way. Each really meets the torus face and each fails a required sign, at all four angles. The plane through `V` fails every one; the graph alone would have passed several, which is what the quadrants are for.

## How far it reaches
- **Curves:** any shared curve that is a graph over a chart axis at `V` with a decided rate, row or closed form; any other edge with a decided first-order rate (`leaves_line` reads rows at first order).
- **Charts:** wherever the quadrant and curve readings are argued today. A periodic axis adds nothing new: nothing is continued, so the under-a-turn cap on a continued span isn't needed, only `wraps` and the copies held apart.
- **Angles:** every decided reflex angle short of a full turn, with at most two coordinate quadrants before the leaned one. Not a straight angle within the band or a G1 joint (order two's). Not a full turn, where the two edges leave along one ray: the body's tangency, tier 3's tie.
- **Not reached:** three or more edges at `V` in one cell on a curved chart; a collapsed chart point.

## The alternatives, as final states
- **B. Run the row on along a cut** (the notch generalised: first piece the face's side of the row and then the parallel, zero the whole run; second the quadrant to the spiric). Sound by the same cover; two pieces. It lost because its zero runs past the vertex on a line the body doesn't have. `past_read` admits such a zero only against a partner whose zero is on the shared cell, and at the obtuse corners (90.42°) I expect the plane's own reading to be a run past `V` along the bar's edge; `graphs_of` says two such "answer nothing". It also needs a fifth case in `past_read` and a graph run with no edge key. Reversible either way; the cover argument is shared.
- **C. Give the row a continuation** (extend the spline, or march the section past `V`). Lost: a continuation carries no certificate past the span, so its distance from the true section grows with length, a rate times a length (PR 8533 took those out). And none is needed, since the cut need not be on the section.
- **D. Let a carrier sign a row-bounded side, conceding the row's offset within ε** (PR 9909's "leaving at an angle" case). This pair would then need no torus reading. Lost as the answer: it does nothing where the partner has no implicit surface or its own corner is a run, and it leaves this corner `Structural`. It may be worth a row of its own; I did not weigh it fully.
- **E. Leave it refused.** Not coherent: a bar through a donut is a valid body that main builds.

## Ratified text
None must change. I would add one sentence to `crates/topo/README.md`, "The embedding question", beside "The proof parts two pieces by a separator…": *a corner wider than a straight angle is read in pieces, each under a straight angle, cut by rays the proof draws inside the face; a stored curve is read past its end only where its form continues there.* It binds future work, so it waits for Ev. The neighbouring sentence ("a curve run on past its end") reached the README in an agent's restructuring commit (`1cb7dc8843`); I did not trace it to Ev's words.

## Confidence
- Sectors with on-cell zeros are sound: `sure`.
- This is the better final state than B: `likely`. It turns on the partner's reading at obtuse corners, which I read off the code and did not run.
- Three pieces are today's means; a bisecting ray and a strip leaned along it would give two, as the plane has: `unsure` which is better, and it changes nothing above.
- It subsumes `present_notch`, the fold-back and `Reflex::OneRun`: `likely`, and not required.

## For the orchestrator
- **Not checked:** no kernel code was run (no build cache; the gate isn't on main). Three claims to trace before building: (1) the plane is stuck only by `unsigned_by_row`; (2) at 90.42° the plane reads a run along the bar's edge, and the graph over that run signs the torus's strip (if not, the plane's corner needs the same rule); (3) `Psi`'s graph reads a strip clipped at the vertex's column when a few strip points project a hair past the row's end. The fold-back relies on (3) already on planes.
- **My numbers** are samples, not enclosures. The script is `/tmp/claude-0/s/807601578181/scratchpad/corner2.py` in this session; I can paste it.
- **Off the question:** the statement's "the two edges as one run… this is none" hides a harder obstacle: row then spiric turns 90°, so it is a graph over neither chart axis. No run reading could take it on any chart.
- **Independence:** I read main, the six merged PRs and `embedgate/gate`'s README (which has no "embedding question" section; that text is on main only). I did not look at other `embedgate/*` branches, open PRs, `work/embedgate/log.md` or any `analysis/design-fork/*` branch, and glimpsed none.
