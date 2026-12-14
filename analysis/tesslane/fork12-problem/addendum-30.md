# Fork 12 — addendum 30: the arm divides one axis; the sentence says either (2026-12-14)

The same for both of you. Four reports from the lane are at the foot,
word for word; I have checked none of them. The four things the PR is
held on (triangles against main, the 1v11 fold, floors run-wide with
the "floor of 20" explained, the five tolerances) are NOT in these;
the lane has them next.

## One thing in them that I think is yours before anything else

**The lane's arm divides u only.** Its own words, on the meridian-rim
cell: "the arm divides only u. A meridian rim holds u, so it is a rim
along the OTHER axis, and the arm neither divides v nor imports a
v-end onto it… it is the same code with the axes swapped, plus the v
division's own count rule (rows are not a turn count on a torus's v;
the sphere's v is a half turn)."

The sentence both of you signed says "along one of its chart's axes",
and the rim definition says "holds one coordinate fixed while the
other runs along an axis of the chart". Read against the tree, as I
understand it (check me):

- every cell, control, ci run and pole-map run in this fork was a
  division of u, the angle about the axis of revolution;
- by the definition as written, an edge that holds u and runs along v
  is a rim too: a meridian circle on a torus or sphere face, and also
  a straight ruling or the seam on a cylinder or cone face;
- a straight ruling is chorded once and its chord is its arc: there is
  no lens and nothing to fold over, and today every lattice row of
  such a face falls "inside that rim chord's span";
- so as written the principle forbids something on the v axis of
  every cylinder face with a straight side that is harmless and that
  nothing measured.

What I am asking, and the options are yours: what does the text claim
about the other axis? Whatever you answer, say what must be measured
before Ev is asked, and what the `For Ev` says was and was not
measured.

## The rest, in a line each (answer only what changes something)

- **The two neighbour cells at tubes 0.01 and 0.005:** plain folds all
  4 (the same shape as before); own-face and run-wide end lines mesh
  all 4 with no round on any face, the outer face included. They do
  not separate the two forms.
- **The meridian-rim neighbour:** meshes under all three, but by the
  above it does not test what was asked.
- **The pole-guard cell** (a sphere wedge with a latitude rim; exactly
  one division column strictly between the pole side's two copies at
  n = 8): meshes on the plain arm with no round and passes the
  manifold check; under end lines the rim's end adds a second column.
  The lane infers the first row is far from the pole; a cell with a
  row nearer the pole might differ. Not traced.
- **Item D, the one-rim cells' two ends:** one line per end with no
  merge (0 clusters merged, 0 laid once), but the polygon's own corners
  stand 1 to 3 ulps off that line: the arm reads an end's u from the
  rim's pcurve at the edge's end parameter, and the polygon corner
  comes from the lift's joint point, a different expression for the
  same end.
- **The odd-n turned-chart control** (a cone on a cylinder, a full
  turn, offset −π; odd n at five δ): meshes under run-wide with no
  round, route_disagree 0. Without the walk the cone's columns are half
  a step off the shared rim's points and it still meshes.
- **The memo key:** `FaceInputs::gather` keys a rim's chord parameters
  and not a face's columns; the unit must fold the laid columns into
  the key, with a row that mutates a neighbour's rim and asserts a
  miss.

---

## The lane, word for word (lane-BC-poleguard-2309Z)

(lattice-node-out) B, C, and the `repeat_columns` cell. Measured, DIV2, removal off. Probe @ 3a62476af0.

B. The mid-step two-rim cells: brick y ∈ (0, 2), the y = 0 arc's end at −22.5° (c = (1 − r)·cos 22.5°), tubes 0.01 (c 0.91464) and 0.005 (c 0.91926), δ 1e9 and 1.
- Plain: all 4 FOLD on the inner face 1v7 (29–30 fold rounds). First fold: N14 (−315°, 225°) lattice node, B9 (−360°, 225°) a seam-ruling point, B5 (−337.5°, 180°) the arc's END vertex. The same shape as at tube 0.05 and 0.02.
- (c) and (b): all 4 MESH (190 / 210 triangles). NO face takes a fold or correction round, the OUTER face 2v5 included, where (c) puts the imported point mid-step on its rim.
- So on B (c) and (b) do not differ.

C. A neighbour across a MERIDIAN rim: built as two half-turn tori (each the circle revolved π) turned half a turn against each other and UNITED, less the box x ∈ (c, 2). The union keeps the halves' torus faces apart, so the inner half is two faces sharing meridian circles at u 0 and π. Cells r 0.05 c 0.85, r 0.02 c 0.85, r 0.05 c 0.8; δ 1e9 and 1.
- Main (no hack): r 0.05 c 0.85 FOLDS (faces 7v5 and 10v1, 18 fold rounds each); the other two mesh.
- DIV2 plain, (c), (b): all 6 runs MESH, no round on any face. Two runs per body (outer pair, inner pair), route_disagree 0.
- BUT the arm divides only u. A meridian rim holds u, so it is a rim along the OTHER axis, and the arm neither divides v nor imports a v-end onto it. What C asks (an inner face's arc end imported onto the meridian at mid-step of the v division) is NOT tested by this: it needs the arm on the v axis, which I have not built. Say if you want it; it is the same code with the axes swapped, plus the v division's own count rule (rows are not a turn count on a torus's v; the sphere's v is a half turn).

`repeat_columns`' cell (#678's shape under the division): the existing sphere-wedge row's body, `sphere_wedge(θ)` ∩ brick x < 0.8, given a LATITUDE rim by also cutting y < 0.5. Its sphere face 3v1 then has a pole side at v −90° from u 0 to u θ, and a coordinate-line rim at v 30°.
- θ = 1.0 rad, δ 0.2: n = 8 (set by the face's lattice), so the division puts EXACTLY ONE column (45°) strictly between the pole side's two copies (0° and 57.30°). That is #678's shape, which `repeat_columns` exists to clear and the division bypasses.
- Plain arm: MESHES, check_mesh passes (no NonManifoldEdge), 24 triangles, no fold or correction round. Rows at v −50° and −10°.
- (c): the latitude rim's end at u 22.52° becomes a second column, so two columns stand between the copies, which is not the shape. Meshes, 26 triangles.
- θ 0.6 and 1.5, and δ 0.05 at all three θ: mesh under plain and (c), no round.
- So the one cell built in the shape does not go non-manifold. INFERRED, not traced: the lattice's first row (v −50°) is far enough from the pole that the column's nearest node does not fan both pole copies. A cell with a row nearer the pole might.

Remaining: the sliver cells ×1e3 / +1e6 under DIV2 with corner dots; what the wide tilted cylinder's one correction answered (plain arm only); the v-axis arm if you want C done properly.

## The lane, word for word (lane-itemD-2259Z)

(lattice-node-out) Item D: on the one-rim controls, under (c) on DIV2, the top (v 90°) and bottom (v 270°) circles' ends on the inner face, compared bit for bit. MEASURED: the polygon's corner u, printed full precision.
- r 0.1 at c 0.54, 0.55, 0.58, 0.8: both ends of both circles bitwise EQUAL.
- r 0.1 c 0.56: one end pair differs by about 2 ulp: −0.9764105267938348 (v 270°) against −0.9764105267938343 (v 90°). The other pair is equal.
- r 0.1 c 0.85: one pair differs: −0.5548110329800715 against −0.5548110329800711.
- r 0.1 c 0.95 (face 1v7): one pair differs: −0.31756042929152184 against −0.31756042929152173.
- (r 0.05 and 0.02 not printed.)

What the arm did there (MEASURED counts, INFERRED reading):
- `cols_merged = 0` and `laid_once = 0` on all ten cells, so no column cluster held two different values.
- The lines (c) adds are each end's u read from the rim's PCURVE at the edge's end parameter. The polygon corners above come from the lift's joint points (`Lift::joint_point`), a different expression.
- So: the two circles' ends gave ONE line per end, with no merge needed. The polygon's two corners can stand 1 to 3 ulps either side of it, which is below the clearance the lattice keeps from the boundary.
- Not checked bit for bit: the pcurve end values themselves. That they agree is inferred from cols_merged = 0.
- So it is neither "two lines a rounding apart" nor a dedup by the arm. It is one line, with the boundary's own corners a rounding off it.

Next: what the wide tilted cylinder's correction round answered (plain arm only; it does not rise under (c)/(b)), the odd-n turned-chart control, B and C, `repeat_columns`' cell.

## The lane, word for word (lane-oddn-memo-2304Z)

(lattice-node-out) The odd-n turned-chart control, plus the memo-key paragraph. Probe: scratch `lane_cone_cyl` (pushed with the next commit).

THE CONTROL, measured:
- The body: a triangle (1, 0), (2, 0), (1, 1) revolved a full turn about y (the issue685 profile, full turn instead of π/6), giving a cylinder face 3v1 and a cone face 4v1 sharing the circle at (1, 1).
- Its charts are turned: DIV2's least-key walk reads the cone's offset as −π against the cylinder (logged, DIV2OFF).
- δ 0.3 → 0.02 gives n = 8, 8, 8, 9, 10, 10, 12, 13, 15, 16, 19, 23. The odd n: 9 (δ 0.15), 13 (0.06), 15 (0.05), 19 (0.03), 23 (0.02).
- DIV2 with (b), removal off: meshes and check_mesh passes at every δ, odd n included. No fold or correction round. route_disagree = 0. laid_once 1–3 at a few δ (points within the fold read's bound in space laid once).
- The old arm (LANE_DIV), same δ, with and without the phase walk: both mesh, no round. Without the phase: 8 origin mismatches, so the cone's columns are half a step off the shared rim's points at odd n. With it: 0.
- So at odd n the turned chart is visible to the division as a half-step, the phase walk removes it, and this body meshes either way. A phase of π is not invisible at odd n; it just did not fold here.

MEMO KEY, one paragraph (TRACED in `memo.rs`, no build). `FaceInputs::gather` folds, per face: δ, ε and k; the surface kind and fields; the sense; for each loop edge its direction, carrier and interval, chord-point positions, the identity relabeling of chord ids, and the chord PARAMETERS. It is read after the chord pass, so any change to a rim's chords is keyed. What a division unit adds that is NOT a function of those bytes is the face's COLUMNS (the run's n and phase, and under (b) other faces' ends). Two bit-identical faces in different runs could then share a patch with the wrong columns. The unit must therefore fold into the key either the face's laid column values themselves (exact, and what the lane reads) or the run's n, the face's phase and its extra lines. The first is the safer statement of "the key holds every input the lane reads": the lane would read columns, so the key holds columns. With either, `tests/patch_memo.rs`'s "mutate each input singly" needs a row mutating a neighbour's rim (which moves n) and asserting a miss.

Next: B (mid-step two-rim cells at tubes 0.01 and 0.005, the outer face), C (a neighbour across a meridian rim), `repeat_columns`' one cell, the sliver cells ×1e3 / +1e6, the wide tilted cylinder's correction round.

