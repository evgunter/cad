**A square plate with two triangular holes that each touch its side at one corner builds.** It refused `EdgeInFace`, in some ways of writing it in every order. So did a block with two grooves from below, trimmed to the height of their tips.

Closes `an-edge-in-a-face-is-parted-or-refused-by-the-order-of-the-joins-segments` (P0, was P1) and `a-block-with-two-grooves-trimmed-to-their-apexes-refuses-shared` (P1, PARTING).

## Who meets it

Anyone whose cut leaves **two edges in one face**: two holes that reach one side of a plate, two grooves that reach one top. The square is `[0, 4]²`, 1 high, and the holes are (1, 0), (1.5, 1), (0.5, 1) and (2.5, 0), (3, 1), (2, 1). On main at 2679730657, over the three corners that the holes' sketches can start at and the two orders of the holes in one tool:

| written as | refused, of the 12 turns of the join's list |
|---|---|
| the square less the tool | 3 or 9 |
| the square met with a wider plate less the tool | 0 to 9 |
| the wider plate less the tool, met with the square | **all 12** with one order of the holes, 0 with the other |

Here none refuses, over 96 such cuts, holes of two and three corners on the side and one with an arc among them.

## What was wrong

Where both faces of an edge go into the material of a face that it lies in, the result needs two edges there, and `slit::part_riders` parts it.

**A record named the wrong half of a face** (`Shared`). The first parting divides the face, and one half keeps its key: the order of the join decides which. The second edge's record still named the key. Where that was the half without the edge, both halves were handed over, the one by the record and the other because it holds the edge, and that mix had no branch.

**A boundary edge had a record of its own** (`Unplaced`). An edge's end can rest inside an edge of the face's boundary, which is divided there first. That boundary edge can lie in another face itself, and the division placed only the records of vertices resting on it.

## What changes

In `crates/topo/src/boolean/slit.rs`:

- **The records are carried over each parting as it is made** (`over_parting`), before the next edge is read. One pass did it at the end for all partings at once, and is gone.
- **One function reads a divided cell's records on its pieces** (`read_on_pieces`): a face's after a parting, and a boundary edge's after an end is rested on it. It is the carry that the pass at the end used.
- **"Wholly in one face, partly in another" is a kernel defect now** (`EdgeInFaceGap::MaterialOverlaps`). The material behind the two faces would overlap along the edge, which no result holds. The site says why.
- **`EdgeInFaceGap::Recorded` is gone.** A record naming a divided face is read on the halves, whatever its other cell, and one that cannot be placed refuses `CarryRefused`.

## What was checked

**Main against this branch**, the same operands on both sides, `f64`, default ε, on main at 2679730657:

| family | operations | main refuses, builds here | main builds, refuses here |
|---|---|---|---|
| `holes` | 32,188 | 36 | 0 |
| `tilt` | 28,815 | 6 | 0 |
| `corners` | 19,715 | 1 | 0 |
| `arcplug`, `inset`, `bored`, `seamtube`, `tubes`, `wedge`, `wlong`, `chain` | 33,467 | 0 | 0 |
| grooved bars, `steps` (on main at fda858234c) | 1,473 | 601 | 0 |

- No body that both build differs. `corners` 5056 is counted for its first refused step alone: its plate builds here and not on main, so its later steps are of other operands.
- **18 refusals come further and refuse at something else.** 17 say `LineWedges`. For ten of those main says the same in another turn of the join, or the other way round. I checked the other seven against the geometry: four faces and two pieces of material meet on the refused line in the right answer itself, which is the open question of `a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges`. One, `holes` 5225's `b ∖ a`, says `ResultInvalid`, a corner of a pinched face crossed. Main says that of `a ∖ b` of the same pair, and does not come so far here. It is not traced, and is noted in the row filed below.

**Over a box.** The two holes, with one length moving, ±1e-6 to ±1e-3:

- **Against its members**: the two holes met with the square, 120 cases. Where the box certifies, 78 of them, its whole record of decisions, some 28,000, is that of the build at its middle, and the cells and every contact record are those of its members at four places. No certificate is wrong. It stays open where a hole leaves the side inside the box, and in part where a hole's far corner moves.
- **Driven as documents**: the two holes, cut one after the other, in 96 ways (which length moves, how the sketches start, the order of the holes and of the operands). Main builds 48 at the nominal and certifies 39 whole. Here all 96 build and 78 certify whole. The other 18 are those where one hole's far corner moves, and main stays open on the same share of what it builds.

**Rows** (`crates/sweep/tests/an_edges_record_follows_a_parted_face.rs`), nine, all red on main at fda858234c: the two holes, either way round; the same in every turn of every step's join; the two grooves, from every first corner; the review's four pairs of plates and `corners` 171's plate in every turn; `tilt` 1067 and 5158 in every turn. Volumes are by hand or add up. The first takes 0.12 s alone and `corners` 171's 0.18 s. The others are in the slow set, 0.22 s to 13 s.

**Suites**

- Hosted, topo, sweep and editor-core, fast, default ε, with main merged at fda858234c: 14,439 of 14,439 (run 52081521496, on 26eb723e9c; the head adds one row and tracker text). At the least ε before that merge: 14,412 of 14,412.
- All scripts of `scripts/gates`, clippy on topo and on sweep's tests, topo's docs, `work.py lint`.
- The rows beside it that part edges (`an_edge_running_past…`, `a_tube_ending…`, `wedge_end…`, `review_4831…`, `verbs_shell`) pass but for `p10_the_sliver_family`, which fails on main in the same words.

## Filed

- `a-plate-less-a-lump-that-shares-its-corners-refuses-as-a-kernel-defect` (P1): what `corners` 5056 comes to behind this refusal. Main refuses the same operands in the same words where it builds the plate.
- `a-grooved-bar-trimmed-to-its-grooves-apexes-refuses-unplaced` (P1, PARTING): 46 of the grooved bars, the same on main.
- The slit tip's row is retitled to its cause: `tip_wraps` reads only the sum of a ring's half-turns.

---
_Generated by [Claude Code](https://claude.ai/code)_
