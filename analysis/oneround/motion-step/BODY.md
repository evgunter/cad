# oneround: every frame is a rotation by its construction

Item: `work/oneround/a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation.md`. This is the first of two PRs: the arithmetic. The second takes away the doors that build a motion from twelve numbers (row: `no-door-takes-twelve-numbers-as-a-rigid-motion`).

## What changes

- **A product, a turn or a reflection takes one polar step** at a point scalar, `M − ½·M·(MᵀM − I)`. What is stored is off a rotation by the step's own rounding, however many products made it. Where a factor only permutes and signs the axes, the product is exact and stored as computed.
- **A frame squared about an axis divides every column by its length**, the axis too, however it was held.
- **Nothing measures a frame's defect.** The keep/square/poison choice on a product goes, with `exact_gram_within`, `KEPT_GRAM_DEFECT`, `Repair`, `measured_frame`, `quarter_turned_renormalized` and `renormalized`.
- **Every way to store axes is a door of `held::Axes`**, `inverse`, `select_le_zero`, `point_value` and the scalar walk included. Its doc has the one list. The door for an image forms the product itself, so no caller names a factor.
- **The correction moves the number and not the expression.** `Real` gains two posed readings, `nearest_rotation` and `nearest_unit`. Over the reals each is the identity, so a dual's derivative and a `Sym`'s form stay the plain columns', and an enclosure answers its argument. Without this the coincidence tier stopped proving a mate's frame orthonormal.
- **`spun_about` is the image under `rotation_by`.** Its vector form missed the exact case and gave other bits than `carried_by` of the same turn.
- `Reflection` moves to geom-core. topo re-exports it, which avoids an import edit in about forty files.
- **A mate's least turn is not normalized again** (`mate/value.rs`), and the refusal that came with it (`degenerate()` at that place) is gone. The least turn is stepped, so its axes are unit to rounding and there is nothing to decide. No caller could meet that refusal: it asked whether the axis of a turn has a length.
- step-import's two decided frame helpers squared the axis and then called a door that squares it again; they call `from_axis_and_reference`, so their bits are `Frame::new`'s.

## Not in this PR

- `check_rigid` stays, with its charge, until the second PR.
- A saved layout can move by an ulp or two per save and load until then.

## Measured

`f64` stands for the point scalar, `u` for the unit roundoff. The base is `ca18c0256e`.

| What | Before | After |
|---|---|---|
| Stored columns off their rotation, worst of 8,000 draws a mint | | 1.6 u stepped, 2.5 u squared |
| One turn applied 100 times to a point 1 km out | 5.7e-11 m | 8e-12 m over 400 draws, 1.26e-11 m over 8,000, 1.4e-11 m over 200,000 |
| A 600 m brick's edge ends off their vertices after 160 moves | | 1.07e-12 m at most over 15 chains |

**STEP placements**, each built the way the importer builds it, on both trees. Nothing newly refuses.

| What was read | Refused, before and after | Differ in bits | Largest change of an entry |
|---|---|---|---|
| The corpus: 131 files, 1,992 placements | 0, 0 | 131 | 7.1 u |
| 40,000 square pairs, printed to 17 or 15 digits | 0, 0 | 39,255 | 15 u |
| 20,000 pairs printed to 7 digits | 0, 0 | 0 | |
| 30,000 references 1e-2 to 1e-15 off the axis | 0, 0 | 0 | |
| 5,000 references 1e-16 off the axis | 165, 165 | 0 | |
| 5,000 references along the axis | 1,550, 1,550 | 0 | |

**Meshes.** Five digests in three rows are re-pinned (rounded prism, washer, ball less slab and oblique washer in `route_rows.rs`; the hemisphere in `the_one_face_ball.rs`). On eleven bodies dumped from both trees no vertex moves, to the bit; on five of them 4 to 11 triangles take the other diagonal of the same faces. Counts, volumes and the recorded decisions are the same.

**Rows restated.** A moved cylinder's axis against its cap's normal is asked at the band and not by bits. A few rows that asserted a kept bit pattern now assert the nearest rotation.

**Rows added.** Each names in its doc what turns it red:

- a chain of 10,000 products, and every mint, within the bound
- an exact factor keeps the other's bits: composed, carried and spun
- the reading moves the value channel alone at a dual, a form and the recorder
- a turned frame's derivative against the turn's closed form
- a slit body still pairs its slits after a general turn
- an offset keeps the same rows on a turned body
- a chain of turns about the world's own axes, whose entries hold a 0 and a 1 but permute nothing
- a squared frame's `v` has the length of a divided vector, which a raw cross product need not

`composed_frames_hold_their_reading_within_the_floor_at_the_diagonal` (PR 9580) now draws its two frames as a mint stores them. It drew them at the largest defect that the old door admitted, which no stored frame holds.

`route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes` moves to the slow set (0.64 s alone, as before).

**A limit.** Which products are stepped is chosen at the value a symbolic form is built at, and the form does not record it. A form built where a turn's parameter is 0 and read at a second value is the product as computed, so a chain of those can drift. Only the test instrument `sym::revalue` reads a form at a second value.

**Mutants.** Eighteen planted, all caught. Two rows of the table were not caught at first, and each has a new row now.

| Mutant | Caught by |
|---|---|
| the step dropped, doubled, or taken at an enclosure; its cross terms dropped; the third column left unstepped | the mint row, the chains |
| the exact case dropped, or skipped by a spin | `an_exact_factor_keeps_the_other_ones_bits` |
| the exact case taken where any entry is 0 or ±1 | the new chain about the world axes alone; geom's and topo's fast sets pass |
| a held axis, a raw `v` or a reflection stored as given | the mint row; the new row on a divided `v` |
| the reading numbered by the wrong entry, opaque to the form, or its plain value kept by a dual | the reading's own rows (the last survived at first) |
| a dual's derivative dropped at the step | the turned frame's derivative |
| the quarter turn formed as a product; slits never paired | their own rows |
| a cylinder's axis against its rim's normal read by bits | `a_moved_cylinders_axis_is_decided_along_its_caps_normal` |

Not planted: the raw axis squared twice in step-import, whose row holds the bits of `Frame::new`.

## Checked

On the merged head, `8abca20355`:

| Run | Result |
|---|---|
| Fast set, whole workspace, ε 1e-9 | 22,234 of 22,237 |
| The rows on motions, turns, placements and charts at ε 1.37e-12 and at 1e-6 | 1,899 of 1,900 at each |
| Clippy, the doc gate, clippy on the tour and on wild | clean |
| Gates | one red, `sole-bounds`: two stale markers in `admission_family_rows.rs`, a file this PR does not change |

**One red is this PR's.** `probe_the_dimple_lune_through_revolve_across_the_slit_window`, at every ε: a 5 m dimple revolved by exactly a quarter turn, or a half turn, is refused at a cone's ruling that ends on the apex. The turned direction is one unit in the last place shorter than before, and limb 2 then reads the last 1.8e-15 m beside the apex as 23 m. Over 1,084 lunes, 2 refuse on this head and none before. The certificate refuses the same ruling without this PR (`work/pcert/a-nappe-parts-bound-beside-its-apex-is-its-form-over-its-least-lever.md`).

The other two reds fail alike on the merged-in floor, `6c485fdc64`: `the_certifying_filter_moves_the_witness_key_and_the_move_is_goldened` and `a_round_piece_near_the_middle_is_asked_its_carriers_extent`.

Not run yet: the slow sets.
