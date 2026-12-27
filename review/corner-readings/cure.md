# The answer to N1: a last read, on the change alone

Head `19a9f62f4629581a2b26e3cd538681c62d61bbf4`, read as `git diff c97e00794a 19a9f62f46`.

**Verdict: NOT MERGEABLE AS IS.** N1 is cured. The new `vacuous` brings a fault of its own (C1): where two readings of one vertex are apart, by one rounding or more, it reads a whole cell full of the face as empty, and the pair is certified. The last head refused those cells. A one-line condition cures it at almost no cost.

## Findings

### C1 MAJOR (demonstrated on a face made by hand; its premise measured on built bodies): `vacuous` drops a whole cell where a closing joint is read twice

`vacuous` (`crates/topo/src/injective.rs:8995`) now claims the whole cell from any stretch of an edge that certainly runs beside it, however short. That is true where every reading of a vertex holds the vertex. At the joint that closes a loop round a period each use reads only its own image's end (`Lift::joint_reading`, `crates/topo/src/pcurves/lift.rs:562`), and the two readings may be apart. The certain stretch may then be the gap between them.

**The case** (`rv_close`). A cylinder's wall runs all the way round, with a notch in its top: bottom `v = 1/2`, from `u = a` to `u = b`. The top loop closes at the notch's corner `(b, 1/2)`. There the edge up `u = b` reads its end `d` below `1/2`. Every other joint is exact. The cell is left of the notch and under its bottom's line: `u` from `a - 0.5` to `a`, `v` from `0.49` to `0.5`. It is full of the face.

- The edge `u = b` runs "certainly" beside the cell over the top `d` of it, with the cell off its face side.
- The edge that faces it, `u = a`, ends at exactly `1/2`, so it reaches none of the cell and `beyond` leaves it out.
- The cell is read empty.

The cell's edges are the ones `Local::of` lists off the real ball, and its sides are on the two lines, where the walk cuts. A plane through the shared vertex `(a, 1/2)` that crosses the face inside the cell is `Certified`.

| `d` | this head: empty and certified, of 50 cells | `c97e00794a`, same cells |
|---|---|---|
| 0 | 0 | 0 |
| 1.2e-16, 1e-14, 1e-12, ε/2, 2ε, 4ε | 24 at each | 0 at each |

So it is this change's. The old rule asked the edges to cover the cell's side, and a sliver did not.

**Built bodies hold the premise.** I notched `seamless_drum` at its rim, one to three times, in five poses (`rv_notched_drums`). At `f64`, 25 of the 150 top loops read their closing joint apart in `v`, by `5.6e-17` to `3.3e-16`, with both signs. At `Interval` none of the 96 bodies asked did. The fault needs the sign that runs into the cell.

**What I did not show**: a wrong verdict on a body. All 150 of those `f64` bodies read `Embedded`, which is right, and no cell of theirs was read empty by a sliver.

**A posed sphere** reads each edge's end off its own map too, so it has the same exposure (by inspection).

**A cure I tried** (`RVMUT=30`): ask that the certain stretch be longer than `4ε`, the most two readings of a vertex may part by. `rv_close` then certifies nothing wrong. It costs 5 of 17,150 right single-cell answers. My patch measures the stretch in the chart, which is metres only on this cylinder; a real one has to measure it in metres. The other cure is one enclosure at the closing joint and in a pose.

### C2 MINOR: the pose row and `Behind`'s doc no longer say what happens

- **The row's example does not reproduce here.** It says that a strip was dropped where one box is exact and one `0.01` wide. Both boxes held the vertex. On this head 600,000 such draws (`RVLOOSE`) drop no strip. Putting back the old one-axis cover alone (`RVMUT=15`) brings the strips back, so that part of N2 was N1's cause, and is cured.
- **What is left is readings that do not hold one place.** With each end moved by up to `2ε` (`RVPART`, 450,000 draws), strips under `4ε` high and as long as the cell are dropped, by clips and by empty cells. `Behind`'s sentence about readings that "may part by `4ε`" is the true one.
- **The consequence is larger than either says.** One of those draws is a whole cell, `0.57` by `0.02`, which is C1. "Where two lines cut one corner off a cell" is not the only place: `vacuous` rests on the premise too, and its own doc does not name it.

### C3 NOTE: the README's sentence on what a joint concedes leaves out the corner that stands for a vertex

`crates/geom-core/README.md:468` says that a joint concedes "nothing that runs past it along either" axis. `CornerAt::of_lines` names a vertex for a cell of any length by a joint's box, and what it concedes is a depth of ε off the partner's plane, not a place. The two faces may then cross far outside the box: in one draw at `0.33ε` deep and `0.31` from the vertex, on a radius of 1. The code's doc says this; the README should too. The rest of the section says what the code does, save that "every value of the line is at or past the cell's far side" is not enough for an empty cell: `vacuous` also asks that nothing facing the line stand between.

### C4 NOTE: the author's search cannot draw C1

`presented_face_rows` gives each corner one box for both its edges, and its faces do not wind the turn. That is why 60,000 faces a seed show nothing. A row with `rv_close`'s face would.

## The five questions

1. **Is N1 cured? Yes.** My case: 0 of 500 cells certified, at the default ε and at `1.37e-12` (99 before). `rv_holds`: 600,000 draws plain (100,000 of them at `1.37e-12`), 400,000 with tall boxes and 600,000 loose, no part of a face dropped outside a joint. I tried other routes through `gives_up` with `rv_name`: 750,000 draws of tall corner boxes against planes through the shared edge's line and a second one, 284,999 cells asked, 44,856 with a true crossing outside every joint, 0 of them certified. With `gives_up` asked on one axis only, the same search finds 3 and my case 144, so both can see the fault.
2. **Is an empty cell claimed only where it is true of every value? Yes, where each vertex's readings hold one place. No at a closing joint or in a pose** (C1). I looked at the other places that reach it, by reading: a cell with an edge that is no chart line never gets there, since it is refused or read by `chart_without`, whose empty answer is turned into a refusal; and a joint that may span the cell counts as inside it.
3. **Is `of_lines`'s ground true? Yes.** The rectangle only moves outward, so it drops nothing. Against leaning planes through the vertex (`rv_corner`, 1,200,000 draws, one seed of four at `1.37e-12`; a joint's box named the corner of about 57,000 rectangles that run past it), no certified cell outside the joint's box held the face more than ε deep on both sides. Nothing was misnamed. The claim that asking it of the whole cell costs seven of eight rows is read, not run.
4. **Do the two texts say N2 truly? Not quite** (C2).
5. **Does the README say what the code does? Yes, but for C3.**

## What ran

- Topo's test binary, with probes, at this head and at `c97e00794a`; sweep's `all` at this head.
- `rv_fuzz` and `rv_fuzz2`, seeds 1 and 2, the last round's draws: 91,711 asked, 21,965 truly crossing, 0 certified. Against the last head 303 right single-cell answers are lost and 11 gained.
- `rv_perhaps`, `rv_short`, `rv_thin`, `rv_slot`, `rv_slot_joint`: nothing wrong certified.
- `a_reflex_corner_on_a_cells_side`: 8 of 8 at the default ε and at `1.37e-12`.
- `injective::presentation_rows`, less the slow row, with my probes in the tree: 712 of 712, and the same with the cure for C1. `presented_face_rows` at `1.37e-12`: 4 of 4.
- Not run: the slow row over 60,000 faces, and the two soundness rows of the last round's N3.

`cure-probes.patch` holds the probes, against this head. `RVMUT` plants a fault: 11 `gives_up` on one axis, 12 no certain stretch, 13 a spanning joint not counted, 14 `past_corner` either way, 15 the old cover, 16 the shared edge's cut not asked, 17 `of_lines` with no joint, 30 the cure for C1. My searches see 11, 12, 13 and 15. They do not see 14, 16 or 17: 16 is also guarded by the cover, and I have no case that needs 14 or 17.
