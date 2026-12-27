# Last read of the corner readings, at `61aeba0e82`

**VERDICT: NOT-MERGEABLE-AS-IS.** 1 MAJOR, 1 MINOR, 1 NOTE. The four findings of the last read are cured. The MAJOR is one false certificate of a cell, left by the way a shared edge is named at its joint. Main has it too, and more of it. One condition cures it, and I tried it.

*Ran* is what I ran on this head. *Read* is what I only read.

## The last findings

| finding | now | how I know |
|---|---|---|
| D1 MAJOR: an edge left out (`Perhaps`, `Joint`) while another line's clip drops the face behind it | cured | Ran `rv_perhaps`: the cell across the slot is `Split` at every width from `0.017` to `0`, where the last head certified. Ran `rv_fuzz2`, seeds 1 to 7, same draws: 157,359 asked, 45,341 truly crossing, 0 certified (5 on the last head). |
| D2 MINOR: `ThinLine` lets `vacuous` read a full cell as empty | cured | `ThinLine` is gone. Ran `rv_slot_joint` and `rv_slot`: every cell refuses, none is empty. |
| D3 MINOR: BODY.md's list lacked the clip | cured | Read: the clip has its own line in the table of places, and the claim its own paragraph. |
| D4 NOTE: the `Cover` doors rest on `forward` | cured | Read: the docs in `joint.rs` say so. Ran `rv_short`: nothing certified. |

The first round's random check, `rv_fuzz`, seeds 1 and 2, same draws: 46,511 asked, 8,942 truly crossing, 0 certified (main certifies 34). `rv_strip`, `rv_metres` and `rv_thin` find nothing.

## Breaking `Behind`

**By argument (read).** Take a point of the face in what is cut off, and go straight along the held axis to the line. The point can be taken off every vertex's coordinate, so the way ends the face only at an edge that crosses it.

- *An edge left out or read in part.* `present_chart` lists every line whose edge may reach the cell, `Joint` and `Perhaps` included, and `beyond` asks every edge of the face, not the cell's list. Both ask reach with the ends outward, so an edge truly on the way is asked.
- *A hole, a slit, a slot.* Each ends the way at a line facing the first. It is one of the lines above.
- *A second copy.* `beyond` asks the stored line and three turns of it. The way is under a turn.
- *An edge along the cell's own side.* It cuts nothing, and an open side needs no cover.
- *A curved or slanted edge.* In the cell it is read by its curve, or by `beside_line`, which asks the curve off the line itself. In the gap past the cell its ball is asked, and an edge that is not clear refuses.
- *A singular rim.* It is an end of the chart on the cell's side of the line. Read only: no probe of mine has a pole or an apex.
- *A way that ends inside an end's joint.* **This case is false as written.** See N1 and N2.

**By a new random check (ran).** `rv_holds` asks `present_chart` alone. A face is a random connected union of boxes of an uneven grid, on a cylinder or a torus, some all round, with holes, slots, slits and pinches. Each line and vertex is enclosed at random, exact to `0.3` wide. The cell's list holds every edge that truly reaches it, and others at random. Some edges away from the cell are given their true curve and no chart line. The check compares what the reading keeps with the true face.

- 1,757,110 cells: 334,475 presented, 240,225 read empty. A part of the face is dropped in 23, each time a box no more than `4.1ε` by `5ε`, which is a joint. 600,000 of the draws are at ε `1.37e-12`.
- With each corner's box reaching past its lines, up to `3ε` a side (`RVTALL=1`), 400,000 more draws drop 3 parts, all in a joint. The check did not draw N1, which I found from a dropped strip under N2.
- The check can see a break. With `Behind` always granted, 100,000 draws drop 125 parts that are no joint. With `beyond` finding nothing, 12. With the curved edge in the gap not asked, 1. With only the nearest copy asked, it sees none; the implementer's own row covers that.

**Bodies.** I built no body that shows N1; N1 says why I think the walk does not reach it. I ran these on clean source:

- `a_reflex_corner_on_a_cells_side`: 8 of 8 at the default ε, 8 of 8 at `1.37e-12`.
- The two soundness rows, `random_rods_through_the_tube_never_answer_a_wrong_body` and `every_poked_crowns_crossing_faces_are_never_read_embedded`, default ε, unoptimized build: **no answer**. I stopped the crowns at 59 minutes and the rods at 64, neither having failed.

## New findings

### N1 MAJOR: a shared edge named at its joint clips away a cell's width of the face, and a crossing there is certified

Confidence high. Demonstrated on a cell, by `rv_tall`. Not demonstrated on a body.

The face is the unit square of a cylinder's wall less the quadrant `u < 1/2`, `v < 1/2`. The edge on `v = 1/2` is stored exact. The corner's one box, read by both its edges, is `h` high above `1/2`. The shared edge runs down from the corner on `u = 1/2`, its line enclosed `w` wide. The partner is the plane through the rulings `u = 1/2` and `u = 3/10`, so it crosses the face at `u = 3/10`, a fifth of the wall from the corner.

The cell is `1/10 < u < 1/2`, `v` from `1/2 + 0.6h` to `1/2 + h`. It is full of the face and holds the crossing. It is `Certified`, with the rectangle `u` from `1/2 - w/2` to `1/2`.

How it comes about, in `present_chart`:

1. The shared edge reaches the cell only at its joint, so it goes to `at_a_joint`. The cell's height lies inside the `JointEnd`, and its end at `1/2` lies inside the line's enclosure, so `straddles` is false. The edge becomes a clip.
2. `Behind` asks the lines that face it. The face to the left is bounded by the corner's other edge, which is on the other axis, so it is not asked.
3. That edge's line is further below the cell than the cell is high, so `clips_it` is false and it is no clip. `convex` is asked of clips alone, so the reflex corner is not seen.

So the doc's "the corner is not convex, so it is not presented" does not hold: the other edge need not be a clip. What is dropped is no joint: it is `4ε` high at most, but as wide as the cell.

Certified: 99 of the 500 cells asked at the default ε, with `h` of `0.5ε`, `2ε` and `3.5ε`, and 99 at `1.37e-12`. None at `h = 10ε`, where the end is no joint. **Main certifies 192 of the same 500**, `h = 10ε` among them, so this change narrows the fault and does not add it.

How far it reaches: the crossing it hides lies within `4ε` of the corner's other edge, so one that goes on past the cell is met by the cell above. The walk halves a cell's longer side, and does not cut at a joint box's bound that no line has, so I do not expect it to make a cell this flat inside a joint. I have not proved that it cannot.

**Fix, tried:** name the edge at its joint only where the cell runs past no value of its line on the side off the face. Today `straddles` asks that both sides be past it. For a low side, refuse where `hlo < certified_lo(line)`; for a high one, where `certified_hi(line) < hhi`. Then what the clip drops is inside the enclosure in both directions. With it:

- `rv_tall` certifies 0 of 500;
- the 707 `presentation_rows` pass at the default ε, slow ones included;
- `rv_fuzz` and `rv_fuzz2`, seeds 1 and 2: of 91,711 draws, 44 right single-cell answers go and none come; 0 wrong.

I ran no body with it. The first case of `Behind`'s doc has to be restated with the fix, and `rv_tall`'s cell is the row.

### N2 MINOR: the same case also needs the vertex's two edges to read one box

Confidence high for the reading, low that a body shows it. Demonstrated on made faces only.

If the corner's other edge reads the vertex by a wide box of its own, it is `Perhaps` in the cell: no clip, so no corner is asked. The first edge's own end is narrow, so it covers past the vertex, and its clip drops the face beside the corner.

With each edge's end enclosed apart (`RVLOOSE=1`, seeds 1 and 2, 400,000 draws), 6 of the 123,821 cells read lose a strip of the face. All are thinner than `4ε`. At least one is N1's; one is this, `6e-10` by `1.1e-3`: one edge reads the corner's `v` exactly, the other `0.01` wide. With one box a vertex, no strip was drawn.

- A stored face is safe from this one: `clearance::image_ends` gives both edges the joint's one enclosure.
- Two readers do not have that. A pose reads each end off its own map (`posed_use`), which is `work/embedsmooth/a-poses-uses-read-their-ends-off-the-map-not-the-joints-enclosure.md`. So does the closure joint of a loop that winds.

**Fix:** say in `Behind`'s first case that it rests on the joint's one enclosure, and name the pose there. Add this consequence to that row.

### N3 NOTE: the two soundness rows had not run since `Behind`

BODY.md says so itself. `Behind` is what every clip and every empty cell now stands on, and this program's log holds a landing until those two rows pass. They should run on the head that lands.

## Is anything of main lost?

- Over the four saved record files, 91,711 draws, single cells: main certifies 53 crossings, this head 0. Right answers that main alone gives: 4,749 (4,727 against the last head). That this head alone gives: 1,440.
- Against the last head, 609 right answers go and 206 come. In 130 of the 609 no enclosure is wider than `4ε`. Cut at the enclosures' bounds and then halved up to 14 times, 121 of the 130 certify, all 45 with enclosures up to `1e-12` among them. The other 9 have enclosures `1e-10` to `3e-9` wide. I did not look for a body in them.
- For bodies I only read BODY.md's runs, 15,990 fast rows and 245 slow ones. I know of no body lost beyond its list.

## Are the README's section and BODY.md true of this head?

Read, and all but this. The README says that a shared edge is named past its certain run only where "the cell lies whole inside the end vertex's joint enclosure". N1's cell does not: the code asks it along the edge alone. BODY.md's "nothing is conceded" of what lies behind a line fails there too. The fix makes both true. The closed row's account matches the code. BODY.md's list of restated rows says that the cell between two enclosed lines now refuses, which is the loss measured above.

## Files

`last-probes.patch` holds the probes and the planted changes, against this head: `rv_holds` (`RVLOOSE`, and `RVMUT=1` to `4` for the changes), `rv_tall` (N1), and `rv_walk`, which cuts a refused cell (`RVL` names a file of draws). `RVFIX=1` turns on N1's fix, and `RVDBG=1` prints why a cell refuses. `rv_fuzz`, `rv_fuzz2` and the rest are `probes.rs`, unchanged but for two more numbers on the `RVD` line. The bodies ran on unmodified source.
