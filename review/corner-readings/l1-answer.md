# Corner readings: the answer to L1

Head `19a9f62f4629581a2b26e3cd538681c62d61bbf4`. Read: `git diff c97e00794a 19a9f62f46`, and what it calls. Compared where useful with main at `5963d20800`, the main side of the head's last merge.

## VERDICT: APPROVE

L1 is cured, and I found no second route to it. 0 MAJOR, 0 MINOR, 3 NOTES, none of which needs to hold the change.

## The four questions

### 1. Is L1 cured?

**Yes. DEMONSTRATED.**

- **My own case.** `zz_behind_far` puts the short edge above the cell, at nine widths from 1ε to 0.3. The two cells that read `Vacuous` and were certified against a plane through the face now read `Local` and split. So do the two other cells I drew at each width, or they read as a rectangle that holds the face, and split.
- **My random faces.** `zz_superset` looks for any part of a face left out of what presents its cell. It ignores a loss within 6ε of a corner. The same draws as last round, and new ones:

| seed | faces | ε | what is drawn | rectangles read, empty and presented | lost, last round | lost, now |
|---|---|---|---|---|---|---|
| 2 | 600,000 | 1e-9 | any width | 2,038,772 | 10 | **0** |
| 4 | 300,000 | 1.37e-12 | any width | 936,052 | 4 | **0** |
| 3 | 300,000 | 1e-9 | none wider than a joint | 1,663,408 | 2, stopped half way | **0** |
| 5 | 300,000 | 1e-9 | no end wider than its lines | 1,281,601 | 0 | **0** |
| 31 | 300,000 | 1e-9 | any width, some edges shared | 931,820 | new | **0** |
| 32 | 300,000 | 1e-9 | none wider than a joint, some edges shared | 1,528,413 | new | **0** |

- **Another route through the door.** `JointEnd::gives_up` is asked in three places, and I read each for a rectangle smaller than what is really given up.
  - `Cover::edge` hands it the end's whole range along the line and all that the clip cut off across it (`cut_off`, from the rectangle before any clip to the one after). That is the part dropped, and no less.
  - The shared edge past its certain run hands it the cell's run along the edge, clipped on the other axis, and what the edge's line cuts off.
  - The empty-cell question hands it the whole rectangle.
  - A range of no width passes. Only `on_edges` hands one in, and it asks about a side and not an area.
  - On a periodic axis the copy is chosen on each axis apart, and a cell is under a turn wide, so the two copies are of one box.

  The runs with some edges shared (`ZNEAR=1`) go through the second place. None lost anything.

### 2. Is an empty cell claimed only where it is true of every value?

**Yes, as far as I can show. DEMONSTRATED by the runs above, and the ground by reading.** `vacuous` has one caller, `present_chart`, and is reached only with `inside` false. What an edge listed at the cell can be there:

| the edge | what happens |
|---|---|
| no line of the chart, not certified, or no image | refused before `vacuous` |
| certainly runs into the cell | `inside`: not reached |
| may run in inside an end wider than a joint | `inside`: not reached |
| may run in inside a joint that spans the cell's run | `inside`, unless the whole rectangle is in that joint's box |
| may run in inside a joint that spans part of the run | goes on |
| every value at or past the cell's far side | never enters the cell |

The fifth row is the one to doubt: an edge that enters and ends in the cell. Its vertex is then in the cell, and so is that vertex's other edge. That edge either runs out through the cell, and is one of the rows that stop it, or leaves within the same box. What is left is a corner of the cell inside one joint's box, which is conceded. Two joints that cover the run between them, with the edge's certain run empty, are caught by the edges at their far ends, which run across.

Edges on the other axis go through the same loop, so the ground is asked on both axes. An unlisted edge is clear of the cell's ball by the walk's own decision. A curved edge takes the other presentation, or makes `beyond` refuse. An edge skipped as a seam or as null bounds nothing.

One thing is weaker than the words. `reach_into` answers `Certain` for a rectangle of no width, whatever the edge does. A cell inside a face with no width along `u` reads empty (`zz_no_width`), even with no edge listed, so it is `sheets` that says it first; main does the same. The walk makes no such cell, and a rectangle clipped to no width holds only the face's rim. No finding.

### 3. Is the ground of `CornerAt::of_lines` true?

**Yes. DEMONSTRATED for what I drew.** Both halves of it:

- **None of the face is dropped.** The sides only move outward (`move_side` to the far bounds), so the rectangle holds the cell.
- **Only the corner is conceded.** But the concession reaches further than the sentence sounds. `zz_long_corner` draws a reflex corner whose two lines are each enclosed no wider than a joint, a long cell inside the enclosure on one axis or both, and a plane that shares the vertex alone. The planes are near to the ruling's own plane, near to the parallel's, or leaning at random. At three ε, 30,000 draws each:

| ε | cells where the two cross | certified, head | with the crossing past 10ε | the same on main | past 10ε, main |
|---|---|---|---|---|---|
| 1e-9 | 4,308 | 1,819 | 230 | 48 | 0 |
| 1e-6 | 4,381 | 1,826 | 247 | 43 | 0 |
| 1.37e-12 | 4,394 | 1,843 | 256 | not run | not run |

So a long cell is certified with the crossing as far as 0.2 from the vertex, all of the cell's length, and main certified none of those. **This is not a wrong answer about the body**, for two reasons that I tested:

- **It is what exact lines already get.** I read each draw again with the two lines exact at the rectangle's corner, and the same stored vertex and plane. Every far crossing certified inside an enclosure is certified there too, 733 of 733, on the head; the exact reading is the same on main.
- **The next cell refuses.** Such a crossing stays inside a strip no wider than 4ε, along which the separator is zero only by the band. If the two faces really cross there, the first face goes on past the strip, and the cell on that side cannot be parted by any plane through the vertex. `zz_tiled` cuts the whole neighbourhood of the vertex as the walk cuts it (`corner_cut`, `line_cut`, then halves). 13,621 drawn at three ε: 4,272 have a crossing past 10ε that is inside both faces by 10ε, and **none of those has every cell certified**. The control: 6,369 of the others have.

I have no body where it drops or misnames something.

### 4. Does the README's enclosure section say what the code does?

**Yes for L2 and for the shared edge. Two sentences say less, or more, than the code: A2 and A3 below.**

## L1 to L3

- **L1, MAJOR: cured.** Above. DEMONSTRATED.
- **L2, NOTE: cured.** The exception for a cell inside one line's enclosure is gone from the README, and the module's docs ask for the joint's box. BY-INSPECTION.
- **L3, NOTE: cured.** The body and the docs of `past_corner`, `run_on` and `vacuous` now say which edges run on, and `vacuous` no longer uses the run-on. BY-INSPECTION.

## New findings

### A1. NOTE (sure, DEMONSTRATED). What `of_lines` concedes is not in its words

"What is conceded is that its corner stands for the vertex" (`crates/topo/src/injective/joint.rs`, `CornerAt::of_lines`) is true. It does not say what that allows: in the one cell, a crossing at any distance from the vertex along the strip, as long as the separator's value is within ε at the corner. The table under question 3 is that. A reader who takes the cell's certificate alone as "they meet at most at the vertex" is wrong. It is the neighbouring cell that makes it so for the pair. The docs name the exact case as the precedent, which is right.

### A2. NOTE (sure, BY-INSPECTION). The README has no words for that corner, and one sentence that denies it

"A joint concedes what lies inside its vertex's enclosure along both axes of the chart, and nothing that runs past it along either" (`crates/geom-core/README.md`, "A cell at a vertex"). A cell inside a line's enclosure on one axis and long on the other is named by its vertex, on the ground that the two lines' box is a joint's. That is the exception this change chose to keep, and the page that states the rule does not have it.

### A3. NOTE (sure, BY-INSPECTION). The README's empty cell asks less than the code

"The cell holds none of the face where every value of the line is at or past the cell's far side, away from the face" (same page, "A boundary line against a cell's side"). Of the line alone that is false on any face that is not convex, past the edge's end. The code asks two things more: an edge of the line certainly beside some of the cell, and no line facing it between. L1 was a fault of just this kind, so the page should have them.

## What I ran

One machine, 4 cores, `cargo test` with no optimization changed. All probes are in `probes/` on this branch.

- **Faces against what presents their cells:** `zz_superset`, the table under question 1.
- **My older cases:** `zz_behind`, `zz_behind_far`, `zz_open2` (0 of 348 certified at each width) and `zz_corner` (nothing certified past a joint's width).
- **The long corner:** `zz_long_corner` on the head and on main, and `zz_tiled`, both new, in `long_corner_inside_a_joint.rs`. The planes and the first face are of one family (a cylinder's chart against a plane), so this says nothing of other surfaces.
- **Random departures:** `zz_fuzz`, last round's draws. Seeds 11 (250,000) and 21 (200,000) at 1e-9, 12 (250,000) at 1e-6, 13 and 24 (200,000 each) at 1.37e-12. 1,856 crossings far from what is shared, **0 certified**. Seeds 22 and 23 were not run again.
- **The bodies:** the 510 of `bodies.rs`, at three ε. None that was embedded last round is lost, and none is gained. Splits are the same or fewer: 5,569 to 5,429 on the notched bends and sectors at `Interval`, 9,070 to 7,647 at the least ε, over the 44 that both rounds read.
- **Four bodies are new, and refused.** `bend 2.1 notched at half its turn` at `Interval` and ε 1.37e-12 did not build last round. It builds now, by something in the merges, and all four of its poses are refused (`Departure`). **This change is not the cause:** `c97e00794a` builds and refuses the same four. Its sibling `bend 1`, refused last round too, is refused on main as well where I read it. I stopped main before it reached `bend 2.1`. At 1e-9 and 1e-6 all of them are embedded.
- **The unit's rows:** `presentation_rows` without the slow random row, 712 passed and 0 failed at 1e-9 and at 1.37e-12.

**Only read:** the body's tables and the unit's changed rows; I ran the rows, and did not mutate the code to see each go red. **Not run:** the unit's slow rows, the workspace's tests, and the author's random check at other seeds than its own.

A constructor my probes used, `UnitVec3::checked`, went from main; they use `UnitVec3::along` now.

## This round's cost

Time: about 2 h 05 min, nearly all of it builds and runs. Tokens: not measurable from here.
