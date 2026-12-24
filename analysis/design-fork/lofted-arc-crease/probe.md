**loft-probe: the agreed form (points interpolated, one wall per arc, u-degree 2n+1) works, with one hard limit: at most 5 distinct weight functions per wall.**

The probes are on `lathe/loft-probe` at `dc965ef8fb`, pushed. There is no PR and nothing is filed.

**Verdicts**
- **P1 does not kill it.** One wall through 200°, 340° and a full 360° finishes and is certified embedded. Refusals come only after the finish.
- **P2 bounds it.** The finish refuses above u-degree 11. B's figure of 18 is `patch_bound`'s limit, which is not the first to bite.
- **P3: 60/170/110° finishes at rest at ε 1e-6, 1e-9 and 1e-12.** Today's form refuses at all three.
- **P4: v spacing explains the gap.** The same kernel skin creases 8.41° at chord-length v (middle section at v = 0.337) and 81.8° at even v.

**What I changed so the probes run (none of it is mergeable)**
- `Pcurve::IsoArc`: above u-degree 2 it uses B's weight-ratio check instead of the "degree 2, double knots, weights 1,w,1" rule. Its angle map is unchanged.
- `loft.rs`: a one-segment full turn is built as one wall closed in u, with a seam edge. This handles one v-slab only.
- `mesh/chords.rs`: `spline_image`'s split-rim rule is bypassed above u-degree 2. Results are given with and without this.
- Not checked: that form 0 (today's skin) matches an untouched kernel. I ran no existing tests. Form 0 does give your census crease of 8.41° and the `MixedDihedral` refusal.

## P1: one wide wall (ε 1e-9, three sections, r = 1, 1.3, 0.9, v-degree 2)

These hold for both B's quartic and the point skin (degree 3 here):

| body | finish, tiers 1-3', embedded | volume minus oracle (pad) | mesh | STEP out / back | box through wall | box across cap rim |
|---|---|---|---|---|---|---|
| two-arc circle | ok | -1e-8 (8e-6) | ok | ok / ok | ok | ok |
| 200° + chord | ok | -1e-8 (6e-6) | ok | ok / ok | refused (a) | ok |
| 340° + chord | ok | 2e-8 (6e-6) | ok | ok / ok | refused (a) | ok |
| 360°, one segment | ok | 6e-8 (8e-6) | ok | ok / **refused (b)** | refused (a) | ok |
| pinned 360° circle, v-degree 1 | finish and tiers ok, **embedded refused (c)** | agrees with today's form to 4e-11 at ε 1e-12 | ok | ok / refused (d) | refused (a) | ok, but volume useless (e) |

- The oracle is a quadrature over the sections' analytic arcs, independent of the kernel's nets.
- The area enclosures contain the oracle, but their pads are wide (about 0.4 to 0.7). Today's form has the same width.
- The circles, the 340° and the pinned body also finish at ε 1e-6 and 1e-12, point skin only.

**The refusals, by type and reader**
- **(a) `VolumeUncomputable / RingOnCurvedFace`**, `topo/src/props.rs` (~6476). No spline face with an inner ring can be measured.
  - *Not an old-form rule; an existing gap that the new form hits more often.* Today's form refuses too when the hole misses every cut (200°, 360°).
  - Today the 340° and pinned bodies pass only because the box straddles a sub-arc cut. **With one wall those two Booleans regress.**
- **(b) STEP read: `NotYetSupported`**, "a curve inside one nurbs two of its faces share, which is no generator". This is the seam of a wall closed in u. The import lane is unbuilt, and it already has a tracker row (`work/importgate/an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses.md`).
- **(c) `Refused(CollapsedChart, side: First)`**, clearance. Today's four-wall form is also refused, as `Uncertified, arm: Departure`.
- **(d) `TierInvalid / UnrecordedContact`** at the pinned vertex, on STEP read. Same in today's form.
- **(e)** After the cap-rim cut on the pinned body, volume reads 1.088 ± 20.7, stop `Floor`. Today's form gives 1.459296 ± 2e-6, and the new body's mesh volume (1.459245) agrees with that. *This one is specific to the wide wall*; I did not find the cause.
- **Mesh of any body whose arc rim a Boolean split: `UnsupportedCurve`**, "an arc-rim pcurve whose turn is not its edge's parameter interval…".
  - *Written for the old form*: it protects C0 creases that the new wall does not have.
  - With the rule bypassed, all six wide-wall bodies retried mesh and pass `check_mesh`.

## P2: u-degree (ε 1e-9)

| u-degree | result |
|---|---|
| 3, 5, 7, 9, 11 | finishes, embedded, mass, mesh, STEP both ways, cap-rim Boolean |
| 13, 17 | **finish refused**: `VolumeUncomputable / QuadratureUnsupported`, "5·max(p,q) above QUOTIENT_MAX_DEGREE" (`geom-brep/src/props/quad/cells.rs:135`) |
| 19 | same refusal; `patch_cells` also answers `DegreeAboveCeiling`, so B's >18 claim is confirmed by running |

- **Real distinct angles, not just raised degree:** 4 angles (degree 9) and 5 angles (degree 11) finish; 6 angles (degree 13) is refused.
- By reading: the limit of 56 is where f64 binomials stop being exact (`geom-core/src/spline/pieces.rs:15`), so it is not a constant to simply raise. Cutting walls instead gives degree 2n, which by the same arithmetic still allows only n = 5.
- *This is "cannot bear it", not an old-form rule.*

Times in ms, concentric circles. Other lanes were loading the machine, so read them as ratios:

| reader | today, deg 2 | 3 | 5 | 7 | 11 |
|---|---|---|---|---|---|
| construct + finish | 719 | 944 | 1635 | 2347 | 3072 |
| embedding | 231 | 215 | 410 | 740 | 1982 |
| mass | 1772 | 2384 | 4368 | 6144 | 12544 |
| mesh 1e-2 | 440 | 634 | 1137 | 1371 | 2328 |
| cap-rim Boolean (separate run) | 5185 | 9398 | 14000 | 25042 | 50886 |
| mass after that Boolean (separate run) | 1704 | 6053 | 8187 | 13046 | 65389 |

Booleans and the mass of their results slow the most. After a Boolean at degree 11, mass stops at `Wall` with a wider pad (3e-4 on the circles).

## P3: 60/170/110°

| form | ε | finish | crease on the seam | volume (oracle for the point skin: 10.213171405) |
|---|---|---|---|---|
| today | all three | refused, `MixedDihedral` | 5.094° | none |
| **point skin, one wall, deg 7** | 1e-6 | ok, embedded | <= 1.6e-4° (my finite-difference floor) | 10.213197 ± 3.3e-3 |
| | 1e-9 | ok, embedded | same | 10.2131715 ± 7.8e-6 |
| | 1e-12 | ok, embedded | same | 10.213171406 ± 7.6e-9 |
| point skin, cuts kept, deg 6 | all three | finishes, but **embedding refused** (`Uncertified`, shared edge, `Departure`) | <= 1e-4° | agrees |
| B's quartic, homogeneous (fallback) | all three | ok, embedded | <= 1.6e-4° | 10.214951 (a different surface) |

- **Distance between bodies, arc wall between sections:** point skin to today's is 0.036 at matching parameters and 0.0076 to the nearest point. Point skin to B's quartic is 0.0060 and 0.0012.
- **Booleans on the degree 7 wall:** cap-rim cut ok. Box through the wall is refused by (a). The quartic refuses that box differently, with `CurvedBooleanUnsupported { kind: Nurbs }`.

## P4: 300/200/340°
- The point skin (one wall, degree 7) finishes and is embedded at all three ε. Volume at 1e-12 is 29.448233803 ± 7e-8, against an oracle of 29.448233786.
- The embedding question takes 46 to 49 s there, against about 0.5 s for the row.
- With cuts kept, it had not got through the run after 90 s at any ε. The last line printed was before the finish.

## Other points for the designers
- **A straight section in a strip that has arcs in others** is not handled: my transform asserts. By reading, a line does add to the common weight's degree, contrary to B's "lines add nothing to n". Not run.
- **Not covered:** a full-turn wall over several v-slabs, and Booleans on the 300/200/340 body.

## Re-run
```
cd ~/.local/share/cad-work/lathe-loft-probe/cad
export CARGO_TARGET_DIR=/home/user/lathe-loft-probe-target
local-scripts/with-build-slot.sh -- cargo build --release -j 3 -p sweep --example loft_probe
P=$CARGO_TARGET_DIR/release/examples/loft_probe     # P <case> <form> [steps]
```
- **Forms:** 0 today, 1 quartic, 2 point skin with one wall, 3 point skin with cuts, 200+d point skin raised to degree d.
- **P1:** `$P circ2|arc200|arc340|full|pin 0|1|2`. The split-rim mesh refusal needs commit `e18ddce952`, from before the bypass.
- **P2:** `$P circ2 203|205|207|211|213|217|219`, `$P row 207|209|211|213|217|219`, `$P rows4|rows5|rows6 2 geo,finish,mass`
- **P3:** `CAD_TOLERANCE_EPS=1e-6|1e-9|1e-12 $P row 0|2|3|1`
- **P4:** `$P row300 0 geo`, then the same with `LOFT_PROBE_EVEN=1`. For the volume: `CAD_TOLERANCE_EPS=1e-12 $P row300 2 finish,mass`

Raw outputs are in `/tmp/claude-0/s/048966761900/scratchpad/loft-probe/`: `p1a.txt`, `p1b.txt`, `p2circ.txt`, `p2row.txt`, `p2edge.txt`, `quiet.txt` (the timing table's first four rows), `p3.txt`, `p3a.txt`, `eps.txt`, `p4.txt`, `split.txt`, `r300.txt`.
