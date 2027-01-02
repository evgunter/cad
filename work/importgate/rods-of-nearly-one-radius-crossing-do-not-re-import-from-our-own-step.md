---
id: rods-of-nearly-one-radius-crossing-do-not-re-import-from-our-own-step
kind: issue
title: Two rods of nearly one radius crossing do not come back from our own STEP file: the printed curve stands in band off the one import builds
status: closed
opened: 2026-12-26
closed: 2027-01-02
priority: P1
cost: M
---

Found by `importgate/marched-results` (2026-12-26). Rods of radius 0.5 and r
crossing at 90 degrees on one centre, union, subtraction and intersection,
exported and read back in one process:

| r | ε 1e-9 | ε 1e-6 | ε 1.37e-12 |
|---|---|---|---|
| 0.49 | comes back | comes back | not run |
| 0.499 | comes back | refuses, 1.00e-6 to 1.01e-6 m | not run |
| 0.4999 | refuses, 2.5e-9 to 2.6e-9 m | refuses, 6.1e-6 to 6.7e-6 m | subtraction refuses, 4.6e-12 m |

Each refusal is `Refusal::MissInBand` on `Reading::EdgeOnDescription`: "the
file's statements miss each other by at least …, in the band it is read at",
with the advice to re-export the file. The file is ours and sound, so the
refusal is untrue (`[tolerance.recourse]`), and `[tolerance.boundary]`
promises that the file imports.

**It came back before PR 10536** as far as is known: at `4d3ef61c2d1` all
three imported at r = 0.4999 and 1e-9. PR 10536 (`3757c74d123`) replaced a
reading of samples with a certificate over the whole trim, and is a guess at
the commit from its subject; nothing was bisected. If so, what it found was
there before and unseen.

**Likely cause, not traced.** The walls of two nearly equal cylinders are
nearly tangent beside the points where the two sections almost meet. A march
holds its curve near both walls, and where they cross at an angle θ a curve
within ε of both can stand ε/θ to the side. The exported curve and the one
import marches are two such curves.

## Done when

The three results at r = 0.499 and 0.4999 come back at every ε row, held by a
test in `crates/step-import/tests`.

## 2026-12-27: the union is answered (PR 11709)

A printed curve near both walls is read as the edge itself.
`crates/step-import/tests/rods_of_nearly_one_radius_read_back.rs` holds the union
at r = 0.4999 at ε 1e-9 and 1e-6, and at 0.499 at 1e-6. The subtraction and the intersection have not been run
since.

## Closed

The union, both subtractions and the intersection come back at r = 0.499 and 0.4999,
at 90 and 45 degrees and every ε row, as the cells they went out with (measured; the
row below holds 90 degrees). PR 11709 read a
printed curve near both walls as the edge, and that answers the other operations too.
Held by `every_result_of_rods_of_nearly_one_radius_comes_back`
(`crates/step-import/tests/rods_of_nearly_one_radius_read_back.rs`).
