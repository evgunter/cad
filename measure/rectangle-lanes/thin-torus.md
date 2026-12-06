# The thin torus's fold read (follow-up 3, addendum)

Body: `review_m2_pr6_errors`'s `extreme_torus` (R 10, r 0.05, a full revolve of a two-arc circle). It has two half-tube torus faces, 3v1 and 4v1. All figures are measured on a debug build at branch head. The probe is `review_m2_pr6_errors::at_rest_probe_extreme_torus`, an ignored test.

Validity: tiers 1, 2 and 3 are all ok, so the body is valid at rest. Its builder is the public `revolve`.

Reads:
- **Read (a)** is the shipped fold read: the outward normal at the triangle's flat centroid (`implicit_outward_normal`, `trimmed.rs` emit).
- **Read (b)** is the outward normal at the surface image of the triangle's chart centroid.
- The dump is `CAD_MEASURE_FOLD_DUMP=1`. The switch that makes (b) the read is `CAD_MEASURE_FOLD_READ=chart`.

## 1. Chart lane, first build (face 4v1): read folded against the foot leaving the triangle's v span

| δ | triangles | folded (a) | folded (b) | flat centroid's foot outside the triangle's own v span | folded (a) and foot outside | folded (a), foot inside |
|---|---|---|---|---|---|---|
| 3 | 64 | 64 | 0 | 64 | 64 | 0 |
| 1.4 | 72 | 72 | 0 | 72 | 72 | 0 |
| 0.7 | 104 | 104 | 0 | 104 | 104 | 0 |
| 0.35 | 144 | 144 | 0 | 144 | 144 | 0 |
| 0.18 | 8 † | 8 | 0 | 8 | 8 | 0 |

- Every triangle read (a) calls folded has its foot outside its own v span.
- The converse does not hold. On face 3v1, half of all triangles have the foot outside the span and none reads folded. On 4v1 at δ 0.09, all 8 have the foot outside the span and none reads folded.
- So "read folded" implies "the foot left the patch", but the two are not equal.
- † At 0.18 the emits of the two faces interleave on the worker threads, so this row's first-build split is partial. The curved lane's figures in table 2 are whole.

## 2. Curved lane's triangles of the same faces, read (a) against read (b)

| δ | face 4v1 triangles | read inward (a) | read inward (b) | face 3v1 inward (a) / (b) |
|---|---|---|---|---|
| 3 | 64 | 64 | 0 | 0 / 0 |
| 1.4 | 72 | 72 | 0 | 0 / 0 |
| 0.7 | 104 | 104 | 0 | 0 / 0 |
| 0.35 | 144 | 144 | 0 | 0 / 0 |
| 0.18 | 200 | 100 | 0 | 0 / 0 |
| 0.09 | 280 | 0 | 0 | 0 / 0 |

No curved-lane triangle reads inward under (b).

## 3. Chart lane with read (b): triangles against the curved lane

| δ | curved (4v1) | chart, read (a) | chart, read (b) |
|---|---|---|---|
| 3 | 64 | FoldedTriangle | 64 |
| 1.4 | 72 | FoldedTriangle | 72 |
| 0.7 | 104 | 642 | 104 |
| 0.35 | 144 | 1092 | 144 |
| 0.18 | 200 | 492 | 200 |
| 0.09 | 280 | 280 | 280 |

Face 3v1 is equal on all three at every δ.

## 4. The join

`join.rs` `held` makes the same read: `outward(validate::centroid(tri))`. On this body the curved lane's meshes pass with all of face 4v1's triangles reading inward under it. So `held` either did not read them (no split here) or did not refuse them. Not measured which.

# Follow-up 3, probes 1, 2 and 4 (measured, debug build)

1. **Tiers.**
   - The extreme torus: tiers 1–3 ok (above).
   - The short cone band, `turned` (a `revolve` of the profile, R 200, h 5e-5, half-angle 1°): tiers 1–3 ok and the finish ok. Valid at rest. On the chart lane's lattice arm it refuses `SphereTrimShape { DevelopedMerge }` at δ 10 and δ 1. On main and on the walk arm it meshes, with 72 and 220 triangles.
   - The same band with its seam split at 0.5 and placed: tier 3 and the finish refuse `JoinableVertexAtRest { 8v3 }`. It meshes on both lanes (74 and 222 triangles).
2. **`quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale`** calls no `tessellate`. It is `topo::intersect` plus `finished` plus `transform_rigid`. It aborts on allocation under `ulimit -v 6000000` at the default ε with no switch at all: the shadow runs m2 and m5 abort at 60 s. It passes at 1e-6 and 1e-12 under the same cap, and passes with no cap. So the abort belongs to the cap, not to the lattice of any face. The earlier reading, "a rectangle's lattice", is retracted. No `LATTICE-DUMP` over 1e5 nodes fires, and `tessellate` is never entered.
4. **`join::tests::every_lane_reads_the_pieces_of_its_split`** (the torus face, δ 0.02).
   - Both lanes have the same boundary: 100 points.
   - Both lanes have the same lattice: 96 interior points. Curved: nu 49, nv 3. Chart: 49 columns, 2 rows.
   - No correction or fold points on either.
   - The join splits 4 sides of the chart-lane patch against 2 of the curved lane's (`JOIN-SPLIT` dump). That is 2 more points and the 4 more triangles.
