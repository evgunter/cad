# Second review of `oneround/solid-contain-quotients`, at `4ab8f266bc3` (PR 11880)

The change alone: `41a5e69c0b6..4ab8f266bc3` without main's commits, with the merges `651c00d6579` (its spheroid part) and `4ab8f266bc3`. "Main" below is `7be8f2974de`, the main that the head takes in.

## VERDICT: APPROVE-WITH-FIXES

The fix pass does what it says. Of 52,220 points beside thin edges, blades and rings, main reads 1,156 wrong and the head 164. No point that main reads right is read wrong or refused, there or on 24 ordinary bodies (864,000 points). The blade of my first report is cured outright (0 wrong), the box row is green at its three seeds and the three ε, and every plant that gave a wrong answer last time is now red, most of them in a fast row.

What is left wrong is beside a thin ring, and it is the root's place and not the order. It is on main too, worse; the body says so, the code marks it *Not yet*, and it has a P0 row. I do not hold the merge for it. The fixes asked for are small: one stale doc line, and words in the body and a row.

"Kε" is ten ε. Probes are `f64` unless said otherwise.

## Findings

No MAJOR that is new or undisclosed.

### MINOR 1. The thin ring's remainder is wider than its row and the PR body say

`work/oneround/a-lines-root-on-a-thin-ring-is-placed-tens-of-epsilon-off-its-crossing.md`; the body's "How it holds". DEMONSTRATED. Confidence: sure.

The row gives one cavity case, "a ring-shaped cavity with a second 12 ε to 60 ε clear of it", as wrong on main and on this PR alike. Against a flat-sided second cavity that is no longer so: 0 of 400 here, 62 on main at the least ε. Where the second cavity is the ring's own twin, it still is (as I read it, not traced: there both readings of the order rest on a misplaced root, so a false one can be shown):

| ε | R/r about | points | main wrong | head wrong | right on main, wrong here |
|---|---|---|---|---|---|
| least | 300 | 400 | 142 | 49 | 0 |
| least | 1,000 | 400 | 172 | 145 | 0 |
| least | 100 | 400 | 19 | 0 | 0 |
| 1e-9 | 300 | 400 | 110 | 31 | 0 |
| 1e-9 | 1,000 | 400 | 36 | 26 | 0 |
| 1e-9 | 100 | 400 | 19 | 0 | 0 |

```
CAD_TOLERANCE_EPS=1.37e-12 ./all ring 1 400 300 0 0 1
WRONG In: R 1.7583 r 4.701e-3 gap 12.6 eps, .. 299192733.5 eps inside
eps 1.37e-12 R/r ~300 mode 0: 400 read, wrong 49, refused 0
```

So the point can be 0.4 mm deep in the cavity and not only within tens of ε of the ring. The body says that the place is "off by tens of ε", and not that points far from the surface read wrong for it. The plain ring alone is as it was: 95 of 600 at the least ε, 69 at 1e-9, on both.

### MINOR 2. A doc line of the removed decision now heads its successor

`crates/topo/src/solid_contain.rs:305-308`. BY-INSPECTION. Confidence: sure. `RayTorusIncidence` is gone and its doc line stayed, so `RayTorusTurn` reads "Which way a ray crosses a torus. Which side of a torus a ray is on where its distance off the tube turns." The first sentence is false of it. This is the enum that names the decisions in a refusal.

### NOTE 1. The box row was made green partly by what it asks

`crates/topo/src/solid_contain/waiting_rows/on_demand_against_first_rows.rs`, `one_way`, `read_members`. Executed. Confidence: sure. An aimed ray whose count sums to nothing was `Ok(None)` and is now a refusal, `"nothing said"`; `read_members` passes over a box that refuses. A box that ends so, with nothing left open, while its members read a side is thus no longer compared. That is right of the reader (an aimed ray that says nothing is set aside, a schedule ray reads the side at infinity), and the row now also asks complements, which the old one did not. I added a print for just the case that is passed over: 0 in the three named seeds at the least ε, nor in four fresh seeds at the least ε and 1e-9. So nothing is hidden today, but the body does not say that the row changed what it compares, and a box that loses an order on an aimed ray would not turn it red.

### NOTE 2. A third plant is green

Executed. An edge ordered by its second face's run alone, a met edge and a waiting one both, is green on all 44 rows that I ran, at the least ε and at 1e-9. The body names the met edge. Of a waiting end it says that leaving out both faces, or the second, goes red, which I confirm; leaving out the first does not.

## The claims

1. **Cured or answered: stands.**
   - *MAJOR 1* (the box row): cured, executed (claim 6), with NOTE 1.
   - *MAJOR 2* (the lever): cured, executed. The advances and the lever are gone. All the blade lines read 0 wrong at the least ε and 1e-9; main 859 and 8.
   - *MAJOR 3* (the torus's root): not cured, and the body, the code and a P0 row say so. MINOR 1 is on how they say it.
   - *MINOR 1* and *2* (plants that stay green; no fast row): cured, executed, below.
   - *MINOR 3* (poses): cured, read. The exact row draws any two of seven kinds, two shallow ones among them, up to a kilometre along, and the blade is on the schedule's fourth ray.
   - *MINOR 4* (the reach's family): answered in the body by a chord argument and a script that is not in the tree. The argument reads right to me. Read only.
   - *NOTE 1* (the reach takes the root to lie on its carrier): goes with the P0 row. Read only.
2. **No false order: stands for planes, walls, elliptic walls, spheres, spheroids and cones; falsified for a thin torus** (MINOR 1, disclosed in kind). The argument's one premise is that a root lies on its own carrier to well under the band. I checked it with 60-digit arithmetic for the five curved doors but the torus, radii of 1 mm to 100 m met up to 900 m along, bodies out to 300 m: 29,896 roots at the least ε and 1e-9, the worst 0.18 ε off. No row of the unit draws radii under 0.1 m; the premise holds there. Over an interval: 45,000 points as boxes, 1e-3 to 1e3 ε either way, by ten bodies read at `Interval`, and about 124,000 `f64` members of the boxes that answered: none read a side other than its box, at the three ε. Only the point was a box there, not the body; the body's own numbers as boxes are held by the unit's rows. Where one side has no carrier (a vertex, an edge's passage), the one reading stands by itself; read only.
3. **Sum or refusal: stands**, executed. Thin wedges: 0 wrong of 28,244 blade points and of the two-faced edges, refusals the same as main's, point for point. A ring whose tube the ray touches within 0.1 ε to 1e4 ε, as a body and as a cavity: 0 wrong and 0 refused of 15,983. Met edges and waiting ends: the ordinary bodies and the boxes, where half of the rays are aimed at a vertex or an edge. By reading, a cluster with a crossing whose side is not read ends the ray, and two faces that do not meet are still held apart by `pair_as`.
4. **Nothing that main answers rightly is lost: stands**, executed. 24 bodies (blocks, drums, domes, bores, a slot, a stadium, a spheroid, a loft) in eight poses, at the origin and out to 300 m, three ε: 864,000 points, every one the same on both (In, Out, On or refused). Boxes: 45,000, the same. Thin edges, blades and rings: 52,220, no answer lost, 992 put right, 164 wrong on both. I did not measure the time a query takes: the two ran under other builds' load. The rings at 1e4 to 1e5 R/r, where the body says that 46 of 874 are refused, I did not draw.
5. **The rows go red: stands**, executed, for what the body lists. The table is below. *Neither named mutant hides a wrong answer that I could find.* With the torus's count check out, and with an edge ordered by either face alone, every one of 71,808 points on ordinary bodies, about 12,000 in and beside rings and a blade, 30,000 as boxes (edges only) and 8,991 beside touched tubes reads as on the head. The count check can only refuse, so keeping it costs no right answer, and without it a mismatched list would be paired by place. Using both faces is the stricter reading too. Both are right to stay.
6. **The box row: stands**, executed. Green at `0x7715046babee10e1`, `0x22` and `0x55` at 1.37e-12, 1e-9 and 1e-6, and at four fresh seeds at the least ε and 1e-9.

| plant, at the least ε | rows red | a fast one among them |
|---|---|---|
| one reading trusted: off the later / off the earlier | 3 / 3 | yes / yes |
| the larger taken for the smaller (also 1e-9) | 4 | yes |
| the climb turned: plane, sphere, spheroid, elliptic wall | several each | yes |
| a round wall (also 1e-9) / a torus (also 1e-9) | 4 / 3 | yes / yes |
| a cone | 1 | **no** |
| the stretch's ends left open (also 1e-9) | 2 | yes |
| the advances back: two planes, mixed, two curved (curved also 1e-9) | 7, 3, 2 | yes |
| a waiting place's faces left out | 1 | yes |
| an edge by its first face alone (also 1e-9) | 1 | yes |
| an edge by its second face alone (also 1e-9) | 0 | no |
| the torus's count check out | 0 | no |

The body's "the fast row sees nearly all" is fair: the cone's climb is the one that only a slow row sees.

**The last merge** (`4ab8f266bc3`): read. Main's face ball and `RootOffFace` are kept whole beside the removal of `sense` and of the torus's incidence decision, and nothing in the code still names what was removed (MINOR 2 is the one leftover). **The elliptic wall's and the spheroid's stretch and bend**: read; the exact row draws both kinds, and their climbs turned go red.

## Style

Questions exercised: Q1 to Q8. Of the first report's items, 2, 3, 7 and 11 are met by the redesign. Item 1 below matters most.

1. **The premise of the order is still prose about another module** (Q2). `along.rs`, module doc: "What makes `δ` a rounding is the door that places the root on its carrier, whatever the sine". It is true for the five doors that I measured and false for the sixth, and no row states it: one that held each door's root to its own carrier would have shown the torus. The class: an argument whose one premise is a neighbour's accuracy. **sure**
2. **`carrier_roots`' match both returns and pushes** (Q1, Q7). `crates/topo/src/solid_contain.rs`, `carrier_roots`. Five arms answer a `Vec<Crossing>` for the loop below to push; the cone's and the spline's push by themselves and answer `Vec::new()`, which elsewhere in the same match means "missed" or "no crossing here". **sure**
3. **The exact row still wires planes and cones by hand** (Q1, Q3). `along_rows.rs`, `Carrier::crossings`, `Carrier::climbs`. The walls, spheres and the torus now go through the production `Crossing::pair` and `TorusRay`, which is better than before. A plane's climb and a cone's are read by the test's own gradient, so a wrong sign given by the walk itself does not reach this row. **likely**
4. **`Past { most, least }` is built for both and read for one at each call** (Q7). `along.rs`, `before`. Better than the bare pair. Each caller throws half away. **unsure**
5. **The row's fault kinds are strings** (Q7). `on_demand_against_first_rows.rs`, `text`, `one_way`: `"nothing said"` is added as a kind beside the real faults, and NOTE 1 follows from its being an `Err`. **likely**
6. **`first_count_as`'s proof has outgrown the loop** (Q8). `crates/topo/src/ray_walk.rs`. As in the first report. **likely**
7. **Numbers with no register** (Q6). The body's 126,000 poses and 158,000 points come from scripts outside the tree, and the first is what answers MINOR 4. **likely**

## Rubric

- **Idiom and structure: 4.** One rule in place of two, with fewer parts: the lever, the charge and a decision are gone. The mixed match keeps it from more.
- **Tests: 4.** Seven kinds against exact arithmetic, a fast row that catches nearly every plant, boxes held to their members. The premise of the argument has no row.
- **Docs honesty: 4.** Limits, green mutants and unrun sets are all named. MINOR 1, MINOR 2 and NOTE 1 are the exceptions.

## What was executed, and what was only read

**Executed**
- Point by point, main and head on one draw: 52,220 points (46 lines: blades, rings, shells, two-faced edges; least ε and 1e-9), 864,000 on ordinary bodies (three ε), 45,000 boxes (three ε), 3,899 in a ring beside its twin, and 8,991 beside a touched tube. On the head alone, 6,992 more of the last, 5,993 of them out to 300 m.
- My two rows of the first report: the blade 0 of 298 wrong; the ring 120 of 480, as before, at both ε.
- 29,896 roots of five doors, at the least ε and 1e-9, against 60-digit arithmetic.
- 62 rows at the least ε with no plant, green; then 44 rows (the order, the wedge, the blocks, the torus, the box rows, the curved edges) under 16 plants at the least ε, the 62 under 2 more, and 8 at 1e-9. The build drops the `#[test]` mark from other files of `topo`, to fit in memory.
- The box row: 9 runs at the named seeds, 8 at fresh ones.

**Only read**: the reach's bend and its family, the sum's argument, the docs and tracker edits, the last merge, the body. **Not run**: the slow sets of topo, geom-brep and sweep as wholes, clippy, the gates, any Boolean of my own on this head, the rings at 1e4 to 1e5 R/r, the plants at 1e-6.
