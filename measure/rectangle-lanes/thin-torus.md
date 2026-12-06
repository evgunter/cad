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
