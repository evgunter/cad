# corner readings: the read of the delta

Head read: `4f111f1a35151cbd7ec3e28deced8f02c052d570` (code `bcc8ae5d8b`),
against my last read `83a679031f` and main `e75c82f958`.

**VERDICT: NOT-MERGEABLE-AS-IS.** One MAJOR, in one of `ThinLine`'s two uses.
N1 is cured. The rest is ready.

`ThinLine` in `sides_are_the_faces` certifies faces that cross 0.87 m from the
one vertex they share, with the line enclosed only `±1e-12`. Main certifies
none of them. With that use withdrawn, every reflex-corner body still holds
at the least ε. `ThinLine` in `vacuous` is the other use. Two of those bodies
need it, and I found nothing that it hides.

New findings: 1 MAJOR, 0 MINOR, 2 NOTE.

---

## My last findings

| | what became of it, and how I know |
|---|---|
| N1 MAJOR, `rect_corners` at any width | **cured.** `CornerAt::of_lines` asks a `JointEnd` of both lines' box unless the cell is beside both. My probe, same cases: at `±5ε`, `±1e-6`, `±1e-3` and `±0.05` the head certifies 0 crossing pairs (at `83a679031f` it was 64, 48, 48 and 42). Case 18678 of seed 11 no longer certifies; with the width unasked it does again. |
| N2, the sphere's whole turn | **cured.** `within_turn`'s doc and `window_of`'s comment now say that `turn_start` may move it. |
| N3, `vacuous`'s width | **cured.** It asks the width, and the README line is true of what is left. |
| N4, joints at a large radius | **answered** in `JointEnd`'s doc. |
| N5, the BODY on `line_cut` | **cured.** |
| T1, a rule that readers are asked to follow | **cured in part.** The claims carry types now. `ThinLine` is still turned into a `bool` at both its uses, and M1 is at one of them. |
| T2, two rules for a whole turn's start | **cured** (`start_in_gap`). |
| T3, `turn_start`'s first sentence | **cured.** |
| T4, T5, T6 | not addressed, and none has to be. |

---

## New findings

### MAJOR

**M1. A side left open inside a thin line hides a crossing all along the
line, far from any vertex.** DEMONSTRATED at the departure, on a hand-made
boundary. `sure`. `crates/topo/src/injective.rs:9428`, `sides_are_the_faces`,
the `OnSide::Around` arm.

The wall is a cylinder's, over the parallel `v = ½ ± d`. Its edge on the
parallel runs from a convex corner `V` at `u = 0` to a reflex corner `W` at
`u = 0.3`. Past `W` the face goes on below the parallel. A plane face with
its own corner at `V`, sharing `V` alone, leaves `V` just below the parallel's
plane. The cell is `u ∈ (0, 0.9)`, inside the parallel's enclosure.

- The edge does not cover the side, so the side is asked to be open. The cell
  is inside the enclosure, the line is thin, and it is conceded.
- `zero_of` reads that side as `Zero::Through(YLo, …, V)`. The separator is the
  parallel's own plane, which holds the whole circle.
- The wall is read as lying above it, over the whole rectangle. Past `W` it
  also lies below it, down to the enclosure's low end.
- The plane face is below it too, and meets the wall there.

Probe `zz_open2`, 348 crossing pairs at each width, default ε:

| `d` | certified, head | certified, main | head with this use of `ThinLine` withdrawn |
|---|---|---|---|
| `0.001ε` (`1e-12`) | **210** | 0 | 0 |
| `0.1ε` | **210** | 0 | 0 |
| `0.5ε` | **162** | 0 | 0 |
| `1ε`, `1.9ε` | 0 | 0 | 0 |
| `2.1ε`, `10ε` | 0 | 0 | 0 |

```
topo_pr3 zz_open2 --nocapture          (head)
ZQ line 1/2 +- 0.001 eps: clear certified 102; crossing 348 certified 210, farthest
   0.8679045121663315, V 5.0e-13 over the low end, slope 4.4e-13,
   cell (0.0, 0.9) x (0.499999999999, 0.500000000001) Certified { corner: false }
topo_mn2 zz_open2 --nocapture          (main)
ZQ line 1/2 +- 0.001 eps: clear certified 0; crossing 348 certified 0
```

**Why the concession is not a joint's.** `ThinLine`'s doc says that it concedes
"what the line's own edges' ends do", and `joint.rs` opens by saying that what
happens inside an enclosure `4ε` wide "is a meeting at the vertex". That is
true of an end, whose enclosure is small on both axes. A line's is small
across it alone. What is conceded is a strip as long as the cell.

**What limits it.** The crossing is never deeper than the line is wide. I reached no
body with it. A line `1e-12` wide needs no parameter box, though: it is a few
thousand roundings.

**Whether a body needs it.** This use, no body that I ran:

| at ε `1.37e-12`, `a_reflex_corner_on_a_cells_side` | |
|---|---|
| open-side use withdrawn, touch kept | 8 of 8 pass |
| touch use withdrawn, open side kept | 2 fail: `the_coaxial_seam_at_interval`, `the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex` |

My own bodies, with the open-side use withdrawn, at the default ε and
`1.37e-12`: 261 of them, the same ones hold. Notched bends at `Interval` take
more splits (5,569 against 5,436, and 9,070 against 8,391). I did not run the
lane's fast and slow sets with it withdrawn.

### NOTE

**M2. The README and the BODY state the same thing as harmless.** `sure`; it
goes with M1. README, "A boundary line against a cell's side": the cell is
read as going on past the edge's end "where the line is no wider than a joint
concedes: what goes unread is then within that width". Within it across the
line, and not along it. The BODY's row for `ThinLine` says "what goes unread
across this line is a joint's". `of_clips` is listed as true at every value,
and its argument, that the face's part is the vertex's quadrant, does not hold
where one of its clips is a side open inside a thin line. I built no case of
that last one.

**M3. `CornerAt::built_at` says "by construction", and three of its six uses
are built at an edge's end.** `likely`, wording only. See below.

---

## What the brief asked

**1. Can a place still claim from an enclosure wider than a joint?** I found
none. I read every caller of `Clip::line`, `covered`, `line_on_side`,
`on_cell_side`, `line_run`, `run_on`, `joints` and `reach_into`, and every
`Zero::Point`, against the BODY's list, and the list is complete. The types
do not stop M1, because the width was asked there and it was the claim that
was wrong.

**`built_at`'s six uses.** In each, the map's origin is an enclosure of the
place it is built at, so the corner is that place at every value, and the
cell is hulled with it. That place is:

- the vertex's stored point, or an edge's end there, in the plane's quadrant
  (`:12166`) and sector (`:12310`);
- the line edge's end, in the plane's corner by a line (`:19156`, `:19159`) and
  its wedge (`:19202`);
- the leg's end, in the spline's quadrant (`:20871`).

An edge's end and the vertex are two readings that the body's certificates
bind, so this concedes the joint and no enclosure's width. The value that
`sign_on` asks at the corner is an enclosure too, so a wide one refuses.

**`Cover::across_vertex` and `past_corner`.** Both say that they concede nothing
to a width, and that is so. Across a vertex, one edge covers up to it and the
other on from it, wherever it is in the hull. Past a corner, what lies past the
vertex is off the other line's face side, at every value of both.

**`ThinLine` in `vacuous`.** By reading, it hides nothing that the face can
have. An `outside` line has no value inside the cell, so the gap is between
the cell and the line. A face that came back in it needs a second line there,
with the cell on its face side. That line goes to `beside`, `reach_into` finds
it, and `vacuous` is not asked. It would have to be a line that the cell's
ball does not list.

**2. The random checks, with the same draws.** Sources in
`review/corner-readings/probes/`.

| | draws | far crossings | certified |
|---|---|---|---|
| seed 11, default ε (it found N1's case) | 250,000 | 506 | 0 (was 1) |
| seed 12, 1e-6 | 250,000 | 509 | 0 |
| seed 13, `1.37e-12` | 200,000 | 380 | 0 |
| seed 21, aimed at a wide corner, default ε | 200,000 | 230 | 0 |
| seed 22, the same (it found 21 with every end conceded) | 200,000 | 180 | 0 |
| seed 23, the same, 1e-6 | 200,000 | 184 | 0 |
| seed 24, the same, `1.37e-12` | 200,000 | 231 | 0 |

Seeds 12 and 13 counted 517 and 381 before: I tightened when a crossing counts
as inside the partner between those runs. The random check does not find M1.
It draws no partner that leaves the line by less than ε.

**3. Lost answers.** None. My 501 bodies and poses, at both scalars and the
three ε, against my logs of both earlier heads: the same ones hold as at `83a679031f`, and nothing that main
(`8199263fc2`, my earlier run) certifies is lost. Splits are equal to
`83a679031f`'s or fewer.

**4. The README and the BODY.** M2 is what I found untrue. The *Not yet* list
is true by reading. I did not check the BODY's counts of what the lane ran.

---

## Ran, and only read

Ran: the three probes on the head and on main `e75c82f958`; the random check on
the head (and 100,000 draws of seed 11 on main: 205 far crossings, none
certified); three planted changes (the corner's width unasked, and each use of
`ThinLine` withdrawn); the 501 bodies on the head; the reflex-corner bodies at
`1.37e-12` with each use of `ThinLine` withdrawn.

Only read: `turn_start`'s split seam, the cover's window, `built_at`, `Cover`,
the touch, and the lane's suites. I did not run the lane's rows.

A probe `zz_open`, the same idea on a line held on `u`, certifies no
crossing: the plane offered there depends on the partner. I left it out.
