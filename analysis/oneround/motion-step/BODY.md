# oneround: every frame is a rotation by its construction

Item: `work/oneround/a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation.md`. This is the first of two PRs: the arithmetic. The second takes away the doors that build a motion from twelve numbers (row: `no-door-takes-twelve-numbers-as-a-rigid-motion`).

## What changes

- **A product, a turn or a reflection takes one polar step** at a point scalar, `M − ½·M·(MᵀM − I)`. What is stored is off a rotation by the step's own rounding, however many products made it. Where a factor only permutes and signs the axes, the product is exact and stored as computed.
- **A frame squared about an axis divides every column by its length**, the axis too, however it was held.
- **Nothing measures a frame's defect.** The keep/square/poison choice on a product goes, with `exact_gram_within`, `KEPT_GRAM_DEFECT`, `Repair`, `measured_frame`, `quarter_turned_renormalized` and `renormalized`.
- **Every way to store axes is a door of `held::Axes`**, `inverse`, `select_le_zero`, `point_value` and the scalar walk included.
- **The correction moves the number and not the expression.** `Real` gains two posed readings, `nearest_rotation` and `nearest_unit`. Over the reals each is the identity, so a dual's derivative and a `Sym`'s form stay the plain columns', and an enclosure answers its argument. Without this the coincidence tier stopped proving a mate's frame orthonormal.
- **`spun_about` is the image under `rotation_by`.** Its vector form missed the exact case and gave other bits than `carried_by` of the same turn.
- `Reflection` moves to geom-core. topo re-exports it, which avoids an import edit in about forty files.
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

**Meshes.** Four digest rows are re-pinned (rounded prism, washer, ball less slab and oblique washer in `route_rows.rs`; the hemisphere in `the_one_face_ball.rs`). On eleven bodies dumped from both trees no vertex moves, to the bit; on five of them 4 to 11 triangles take the other diagonal of the same faces. Counts, volumes and the recorded decisions are the same.

**Rows restated.** A moved cylinder's axis against its cap's normal is asked at the band and not by bits. A few rows that asserted a kept bit pattern now assert the nearest rotation.

**Rows added.** Each names in its doc what turns it red:

- a chain of 10,000 products, and every mint, within the bound
- an exact factor keeps the other's bits: composed, carried and spun
- the reading moves the value channel alone at a dual, a form and the recorder
- a turned frame's derivative against the turn's closed form
- a slit body still pairs its slits after a general turn
- an offset keeps the same rows on a turned body

**Mutants.** Fifteen planted, all caught: the step dropped, doubled, or taken at an enclosure; its cross terms dropped; the exact case dropped; a held axis or a raw `v` stored; a reflection stored raw; the reading numbered by the wrong entry, or opaque to the form; a dual keeping the plain value (this one survived at first, and has a row now); a dual's derivative dropped at the step; a spin that skips the exact case; the quarter turn formed as a product; slits never paired. Not planted: the raw axis squared twice in step-import, whose row holds the bits of `Frame::new`.

## Checked

On this head, `1e9eded12`: the pins, the mutants of the last two rows and `work.py lint`. The whole workspace at the default ε ran on the same code, before edits to comments, the README and the tracker: 21,893 of 21,893 (seed random, slow set excluded). The gates ran on the same tree as the head: green but for the three below.

On `2f09bac7c`, or the tree just before it, which differs in `spun_about`, two rows and docs:

| ε | This branch, whole workspace | Base |
|---|---|---|
| 1.37e-12 (`.config/least-eps`) | 11 fail: 3 mesh pins since re-pinned, a brick row since restated, and 7 below | topo and sweep: the same 4; profile: the same 3 |
| 1e-6 | 4 fail: the 3 pins, and `near_tangent_pierce_poses::the_edge_and_twin_witnesses_build` | sweep: the same one |

The seven at the least ε: in sweep `a_turned_sliver_validates_and_measures_its_own_volume`, `a_teardrops_rim_fillets_whole_at_interval`, `a_section_ends_own_rounding_is_a_kernel_limitation` and `a_lemon_is_in_the_box_where_its_points_are`; in profile the three `a_thin_loop_is_read_by_its_gaps` rows.

Still running on this head: rustdoc, clippy, tour and wild, both ε rows again, and the slow set (sweep on `probe.yml`, run 51479117521).

## For the reviewer

- Red on the base too, and not touched here: the gates `bracket-mid-by-hand`, `cover-kind-match` and `reader-door-catches`.
- An ellipse and its quarter turn in a generic frame are still two curves, because a conic derives the second direction its frame stores. Filed as `a-conic-derives-the-second-direction-its-frame-stores`.
- `spun_about` by matrix encloses about as tightly as the vector form did: 0.76 to 1.06 of its width on average, 1.42 at worst with a boxed angle.
- Two new rows join the slow set, for their cost: `an_offset_keeps_the_same_rows_on_a_turned_body` and `a_brick_moved_many_times_keeps_its_lines_unit_and_on_their_vertices`.
