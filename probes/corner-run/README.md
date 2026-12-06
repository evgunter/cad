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
