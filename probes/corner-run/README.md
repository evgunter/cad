# corner-run probe (measurement, not for merge)

Branch `embed/corner-run-probe`, cut from `embed/no-run-gate-signs-probe` @ 8a16efc1aa.

## Switches (environment variables)

- `NRG_S` = 0 | 1 | 2 (from the base probe, `nrg_s()` in `crates/topo/src/injective.rs`):
  unset/0 is S0 (the base head, the no-run-gate branch, first-order run lever
  already removed there); 1 is S1 (`nrg_band` reads the lever sites as the
  enclosure's sign); 2 is S2 (S1 plus `tied_parted`'s `level` forced true).
- `NRG_AG` set: logs `NRG-LL` (every leaves_line piece) and `NRG-AG Local at line N`.
- `CR_V=<vertex text>|all`: logs `CR-READING` (the reading_in entry taken) and
  `CR-PRESENT` (which reading presented a Line corner) at that vertex.
- `CR_RUN=1`: reading_in's Cylinder arm gives `Reflex::OneRun` (not `Unread`) when the
  other edge is not straight and its row is harmonic or projected.
- `CR_FACTS` set: the test dumps `CR-FACE`, `CR-EDGE`, `CR-DERIV` for the square case.

## Commands

Env: `/home/user/corner-run-scratch/env.sh` (the gate's `test` env: opt-level 1,
LTO off, line-tables, integration binaries at opt 0 via the wrapper; target dir
`/home/user/corner-run-target`; CARGO_INCREMENTAL=0; CARGO_BUILD_JOBS=3).

    CR_FACTS=1 CR_V=14v1 NRG_S=<s> CR_RUN=<0|1> NRG_AG=1 cargo nextest run -p sweep --test all \
      --no-capture -E 'test(the_model_reads_the_box_corner_by_hand_and_every_witness)'

The test logs `CR-PAIR` (pair 2v1 x 12v1 asked alone through `clearance::embedded`
with those two faces) and `NRG-DOOR` (the whole body) for each fillet order.

## Readings

### Step 1 (S0, switches off; test 15.1 s, gate test profile)

- 2v1 Plane y=0 normal +y. 9v1 Cylinder r 0.1 axis -x. 12v1 Cylinder r 0.1 axis -y
  origin (0.1,-0.75,0.9). 21v1 Line between 2v1 and 9v1.
- 20v1 Circle: on 12v1 a harmonic coordinate line held V v=-0.75, u in
  [pi/2, pi/2+5.236e-7]. **The 5.2e-7 rad is this arc's angular span**, not a
  dihedral. The dihedral plane 2v1 / cylinder 12v1 along it is pi/2 (axis normal to the plane).
- 8v3 Ellipse: harmonic non-iso rows on 9v1 and 12v1; on 12v1 v(t) = -0.65 - 0.1 cos t,
  u = pi/2 - t, 14v1 at t=0. f64 one-sided differences of v at 14v1:
  d1 2.5e-5, 2.5e-8, 2.5e-11, -1.1e-12, 0, ... (h=1e-1..); d2 0.0994, 0.09999,
  0.1000 (h 1e-3..1e-6), 0.111 (1e-7), noise below.
- The corner (12v1, 14v1, read 20v1, other 8v3) takes `Reading::Line(harmonic, Reflex::Unread)`
  (the Cylinder arm: harmonic row). present_line_corner: Local, so the corner ends Local.
- Pair 2v1x12v1 alone: Refused Uncertified {2v1, 12v1, Edge 20v1, Departure}, both orders.
- Body: Refused Uncertified {2v1, 9v1, Edge 21v1, Departure}, both orders.

### Step 2 ((R), `CR_RUN`; logs `CR-RUN`, `CR-GRAPH`, `CR-THROUGH`, `CR-GR None at <line>`, `CR-CLEAR`)

Verdicts identical with CR_RUN 0 and 1, both orders, S0 and S1:
pair 2v1x12v1 Refused Uncertified {2v1,12v1,Edge 20v1,Departure} (splits 88, certified 0);
body S0 Refused {2v1,9v1,Edge 21v1,Departure}, S1 Refused {2v1,12v1,Edge 20v1,Departure}.
With CR_RUN=1 the corner takes Line(harmonic, OneRun); line reading Local (leaves_line
Unread, 112 walks); run_from_line: reads_curve(8v3) true; present_curved(8v3, Run) Local in
56/56: column V monotone_run None (56); column U: beside_of refuses on local vertex 13v1
(50), monotone_run (3), the run arm's grown R has wall 25v1 beside (3). 20v1 is 5.2e-8 m
long: its far end 13v1 and ruling 25v1 are in reach of every cell the budget reaches
(smallest 12v1 cell 0.0123 rad x 1.46e-3). Plane side px Err(Local) in all 70 first_order
calls. The pair ends on the cell depth budget (`CellBudget::Depth` -> Uncertified).

### Step 2b ((M), `CR_M=1`; logs `CR-M`)

leaves_line's vertex piece let through on the f64 least second derivative's sign.
Pair 2v1x12v1: Embedded, both orders, S0 and S1, CR_RUN 0/1 (splits 21, certified 2);
corner presented by present_line_corner. Body: S0 unchanged; S1 Refused Budget{Depth 40,
6v1, 9v1} (distance sweep, non-adjacent pair; 14v1 lies on 6v1's carrier to 1.4e-14 m,
about 5.2e-8 m past 19v1's end — hand estimate from the carriers).
CR-M at 14v1: rate(t_v) [-5e-324, 5e-324] at every width; signed least second (f64)
0.09997 (w 2.45e-2) ... 0.1000 (w <= 3e-3 down to 1.46e-9); lever 1; depth
rate^2/(2 least) = 0 (f64 underflow) m.

### Correction to CR_M (applied before every step-3 reading below)

The first CR_M build multiplied the second derivative by `away`. The height off the line
is ½·h''·(t − t_v)², so the face side is `sigma` alone. At 14v1 away = +1, so the step-2b
readings stand (re-run after the fix: pair Embedded, body S0/S1 as above). The first
build's topo rows under CR_M are void.

### Step 3 (reach and safety; S0 unless named; gate test env)

Witness test (7 bodies x 2 orders = 14 door verdicts):
- CR_RUN=1 against off, under S0 and under S1: no verdict moves. leaning prism −0.5's
  receipt loses one split (436 -> 435).
- CR_M=1 against off: under S0 no verdict moves. Under S1 only the square moves
  (2v1x12v1 Uncertified -> Budget Depth 40 on 6v1x9v1).
- CR_M lets 18 walks through by the second-order sign per run: 14 in the door runs on 4
  bodies (bracket y=0 2+2, bracket y=1 1+1, leaning prism −0.5 2+2, the square 2+2), plus
  4 in the square's pair-alone runs.
All 11 rows of band_turn_overrun_fillet_model.rs and band_turn_overrun_verdict.rs pass
with each switch (as they do off). The verdict file does not ask the embedding door.

topo, `--profile ci -E 'test(/corner|reflex|presentation|run_/)'`, 588 tests:
- off: 2 fail at the probe base (second_order_rows::the_sagitta_is_levered_at_the_run_handed_in,
  tied_rows::an_end_with_no_run_is_never_read_at_second_order).
- CR_RUN=1: +2 fail. presentation_rows::a_curve_tangent_to_a_rim_at_the_corner_is_not_read_by_the_line
  (pinned Local; now Of((0.95,1.05),(0.45,0.5002538...)), presented by the run) and
  presentation_rows::a_curve_that_rises_back_across_the_rim_is_not_read_by_the_line
  (pinned Local; now Of((0.95,2.0),(0.3,0.55)), presented by the run).
- CR_M=1 (fixed): +3 fail, each a reading-identity pin now read by the line, not the run:
  a_line_tangent_to_the_arc_at_the_corner_is_read_with_it_as_one_run ("a run, the line shared"),
  a_planes_line_edge_is_read_through_its_corner_with_an_arc ("the tangent join at (1, 0) is one run"),
  the_graph_runs_on_along_an_arc_the_cell_reaches_at_the_vertex_alone ("the floor is read by the run").

### 6v1 x 9v1 (S1 + CR_M; `CR_DIST=1` logs `CR-DIST`, `CR-MINSEP`, `CR-VERTEX`, `CR-EDGEENDS`)

Band zero eps = 1e-9. 6v1 (the leaning end plane) has vertices 1v1, 13v1, 12v1, 5v1;
9v1 has 14v1, 10v1, 9v1, 15v1. They share no vertex and no edge.
13v1 = (-4.7123887062e-7, 0, 0.8999999476401225), 14v1 = (-4.7123888414e-7, 0, 0.9).
Gap bracket [5.23598775e-8, 5.2359878e-8] m (52 eps):
- lower bound: 9v1 has z >= 0.9 (z = 0.9 + 0.1 cos u, u in [0, pi/2] from its rows);
  6v1 is a planar polygon, so its z <= its largest vertex z, 0.8999999476401225;
- upper bound: |14v1 - 13v1|.
clearance::min_separation(6v1, 9v1) gives lo 0, hi 1.43e-3, refused 13: no bracket.
Deepest cell pair, depth 40:
- 6v1 cell u (-0.39999995, -0.39912104) v (-0.75, -0.74853516),
  box x [-4.71238871e-7, -4.70778676e-7] y [-1.46e-3, 1.8e-15] z [0.89912104, 0.89999995];
- 9v1 cell u (pi/2, 1.58306817) v (0.99902365, 1.00000021),
  box x [-4.71238885e-7, 9.76e-4] y [-7.5e-6, 0] z [0.89877285, 0.9];
- box separation [0, 2.146e-3].
The boxes overlap on all three axes: each cell is about 1 mm, against a 5.2e-8 m gap.

## Second measurement: pairs that share nothing and end on the depth budget

### The count (`CR_COUNT=1`; `count-hook-on-main-5891164cbd.patch`, the same `cr_count` in this branch's clearance.rs)

The hook sits in `clearance::embedded`. After the door's own sweep, it asks every pair of the
scope's faces that share no vertex through `lane.sweep` over the two single-face windows. That is
the door's sweep, with `same_body` set and the door's own verifier. It logs each pair that does not
hold, with the shortest edge chain between the two boundaries (BFS over the vertex-edge graph) and
the least vertex-to-vertex distance (an upper bound on the gap).

Main @5891164cbd, worktree /home/user/corner-count-main, gate test env:
- **Sweep embedding rows:** every test in the 16 files that call `embedded`, 297 tests, 1725 s serial.
  - 6 fail on main with or without the hook: a red main, not this probe.
  - 49 non-sharing pairs end on `Depth{40}` (`count-main-depth40-pairs.txt`), in 8 tests. Every one
    has chain None (the faces are in different components) and every body is built to cross or to
    refuse.
- **Tour walk** (`embed_walk`, dev profile at opt 1): 82 of 85 hold. Its non-holding non-sharing
  pairs are bench, bench60 and bench90's box copies, Violated (crossings), chain None. No depth-budget pair.
- **Census:** not run. On main, finish does not ask the embedding door; the per-finish ask lives on
  `embed/gate`, and a run over the whole suite costs hours.

This branch (witness test, 7 bodies x 2 orders): the only non-holding non-sharing pair is the
square's 6v1 x 9v1, `Depth{40}`, chain 1 (edge 20v1), least vertex pair 5.236e-8 m, in 4.8 ms.
It is the same under S0 and under S1+CR_M.

### Near-run's part reading (`part-reading-on-near-run-f12a6bef93.patch`, `CR_PARTS=1`)

`part_distance::ask` returns at `sh.cell(&x.boundary)?` (`None`) for a pair that shares nothing.
The probe `cr_parts_apart` therefore calls `distance_to_face` for every part from `parts_beside`
(all parts, since nothing is shared). All 16 parts of 6v1 and 9v1 read Clear, in about 50 ms per
order (gate test env). 25v1, 13v1, 21v1 and 14v1 take 2.3, 1.7, 0.06 and 0.03 ms. A reading stops
once its low end passes the band, so it reports no value of the gap.

### min_separation (`CR_MINSEP=1`)

All 13 refused pairs per call are `Depth{40}`. The 6v1 cells are 0.88 x 1.46 mm and the 9v1 cells
6.1e-3 rad (0.6 mm) x 1.95 mm. The box separation low ends run from 0 to 1.5e-3. Three read 0; one
reads 5.236e-8. Two of the zero pairs hold a 9v1 cell wholly past u = pi/2 (u0 1.57693), off the
face, which the region reader did not decide outside. `lo` is the minimum of those floors, so it is 0.
