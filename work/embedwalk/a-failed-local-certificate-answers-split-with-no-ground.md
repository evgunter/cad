---
id: a-failed-local-certificate-answers-split-with-no-ground
kind: issue
title: A local certificate that fails answers Split with no ground, so the engine learns that no cell of any size will certify only by reaching the depth floor or the budget: where a refusing ask's seconds go
status: closed
pr: 8784
closed: 2026-12-08
opened: 2026-11-21
priority: P1
cost: H
refs: [a-refusing-ask-runs-on-to-its-whole-budget-looking-for-a-verified-crossing]
---


## Finding

From the design fork on `a-refusing-ask-runs-on-to-its-whole-budget-looking-for-a-verified-crossing`
(fork-log row 296, PR 7309) and the gate lane's measurement of where a
refusing ask's seconds go (`origin/embed/gate-measure`,
`measure/gate/walk-rows.tsv`, population in `walk-population.json`).
Both designers named it; neither traced it cell by cell, so the cause
below is read off the code and the measurement, not demonstrated.

**The measurement.** On the 13 dearest refusing asks of the suites
(torus bodies of 4 to 7 faces, 4,434 s in all) the first refusal comes
within 3 splits. Then 4 to 21 other face pairs refuse in their turn,
and 3,250 s pass before each of those reaches its own first refusal.
On the cheap refusing asks the first refusal comes at the depth floor
(median depth 40) and 71 to 93% of the ask's time precedes it. No rule
about when an ask stops reaches either figure.

**The cause, as read.** A local certificate that fails on a touching
cell pair answers `Outcome::Split { arm, shared }`
(`crates/topo/src/injective.rs`), documented "No arm held here; a
smaller pair may", with no ground for the claim. The engine cannot tell
"this cell is too big" from "no reading exists for this shape at any
size", and learns the second only by reaching the depth floor or the
budget. The certificate knows more than it says:

- `departure` returns `split` whenever either face's part is not
  presented, and `stuck` refuses only when both are;
  `a-contradicted-extent-refuses-with-no-typed-cause` records the
  one-sided case running to the depth budget;
- `Unpresented::Local` is returned from about 30 sites, among them the
  fall-through arms of `present_chart` and its neighbours, where what a
  smaller cell would change is not said;
- `interval_sign_as` maps a decided `Zero` and an `Indeterminate` both
  to no sign, and the pair splits, where a distance cell in the same
  state refuses at once (`Bound::terminal`, `Sliver`);
- `CUSP_DEPTH`, the one early floor that exists, is by its own doc "a
  trade and not a derivation".

Instances already on rows: `vacuous-reads-a-cell-at-a-corner-local-at-every-depth`,
`a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth`,
`a-plane-faces-corner-that-is-not-strictly-convex-is-read-at-no-depth`,
and PR 7113's re-review (an off-axis sphere union that main refuses at
once takes 2,000 to 4,400 splits to refuse once a pose reads its waist
corner).

## What is needed

`[one-way.readings]`: "an unlisted arm refuses typed, naming what it
lacks; no arm answers a default value". A split is to carry its ground,
the thing a smaller cell would reduce (more boundary in the cell than
one reading takes; a margin that straddles the band's edge); a failure
with no such ground refuses that cell at once, typed. At `Interval` and
`Sym` a margin that is wide because the parameter box is wide is such a
failure. A ground typed wrongly refuses a cell a smaller one would have
certified: an over-refusal, never a wrong `Embedded`.

**Measured first** (asked of the gate lane, 2026-11-21): for every
touching cell pair that answers `Split` on the 13 dearest asks and a
sample of depth-floor asks, which part failed and how, and whether the
child failed as its parent did; per refusing pair, the depth at which a
reason no smaller cell changes first appears and the splits after it.
That is this unit's saving, and it decides whether the embedding ask
can stop only at a verified crossing (PR 7309's second decision).

Not dispatchable until that measurement is in and the engine units in
flight on `injective.rs` have landed: it touches every presentation.

## Measured (gate lane, 2026-11-21 to 22): the splits by reason

`origin/embed/gate-measure` at `abf225214e` (every split's reason
recorded as class, site and shared cell, and inherited by its
children; no verdict changed; population and rows in `measure/gate/`).
The finding above does not survive it as written.

**The 13 dearest refusing asks (929,000 splits).**
- **905,000 (97%) are NON-touching cell pairs**, split because their
  separation's enclosure straddles the band's edge
  (`lo < K·ε ≤ hi`); 900,176 repeat their parent's reason exactly.
- Touching pairs where a local certificate answered `Split`: 24,000.
  One part presented and the other `Local` at an edge no presentation
  reads, about 19,000; a `Structural` part, about 4,000; both
  presented with the departure sign straddling zero, 354; `Local` in
  `zero_of` 281, in `present_chart` 220. No margin wholly in band.
- Per refusing face pair (166): a refusal that is provably safe to
  make early (a `Structural` part, or a margin or separation wholly in
  band) exists in 9 pairs, first at depth 11, and saves 6.9% of the
  time. Refusing a pair whose every split below some depth repeats its
  parent's reason would save 87.8% (72 pairs, from depth 1), and is not
  sound as stated: a straddling separation can still narrow.

**A sample of 40 asks whose first refusal comes at the depth floor
(34,000 splits).** Distance undecided, straddling: 53%. Touching:
`present_plane`'s catch-all (a cell holding three or more of the plane
face's edges) 9,746; `present_plane` at a corner (a lean or span sign
undecided) 4,739; both presented with the departure margin WHOLLY IN
BAND 1,282; no separator found 299. Units are in flight on each of the
three (`embed/strip`, `embed/straight-corner`, `embed/remeter`).

**The 38 asks that crossed after a refusal:** 5 crossings were found at
depth 2 to 5 at a fresh subtree root, 33 at the depth floor. A walk
that after its first refusal split only non-touching pairs would still
find 32 of the 38, and on the dear asks that is nearly the whole walk.

**What is not yet known, and decides what this unit is:** whether the
straddling distance pairs are the neighbourhood of a touching pair
whose certificate failed (near a shared edge the distance goes to zero,
so cells beside the shared cell straddle at every depth; then they are
the local failure one level removed, and the unit is what a failed
touching pair owes its neighbourhood), or faces that truly come within
the band of each other off their shared cells (near-tangent
placements; then the unit is about a separation that never leaves the
band's edge, which is a reading of the band and not of a split's
ground). Asked of the gate lane on 2026-11-21.

## Measured (2026-11-25): where a refusing ask's splits and seconds go on main

**Instrument.** `origin/embedwalk/split-ground-instrument` at `46dac1094`
(not for merge): `origin/main` at `c85571202` plus
`crates/topo/src/split_ground.rs`. The gate's ask is ported, not merged:
a log-and-pass hook in `AtRestBody::validate` asks
`clearance::embedded` of each solid against itself at the gate's
budget (depth 40, 65,536 cell pairs) and drops the verdict. Every
split the walk makes is recorded with its reason, its parent, its
depth and the seconds spent classifying its pair. A touching pair's
reason is the departure exit and each face's presentation state, with
the `Unpresented::Local` site by line. A distance pair's reason is its
separation's class and whether its faces share a cell. No verdict
changes. Scripts, filters, logs and the summary are in
`measure/split-ground/` on that branch.

**Population.** The gate lane's own population
(`measure/gate/walk-population.json` on `origin/embed/gate-measure`):
its 4 dearest tests (`dear`) and its 39 depth-floor tests
(`m5_floor`). They were run on main with the hook on, and every one
passed. That gave 2,107 gate asks: 252 refusing, 41 crossing and 1,814
embedded. Every refusing ask comes from the hook. The 17 refusing asks
of the dear tests are the bodies of the 13 dearest asks measured on
2026-11-21. The 235 refusing asks of the floor tests come from 17 of
those tests.

**The dear asks are gone.** Each dear test's gate asks, in all, and its
test time: two donuts in general pose 6.3 s (test 88 s; 1,930 s
before); a ball against a donut 4.8 s (35 s; 999 s); a ball and a rod
against a donut 3.4 s (24 s; 448 s); a ball round the donut's axis
2.1 s (20 s; 311 s). Every refusing dear ask refuses at depth 0 or 1,
after 0 to 3 splits, on `Uncertified { arm: Departure }` from
`stuck-both`. Both parts are `Structural` (sphere or cylinder against
torus), which is a reason no smaller cell changes, and the engine
already refuses on it at once. The cost on 2026-11-21 came after the
first refusal, and "an ask stops at its first finding" removed it.

| group | refusal | asks | secs | splits | median refusal depth | least share of the ask's time before its refusal |
|---|---|---|---|---|---|---|
| dear | `Uncertified`, stuck-both (Structural + Structural) | 17 | 7.80 | 14 | 0 | 0.999 |
| floor | `Uncertified` at the depth floor, both parts `Local` | 170 | 4.37 | 66,224 | 40 | 0.987 |
| floor | `Budget(Depth)`, a distance pair straddling (faces share a cell) | 53 | 2.25 | 36,895 | 40 | 0.990 |
| floor | `Uncertified` at the floor, `Local` + `P-side` / `P-point` | 10 | 0.62 | 4,058 | 40 | 0.994 |
| floor | `Uncertified`, stuck-both | 2 | 0.00 | 30 | 0 | 0.988 |

Every refusing ask has exactly one refusing face pair, since the walk
ends at its first finding. At least 98.7% of each ask's time precedes
its refusal, the rest being the report. The question "seconds after the
first refusal" therefore has no content on main.

**Splits of the 252 refusing asks by reason (107,221).**

| reason | splits | child as its parent |
|---|---|---|
| touching, both parts `Local` | 61,380 (57.2%) | exact repeat 22,166; both still `Local` at another site 30,653; changed 80; root 8,481 |
| distance, `lo ≤ 0`, faces share a cell | 37,231 (34.7%) | exact repeat 34,391; changed 2,840 |
| distance, `lo ≤ 0`, faces share nothing | 4,271 (4.0%) | exact repeat 3,938; root 333 |
| touching, `Local` + presented (`P-point`, `P-side`, `P-corner`, `P-curve`) | 3,585 (3.3%) | mostly exact repeats |
| touching, both presented, departure margin straddling | 602 (0.6%) | exact repeat 564 |
| distance, `0 < lo` in band | 150 | — |

None of these splits has a separation or margin wholly in band. The
`Local` sites, on either side at depth ≥ 30 on the refusing pair, are
all `present_plane`:
- 6,404 the two-line corner's convexity undecided;
- 889 the same, decided reflex;
- 1,188 three edges with no sliver end;
- 320 two edges that do not meet;
- 288 the catch-all, a cell holding 4 edges and 2 to 3 vertices.

At the floor itself, 142 of 170 refusals are both cells failing the
corner's convexity undecided.

**Per refusing face pair: a reason no smaller cell changes.** Read off
the code: `present_plane`'s corner convexity (`lean(n1, bv)`,
`lean(n2, a)`) is read from the two edges' whole segments, never from
the cell. So a cell that holds the corner fails it the same way at
every depth, whether the lean is decided reflex or undecided, and every
smaller cell that holds the vertex holds the same two edges. Count that
failure with a `Structural` part and a margin wholly in band or decided
zero.
- **Floor asks:** 233 of the 235 carry one, first at depth 2 to 5
  (on the refusing pair, depth 2 to 7). Of the 233 floor refusals,
  210 carry it in their own lineage, 188 of them from depth 2 to 6.
- **What comes after:** 77,034 of those asks' 106,900 splits (72%)
  and 5.2 of 7.0 walk seconds (75%) follow that depth.
- **Dear asks:** the reason is the refusal itself, at depth 0, with
  nothing after it.
- **Refusing at the parent's exact reason:** no reason repeats exactly
  below a stable depth. The median depth below which every split of
  the pair repeats its parent's exact reason is 37, and what follows it
  is 5,176 splits and 0.31 s. The site moves from cell to cell while
  the failure stays `Local`.

**The open question: the straddling pairs are the neighbourhood of a
touching pair whose certificate failed.**
- 37,381 straddling distance splits on refusing asks are on faces that
  share a cell, and every one has a touching ancestor: 28,192 on the
  refusing pair and 9,189 on another pair. Most (28,557) are more than
  3 generations below their nearest touching split, and only 2,013
  have a sibling that splits touching. They are cells beside the
  shared cell that never hold it, so `Near::of` reads them not
  touching, and their enclosures overlap at every depth.
- Their separation never narrows toward a positive value in band. `lo`
  stays at or below 0 to depth 39, and the median `hi` shrinks with the
  cells, from 2.1 at depth 0 to 4 down to 7.9e-3 at depth 35 to 39.
  No split anywhere has a separation wholly in band.
- The 53 `Budget(Depth)` refusals are such pairs reaching the floor,
  and 43 of them carry the corner failure in their lineage.
- Faces that share nothing straddle in 4,271 splits, all off the
  refusing pair. All of them are decided by depth 24; none reaches the
  floor, and none refuses.
- No face pair in this population comes within the band of another off
  its shared cells.

So on main the unit is what a failed touching pair owes its
neighbourhood: a touching failure no smaller cell changes refuses its
cell typed at once (here the corner, first seen at depth 2 to 5). Cells
beside a shared cell, which no distance test parts, then inherit that
refusal rather than being halved to the floor. On this population the
saving is 72% of the floor asks' splits. The whole of those asks is
7.2 s, against the dear asks' 7.8 s refused at once, and the dear asks'
cost is now the pair's own certificate at the root. That last point is
read off the timing, not traced: 0.3 to 0.5 s each on 0 to 3 splits.

**Demonstrated:**
- the refusal classes, depths and times above;
- that the first refusal ends every refusing ask;
- the splits by reason and their child-versus-parent relation;
- the depth at which a reason this section counts as fixed first
  appears, and what follows it;
- that every straddling pair on faces sharing a cell descends from a
  touching split, with `lo ≤ 0` and a shrinking `hi`;
- that no share-nothing pair reaches the floor.

**Read off the code, not demonstrated:**
- that the corner's convexity is cell-independent (the lean's
  inputs), and so that refusing at it is safe for the cell holding the
  vertex;
- that the straddling cells sit beside the shared cell rather than on
  it (from `Near::of` reading them not touching while the faces share
  a cell);
- where a dear ask's root seconds go.

The corner failure is the dispatched row
`work/embedcorner/a-plane-faces-corner-that-is-not-strictly-convex-is-read-at-no-depth.md`,
which already states that every smaller cell holding the vertex fails
it. This run is its census.

**Reproduce:**

```sh
git fetch origin embedwalk/split-ground-instrument && git checkout FETCH_HEAD
S=~/.local/share/cad-work/<lane>-scratch measure/split-ground/run.sh topo mesh sweep editor-core
python3 measure/split-ground/sg-summ.py $S/log     # reasons, lineage, sites, fixed depth
python3 measure/split-ground/sg-tables.py $S/log   # the refusal-class table
```

## 2026-12-01: the trigger fired (EMBED orchestrator)

This row was parked on EMBED's corner unit
`a-plane-faces-corner-that-is-not-strictly-convex-is-read-at-no-depth`
(PR 7627), which landed with EMBED's third landing and is closed, so
the row is open again. Its own plan stands: re-measure where a refusing
ask's splits go now that a plane face's corner is read as two pieces,
before cutting anything.

## Measured (2026-12-08): the floor asks are gone; the dear asks are back, at the depth floor, on a sphere against a torus

**Instrument.** `origin/embedwalk/split-ground-instrument-2` (not for
merge): the 2026-11-25 instrument with `origin/main` at `0180fb7e18`
merged in (after 8703, 8707, 8722, 8782 and EMBED's PR 7627). Its hooks
are re-applied by hand on today's `injective.rs`, `clearance.rs` and
`validate.rs`, and record the same fields. A touching split's reason is
now read at each `Split` exit of `first_order` (`unpresented`,
`both-presented` with the last undecided margin's class, `end`, the
lens's pencil). It also carries the `refine` side that `Outcome::Split`
now names, a presentation in pieces (`P2-…`), and the pair's extent
(`extent_of`). The extent is classed **a rounding** where four times its
upper end is below the band's escalation threshold, so that no sum of
two sines levers past it at unit Lipschitz. The run is on hosted CI:
`probe.yml` on that branch sets `CAD_SPLIT_GROUND` and uploads the log
as an artifact. Scripts and the reproduce block are in
`measure/split-ground/`.

**Population.** The same 43 tests as on 2026-11-25 (the gate lane's
`dear` 4 and `m5_floor` 39). Every one still exists under the same
name. Run 48138231065 ran all 43; 41 passed. Two dear tests were still
in their gate asks when the job's 3 h cap cancelled them:
- a ball against a donut: all 14 of its gate asks, the same count as on
  11-25, were logged;
- a ball and a rod against a donut: 8 of its 11-25 count of 13 were
  logged.
The ball-against-a-donut test was still running past its 14th ask,
1,349 s in, so an ask the log does not hold (one in progress is not
written) was running when the cap fell. The census below is therefore
short by at least six asks of those two tests.
Reruns of the two with a 6 h cap are 48173122970 and 48175332153.
On plain main (run 48173439966) the two tests take 80 s and 129 s, so the
hours are the instrument's gate ask, not the tests' own.

That gave 2,079 gate asks: 52 refusing, 37 crossing and 1,990 embedded
(11-25: 2,107; 252, 41 and 1,814). Every refusing ask comes from the
hook.

| group | refusal | asks | secs | splits | median refusal depth |
|---|---|---|---|---|---|
| dear | `Uncertified` at the depth floor; sphere against torus, both presented by a curve, extent a rounding (1e-17, 3e-17) | 2 | 6,896 | 53,372 | 40 |
| dear | `Uncertified` at the depth floor; sphere against torus, both presented by a curve, extent 0.6, no separator margin undecided | 3 | 3,872 | 14,784 | 40 |
| dear | `Uncertified`, stuck-both (Structural + Structural) | 10 | 113 | 32 | 0 |
| dear | `Uncertified`, stuck-both (`Local` in `sheets` + Structural) | 1 | 0.4 | 0 | 0 |
| floor | `Uncertified` at the floor, both parts `Local` | 14 | 0.27 | 4,817 | 40 |
| floor | `Budget(Depth)`, a distance pair straddling (faces share a cell) | 10 | 0.35 | 5,378 | 40 |
| floor | `Uncertified` at the floor, `Local` + a plane read in two pieces | 10 | 0.24 | 3,194 | 40 |
| floor | `Uncertified` at the floor, both presented, no margin undecided | 2 | 0.64 | 844 | 40 |

As on 11-25, each refusing ask has one refusing face pair and refuses at
its first finding; at least 98.9% of each ask's time precedes the
refusal.

**What changed since 11-25.**
- **The floor asks are nearly gone.** 235 refusing asks from 17 tests
  (7.2 s) are now 36 from 3 tests (1.5 s). The corner failure that
  carried 72% of their splits now appears in 20 of the 36. They are the
  reflex corner pierced through a plate, the short odd edge and the flush
  mitre.
- **The dear asks are back, and dearer than on 11-21.** On 11-25 every
  dear refusal was stuck-both at depth 0 or 1 (17 asks, 7.8 s). Now 11
  still are (113 s). Five sphere-against-torus asks of the two
  ball-and-donut tests instead walk to the depth floor, in 1,250 to
  3,515 s each (10,768 s in all).
  - Both faces are now presented, each by its curve (`P-curve`), where on
    11-25 they were `Structural`, so the engine no longer refuses them at
    the root.
  - No separator parts them at any depth.
  - A cell pair there costs 0.09 to 0.5 s to classify.
- **A share-nothing root costs seconds.** The stuck-both asks that refuse
  at depth 0 spend their 6 to 33 s on one or two share-nothing torus
  pairs at the root. Each is a single distance split of 6 to 18 s. The
  refusing pair's own certificate takes 0.3 to 0.5 s, as on 11-25.

**Splits of the 52 refusing asks by reason (82,421; 11-25: 107,221).**

| reason | splits | secs on the split cells | child as its parent |
|---|---|---|---|
| touching, both presented, extent a rounding | 52,354 (63.5%) | 4,835 | exact repeat 51,658; same class at another site 508; changed 188 |
| touching, both parts `Local` | 12,413 (15.1%) | 119 | exact repeat 6,097; both `Local` at another site 5,167; root 1,028; changed 121 |
| touching, both presented, no margin undecided (extent not a rounding) | 6,035 (7.3%) | 1,192 | exact repeat 5,207; changed 691 |
| distance, `lo ≤ 0`, faces share a cell | 3,491 (4.2%) | 1,734 | exact repeat 2,574; changed 917 |
| touching, `Local` + presented (`P-side`, `P-curve`, `P2-…`, `P-none`, `P-point`) | 6,197 (7.5%) | 359 | mostly exact repeats |
| distance, `lo ≤ 0`, faces share nothing | 953 (1.2%) | 114 | exact repeat 932; root 21 |
| touching, `Local` + presented, extent a rounding | 854 (1.0%) | 119 | exact repeat 734 |
| touching, both presented, margin straddling | 93 | 6 | changed 75 |
| distance, `0 < lo` in band; touching, `Structural` on a side | 31 | 14 | — |

No split has a separation or a margin wholly in band. The rounding
class's undecided margin is **decided zero**: the levered parting, about
1e-16, is below the band's zero threshold. The pair's `refine` is `None`
on 70,107 of the 77,963 touching splits, including every rounding split
with both faces presented.

On the refusing pair at depth ≥ 30, a side of a touching split reads a
curve 84,427 times (the dear asks). Its `Local` sites are
`present_plane`'s, but for 307 in `present_chart_in` beside a line
(sphere and torus):
- three edges with no sliver end, 1,176;
- two edges that do not meet, 320;
- a strip end's cap lean, 268;
- the catch-all (4 edges, 2 or 3 vertices), 240;
- the strip end's corner lean decided reflex, 18.

**Per refusing face pair: the first depth of a reason no smaller cell
changes, and what follows it.**

| ground | how it is known | asks | first depth on the pair | pair splits after | pair secs after |
|---|---|---|---|---|---|
| both parts `Structural` | the engine already refuses at once | 11 | 0 | 0 | 0 |
| a margin or separation wholly in band | `Indeterminate::terminal_sliver` | 0 | — | — | — |
| a strip end's corner lean decided reflex or undecided (`lean` reads the two edges' whole segments) | read off the code | 20 (floor) | 3 to 8 | 2,582 | 0.18 |
| **the pair's extent a rounding** | read off the code, with a gap (below) | 2 (dear) | 0 | 53,370 | 6,894 |
| none found | — | 3 (dear) and 16 (floor) | — | 9,414 and 2,500 (all of the pair's) | 2,991 and 0.25 |

- **The rounding class is the dear cost.** It is 63% of the refusing
  asks' splits and 63% of their seconds (6,895 of 10,880).
- **It is present from the root, on the pair's first touching split.**
  Every split after that repeats it (the extent is the faces', read off
  `Facts`, the same in every cell).
- **The cell along the shared edge then halves 40 times.** This is the
  instance `a-pair-whose-extent-no-rate-can-lever-past-the-threshold-is-halved-to-the-depth-floor`
  names, measured on the gate's own population: the sphere and torus
  of a ball against a donut, extent 1.1e-17 and 2.8e-17.
- **The other three dear asks have no ground.** They are the same
  faces' other pair, extent 0.6. Their reason changes down to the floor
  (the median depth below which every split repeats its parent exactly
  is 40), and no margin is undecided, so no separator reads them at all.
  Why is not traced.

**Demonstrated:**
- the refusal classes, depths and seconds above;
- that the first refusal ends every refusing ask;
- the splits by reason, with their child-versus-parent relation;
- that the five dear floor refusals are sphere against torus, both
  presented by curves;
- that two of them carry a rounding extent from depth 0, and every
  split below repeats it;
- that the other three have no undecided margin and no fixed reason;
- that a share-nothing root costs 6 to 18 s;
- that the two dear tests take 80 s and 129 s on plain main.

**Read off the code, not demonstrated:**
- that the corner lean is cell-independent (as on 11-25);
- that a cell pair holding the shared edge whose extent is a rounding
  is certified by no arm at any depth. Every arm the departure has
  levers at `extent` through `parts`: the carrier arm, `read_apart`
  under the planes and the graphs, `notch_apart` and
  `second_order_edge`. The exceptions are a `Departs::Clear` reading
  (`read_apart`), which parts without the extent, a `Vacuous`
  presentation, `tied_apart` and the lens's `pencil`. A cell holding
  the shared edge has both pieces' zeros on it, so it reads `Departs::At`
  and not `Clear`, but no row pins that;
- why the extent-0.6 pair reads no separator.

## What the numbers say this unit is (2026-12-08)

1. **The unit as filed has little left to save on the floor asks.** The
   one provably safe early refusal there is the strip end's corner lean,
   which is cell-independent: 20 of 36 floor asks, from depth 3 to 8,
   saving 2,582 splits and 0.18 s. That is not a unit's worth. Of the
   rest (`present_plane`'s three-edge and two-edge fall-throughs, the
   catch-all), a smaller cell does hold fewer edges, so a `Local` answer
   is right there.
2. **`Outcome::Split` already carries part of its ground.** On today's
   main it names `refine`, the one side a smaller cell would help
   ([`needs_smaller`]). "A split carries its ground" is therefore half
   built. The half missing is the ground a split with `refine: None` and
   both faces presented has. That is this run's two dear classes.
3. **The saving is the extent-rounding class: 6,894 s of the
   population's 10,880 refusing seconds.** It belongs to
   `a-pair-whose-extent-no-rate-can-lever-past-the-threshold-is-halved-to-the-depth-floor`:
   - a refusal at the pair's first touching split, typed;
   - or EMBED's fix (a), which gives the face a spanned run.

   **The design fork stands.** An early refusal there is safe for a cell
   whose pieces both read `Departs::At`. It is not shown safe against a
   `Clear` reading, a `Vacuous` cell, `tied_apart` or the lens's pencil,
   which do not lever at the extent. The fork is that row's; this unit
   adds its census.
4. **The residue is the three extent-0.6 sphere-against-torus asks**
   (3,872 s, 14,784 splits, no undecided margin, no fixed reason). It is
   filed as
   `a-sphere-against-a-torus-read-by-two-curves-splits-to-the-depth-floor-with-no-separator-margin-undecided`. It needs a trace of which separators were tried
   and why none signs, before any early refusal can be argued for it.
5. **The share-nothing root distance costs 6 to 18 s on a torus pair.**
   It is outside this unit, and is noted on that row.

So this row's remaining content is its rule, `[one-way.readings]` for a
split: a split names its ground, and a failure with none refuses typed.
It has no measured saving of its own beyond the extent class, which is
the other row's. Recommendation: close this row into the
extent-rounding row (its census is above) and the residue row once those
are dispatched, rather than dispatch it as a cost-`H` unit.

**Reproduce:**

```sh
git fetch origin embedwalk/split-ground-instrument-2 && git checkout FETCH_HEAD
gh workflow run probe.yml --ref embedwalk/split-ground-instrument-2 -f slow=true \
  -f package="topo mesh sweep editor-core" \
  -f filter="$(cat measure/split-ground/filter-*.txt | sed 's/)test(/) | test(/g')"
gh run download <run> -n split-ground-log -D $S/log
python3 measure/split-ground/sg-summ.py $S/log     # reasons, lineage, sites, fixed depth, extent class
python3 measure/split-ground/sg-tables.py $S/log   # the refusal-class table
python3 measure/split-ground/sg-groups.py $S/log   # splits by reason group and lineage
python3 measure/split-ground/sg-safe.py $S/log     # per refusing pair: each ground's first depth
python3 measure/split-ground/sg-dear.py $S/log     # each dear refusing ask by pair and reason
```

## Closed (2026-12-08, EMBEDWALK orchestrator)

The 12-08 census leaves this unit little saving of its own. The provably safe early refusals are:
- both parts `Structural`: the engine already refuses these at once;
- a margin wholly in band: never occurs;
- the strip end's corner lean: 0.18 s over 20 floor asks.

`Outcome::Split` already carries its `refine` side. The cost lives in two rows, and this unit closes into them:

- `a-pair-whose-extent-no-rate-can-lever-past-the-threshold-is-halved-to-the-depth-floor`: 65% of refusing splits and 63% of refusing seconds. That row's design fork is next.
- `a-sphere-against-a-torus-read-by-two-curves-splits-to-the-depth-floor-with-no-separator-margin-undecided`: the residue.

Not established: which change turned the ball-and-donut asks' faces from `Structural` (refused at the root in under 0.5 s on 11-25) into presented by curves, walking 1,250–3,515 s to the floor. The change is in the soundness direction, since a refusal now reads as a presentation, but its cost is the dear asks. No bisect was run.
