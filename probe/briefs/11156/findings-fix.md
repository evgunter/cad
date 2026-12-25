# 11156 fix pass at 3540e9595c, with 11167 at 3877f5d207: APPROVE-WITH-FIXES

The code is fine on my findings, and no solid differs anywhere I looked. The fixes are to the body's counts and one missing row. On my seeds **the join's order still makes 14 ordinary documents refuse that main builds**, by the two readings you know and one that has no row. Under your ruling these are rows and not a blocker, but the body's "five" is too few, and bored tubes come out worse than main.

## 1. My findings
- **MAJOR 1: met.** `slow_set.py --expr` parses, "gate ok" is green. Both PRs are drafts, and at both heads the finished check runs are only "change filter", "merge ref" and "gate ok" (a probe job was still running on 11167). So no hosted suite is behind either head yet.
- **MAJOR 2: met by your ruling**, with row, README note and doc.
- **MAJOR 3: met.** `wedge/95` and `wedge/1252` build main's bodies, written either way.
- **MINOR 4, 5, 6, 7: met.** 7 by reading only: no spline wall builds the case, as the body says.
- **Style S1 to S4, S7: met. S5** (`tied` as two flags, the tie asked again later) and **S6** (`aimed_at` counts edges in step with `run_loop_arcs`) are neither changed nor answered. Neither blocks.

## 2. Main against 11167's head, own seeds, whole chains, about 85,700 operations

| family | operations | main builds, refused here | main refuses, built here |
|---|---|---|---|
| wedge 5000 to 7000 | 35,980 | 0 | 18 (12 documents) |
| chain, grid, comb, nest, bores, from 5000 | 20,049 | 0 | 0 |
| `wlong`: 5 to 7 wedges, each from its own corner, then the slab | 25,617 | **11 (8 documents)** | 42 (39) |
| `bored`: bored prism against a ball or cylinder | 2,800 | **18 (6 documents)** | 6 (1) |

The row's own documents build here in 100 operations that main refuses.

- **`RingHomingAmbiguous`**: `wlong` 755, 1570; `bored` 8, 43, 107, 307, 317, 383, all three operations each. Over `bored` this refusal goes from 6 on main to 18, against the author's 1 lost and 27 gained on theirs. So for tubes the balance depends on the draw.
- **`LoopTurn`, two edges `Together`**: `wlong` 461, 818, 1449, 1682, 1979. Over `wlong` it rises from 7 to 19, while `RingHoming` falls from 27 to 6.
- **NEW READING, no row: `wlong/1400`, slab ∪ lump**, `ClassificationInvariant`, "a fate cut's end lies in no corner of the dropped face" (`Limit::NoCorner`). 13 of 30 drawn orders of that union build main's body and the other 17 refuse. Wedges as a, b, q₁, q₂, x, first corner:
  - 90, 135, 0.75006, 0.44353, 1.25 to 2, 1
  - 90, 180, 0.50419, 0.37724, 1.75 to 2, 2
  - 0, 45, 0.31487, 0.61504, 0.5 to 1.75, 2
  - 315, 0, 0.66249, 0.81678, 1.75 to 2.875, 2
  - 45, 135, 0.26272, 0.51828, 1.375 to 2.5, 1
- `pegs/151` and `pegs/566` still refuse, as expected. New peg seeds were not run.

**No other solid.** 254 `bored` and 39 `seamtube` operations differ in their faces. Every one that I could compare agrees in volume to 1e-15 and in the number of vertices, edges, solids and rings.

**`pegs/246`, opened: the same solid.** Intersection 0.05448625918395986 on both trees. Main keeps the seam piece above the bore, the head the one under it, and the sphere's outline is split where the kept piece meets it. It is MAJOR 2's class.

**NOTE, main's own fault, not this PR's: which operand faces a face `holds` follows the order too.** Same faces, other `holdings`, in three documents. Main is wrong and the head right in all three:
- `chain/5377` step 7: main names an operand face that the result face does not touch.
- `wlong/1405` (∩) and `wlong/2119` (∖): main leaves out one that covers 34% and 37% of the result face.
`holdings.rs` says that these do not depend on member order. Nothing shows the head safe on other documents. It wants a row.

## 3. Mutants, one run at 11167's head
- Dead hook: all three order rows red.
- `anytie`: red in two unit rows (`a_run_past_the_end_of_its_chord_…`, `a_walls_run_past_a_vertex_…`).
- `nokeep`: red in `a_ring_order_takes_a_held_half_…`.
- No mutant: `boolean::join::` 95 pass, the three rows pass.

## Fixes asked
1. The body's table and "The five that main builds and this refuses": add these counts, `bored` above all.
2. A row for `wlong/1400`, and `bored/8` or `/43` added to the ring row, since they are plain tubes: unit ball, h = 0.2, z 0.3 under its centre, x from -2 to 2.
3. A row for the `holdings` fault.
4. The hosted counts on the head that merges.

Read only: 11167's `fate.rs`, which is the other reviewer's. Everything is on `review/join-order` at 405ff28b82; the README there lists families and seeds.
