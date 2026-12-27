# Work counted in operations: eight more facts

Follows `REPORT.md`, on the same scratch branch and the same main (`02e2b622d81`). Facts and not a design.

**The count** is interval operations plus two a margin; at about 24 ns an operation, 40 million are a second. It leaves out plain `f64` work, symbolic operations and allocations. All runs are counting builds, one thread, ε 1e-9, so no times come from them. **Warm** is each suite's slow tests one after another in one process; **cold** empties every store at each outermost question, or at each outermost operation.

## 1. A hit charged once in a scope

**How nested entries were kept apart.** An entry's computation is framed: what it does itself is its *own work*, and each entry that it reads, held or not, is noted and not added. So what an entry records does not depend on what it found warm. Two rules follow, both counted in the same runs.
- **One number**: an entry holds its own work and the whole number of each entry it read, each once. The scope's first read of the entry charges that. An entry that two others hold is then charged twice.
- **List**: an entry holds its own work and which entries it read. A read charges each that the scope has not been charged for.

Joined: 245,361 questions of `geom-brep`'s lib, 202,647 of `sweep`, and `sweep`'s 73,650 operations. The table is over those of 40,000 and more.

| | question, `geom-brep` | question, `sweep` | operation, `sweep` |
|---|---|---|---|
| how many | 9,048 | 11,073 | 5,187 |
| **the same warm and cold**, by each rule | all | all | all |
| today, cold over warm: p99, most | 83,000; 14 million | 24; 624,000 | 2.6; 147 |
| every hit charged, over cold: p50, p99, most, sum | 1, 1.38, 145, 1.03 | 1, 7.8, 34, 2.52 | 1, 3.3, 28, 2.59 |
| once, one number | 1, 1.007, 1.76, 1.000 | 1, 1.004, 1.39, 1.002 | 1, 1.075, 1.39, 1.002 |
| once, list | 1, 1, 1, 1 | 1, 1, 1, 1 | 1, 1, 1, 1 |

- **The list is the cold count to the last operation.** One number leaves the double charging that the table shows.
- **`a_lofted_kiss_cut_across_…`**, its heaviest question, in millions: cold 1,056.6; every hit 29,918; one number 1,061.8; list 1,056.6. The same in either scope.
- **What is an entry**: a key of a certification memo; one reading held on one curve or surface, a clone's being another; a pair of degrees (point 2). An entry keeps its identity when its store drops it.
- **Not measured**: what the list costs in space and time.

## 2. The questions that still moved

**`bern_weights`, `geom-core/src/spline/compose.rs:629`**: the Bernstein weights of a product by its pair of degrees (a, b), kept for the life of the process and shared by its threads. The first to ask for a pair pays (a+1)(b+1) products and as many quotients: 8 operations for (1, 1), 32 for (3, 3), 98 for (6, 6), at most 6,498 for (56, 56). A second table of bounded size, `large_weights`, holds the pairs past 56. With both framed as a store, no question and no operation moves.

It is not the symbolic layer. That layer's table of gcds is by thread too, but its work is in none of these counts, so these runs say nothing of it.

## 3. Work by operation

An operation is a public door of `topo` or `sweep` that no other holds (`doors.py` lists them). Counts are warm; by the list they are 0 to 3% higher in all. The last three rows are over operations of a million and more.

| | tour | `sweep` | corpus | loft turned 0.6, factor 2 |
|---|---|---|---|---|
| operations | 163,170 | 73,650 | 6,482 | 2 |
| work in all | 40.0 billion | 23.9 billion | 0.33 billion | 13.1 billion |
| first readings of volumes | 41% | 3.9% | 3.2% | 14% |
| refining volumes | 39% | 2.2% | 7.9% | 0% |
| other questions | 15% | 77% | 0.1% | 43% |
| under no question | 4.5% | 17% | 89% | 43% |
| an operation: p50, p90, p99 | 72; 466; 54,000 | 2,950; 15,000; 5.05 million | 322; 30,600; 858,000 | |
| the dearest | 13.4 billion | 1.05 billion | 15.9 million | 13.1 billion |
| of a million and more: how many, share of the work | 181, 99% | 1,961, 96% | 60, 74% | 1, 100% |
| outermost questions in one: p50, p90, most | 54; 93; 251,165 | 1; 64; 27,506 | 75; 148; 183 | 3,018 |
| its dearest question's share: p10, p50, p90 | 5%, 69%, 99.6% | 0.7%, 99.5%, 99.9% | 1.6%, 4.9%, 21% | 14% |

**The twenty dearest**, of all four, in millions (`raw/ops*.txt` has twenty for each). R is the share of first readings, F of refining, Q the outermost questions, D the dearest one's share.

| work | operation | body | R | F | Q | D |
|---|---|---|---|---|---|---|
| 13,400 | `mass_properties` | tour, `projectbox` | 18% | 82% | 2 | 82% |
| 13,100 | `shell` | the loft turned 0.6 | 14% | 0% | 3,018 | 14% |
| 3,520 | `mass_properties` | tour, `budfillet` | 2% | 98% | 2 | 98% |
| 2,630; 1,300 | `nary_placed` | tour, `teapot` | 23%; 15% | 0% | 45,527; 8,059 | 8%; 15% |
| 2,430 | `sweep_body` | tour, `projectbox` | 97% | 0% | 10 | 97% |
| 2,360 | `finish` | tour, `projectbox` | 100% | 0% | 10 | 100% |
| 2,090 | `union` | tour, `budfillet` | 2% | 5% | 26,256 | 17% |
| 1,050 | `embedded` | `sweep`, `a_lofted_kiss_cut_across_…` | 0% | 0% | 1 | 100% |
| 697 | `union` | tour, `klein` | 22% | 0% | 251,165 | 22% |
| 663; 656 | `union`, `subtract` | tour, `tiltedcut` | 23%; 24% | 0% | 251,165; 198,309 | 23%; 12% |
| 407 | `measure` | tour, `budfillet` | 0% | 100% | 1 | 100% |
| 350 | `subtract` | `sweep`, `a_round_loft_cut_at_its_walls_knot_…` | 7% | 0% | 2,193 | 7% |
| 338 to 341, six | `sweep_body`, `split`, `finish` | tour, `projectbox`, `impeller6` | 98 to 99% | 0% | 10 to 14 | 97 to 99% |

## 4. Work by question that a user would name

In millions, over the four suites above and `geom-brep`'s lib and `tests/all`. The dearest that answered, then the dearest refused by a cap.

| question | answered: how many, p99, most | the dearest answered | refused by a cap: how many, most | the dearest refused, and its cap |
|---|---|---|---|---|
| a section of two surfaces | 39,199; 21; 285 | `the_germ_rows_two_donuts` 285; tour `budfillet` 208; `a_carried_loop_winds_as_its_claim_…` 202 | 8; 308 | 308 and 248, the march's 20,000 steps, stalled; 213 and 206, `REGULARITY_CELLS` 200,000; 18, `EXIT_PIECES` 4,096 |
| one wall's offset fit | 365; 192; 804 | `a_retry_on_the_reached_cap_alone_gets_the_never_finite_fit` 804; `a_real_seed_over_the_cap_…` 533; the loft turned 0.6 192 | 31; 623 | all by `OFFSET_FIT_MAX_SAMPLES` (2,304): `a_bound_found_then_lost_…` 623; two refused before the first round, 452 each; the vase 335 |
| a body's volume, `mass_properties` or `measure` | 932; 95; 13,400 | tour `projectbox` 13,400, `budfillet` 3,520, `tiltedcut` 219 | 0 | |
| a body's embedding, the search | 2,256; 135; 1,050 | `a_lofted_kiss_cut_across_…` 1,050; `the_bracket_a_hair_short_…` 317; `the_rounded_octagon_…` 260 | 14; 143 | 143, `part_to_face` (`RUN_CUTS`, 4,096); 82, `max_cell_pairs` 65,536; 42, `WITHIN` 4,096 |
| a validity check, whole | 11,205; 2.4; 5,560 | the loft turned 0.6 5,560; `a_moved_curved_fitted_cap_…` 267; tour `teapot` 229 | 0 | |

- **Refused without a cap**: the dearest section is 1,090 (`a_node_the_reading_cannot_account_for_…`, a tangent tube), over any that a cap refused; an offset fit that stalls 235; an embedding 136; a validity check 3.3.
- **"Refused by a cap"** means that the refusal's text names one, or that one ran out inside. Some of these tests ask with a larger factor, or a smaller cap, of their own.
- The volume read inside a validity check, a Boolean or a sweep is in those rows and not in the volume's.

## 5. One body, cut into faces several ways

The volume in millions of operations, at the suites' pinned resolution and at a thousandth of it (`cuts.py`, `raw/cuts.txt`). The spline bodies are lofts of circles in 2, 4, 8 and 16 arcs; one in 2 arcs already has 4 walls. Nothing held before changes these.

| body, walls | first reading | refining, pinned | refining, a thousandth |
|---|---|---|---|
| straight spline walls: 4 (2 arcs), 4, 8, 16 | 2.37, 2.41, 4.72, 9.34 | 14.3, 14.5, 13.0, 12.3 | 155, 155, 98, 108 |
| bulging spline walls: the same | 6.81, 6.81, 13.4, 26.6 | 45.1, 45.2, 59.8, 71.9 | 597, 597, 640, 396 |

- **The first reading goes with the number of walls**: 3.9 times for four times the walls. **Refining does not**: 0.66 to 1.6 times.
- **In all, 4 walls to 16**: 1.28 and 1.90 times pinned, 0.75 and 0.70 at a thousandth.
- **Cylinder**, 1, 2, 4, 8, 16 walls: 117, 183, 323, 603, 1,163 operations, at either resolution. **Torus**, 2, 4, 8, 16: 307, 16,430, 34,078, 68,842, nearly all first reading. No torus with one wall was built.

## 6. The dearest operations and questions, side by side

Seven operations are of 1.5 billion and more (36 s at 24 ns). The dearest question's share of each, as a user names it, then the dearest outermost one: `mass_properties` of `projectbox` 100%, 82%, and of `budfillet` 100%, 98%; the loft's `shell` 43%, 14%; `teapot`'s `nary_placed` 8.7%, 7.7%; `projectbox`'s `sweep_body` 97%, 97%, and its `finish` 100%, 99.9%; `budfillet`'s `union` 9.9%, 17% (`dear.py`, `raw/dear.txt`).

**The dearest operation that builds a body**, the loft's `shell` at 13.1 billion, over the dearest question that answers: 0.97 against a volume (`projectbox`, 13.4), 2.3 against a validity check (5.6), 12 against an embedding (1.05). At the outermost and innermost levels alike it is 1.2 against a volume's refining (11.1), and 37 against the dearest that is no volume (`ssi/exhaust.rs:920`, 0.36).

**What the two dearest volumes refine**, all of it on polynomial spline faces, by the older counting run (`raw/` holds no log of it):
- `projectbox`, 6 faces, 11.1 billion in 5 rounds: its four faces of 579 control points and 4 edges, all four in every round. The rounds take 5, 7, 15, 22 and 50% of it (0.58, 0.79, 1.65, 2.49 and 5.59 billion).
- `budfillet`, 9 faces, 3.45 billion in 7 steps: two trimmed spline faces of 75 control points and 7 edges take 99.6% of it, one torus face the rest. The last step refines one of the two alone and takes 1.89 billion, 55%.

## 7. Searching over reading

**Where I drew the line** (`reading.py`). *Reading* is four things: volumes' first readings; `volume.rederive`, each face read once more at the end; the structural checks (`structural_via`) whole; and a counter's work before its first charge, where no other question holds it (a found curve's first hull, an image's first build). *Searching* is given two ways, since much work is in neither: **wide** is all the rest, **narrow** only what is left of the outermost questions.
- The re-read lies inside a volume's refining today, so it is taken out of that.
- The structural checks hold some searches of their own: 2.0% of the work in `sweep`, 12% of the loft's.
- Work in neither, 2.9 to 42% of the whole, is arithmetic under no question: marching, fitting, the sweeps' own building.

Operations that answer, of a million and more:

| | tour | `sweep` | corpus | loft turned 0.6 |
|---|---|---|---|---|
| that build or check a body | 165 | 797 | 60 | 1 |
| wide over reading: p10, p50, p90, p99, most | 0.0004, 0.003, 0.94, 7.2, 589 | 0, 0.39, 3.0, 16, 28 | 0.36, 0.69, 0.99, 5.3, 6.3 | 1.14 |
| narrow over reading | 0, 0.0001, 0.005, 6.1, 553 | 0, 0, 0.18, 2.1, 3.2 | 0, 0, 0.0004, 0.01, 0.014 | 0.59 |
| summed: wide, narrow | 0.47, 0.41 | 0.72, 0.19 | 0.74, 0.0002 | 1.14, 0.59 |
| narrow over 1 | 4.2% of them | 3.8% | none | |

- **Left out of the table**: a volume's measurement and an embedding, which are questions themselves. `mass_properties` reaches 776 and `projectbox`'s is 4.7; an embedding holds no reading as I drew it, so its ratio has no value.
- **Where reading is near nothing**: hardly anywhere, in planar models neither, as the checks and the re-read are always there. It is under 1% of the work in 1 operation of the 165, 5 of the 797 and none of the 60. The one is the tour's furthest, a `union` in `budfillet`: 8 faces, reading 0.5 million, 306 million in all.
- **By faces, these suites do not say.** Their dear operations are on bodies of few faces: narrow searching falls as faces rise.

**A plate drilled** (`plates.py`, `raw/plates.txt`), in millions. The searching is narrow; "neither" is what is left.

| holes | drilled as | faces | in all | first readings | faces again | checks | neither | searching | outermost questions |
|---|---|---|---|---|---|---|---|---|---|
| 25, 100, 400, 600 round | one | 56 to 1,206 | 5.9, 76, 1,150, 2,580 | 0.04, 0.5, 8.4, 19 | 3.7, 52, 805, 1,810 | 1.0, 14, 211, 472 | 24, 15, 13, 12% of reading | 0.0001 to 0.002 | 100, 400, 1,600, 2,400 |
| the same | one a hole | the same | 5.1, 74, 1,150, 2,570 | 0.03, 0.5, 8.3, 19 | 3.4, 51, 800, 1,800 | 0.9, 13, 209, 470 | 19, 14, 13, 12% | 0.0001 to 0.001 | 50, 200, 800, 1,200 |
| 25, 100, 400, 600 square | one | 106 to 2,406 | 2.4, 27, 394, 875 | 0 | 0.4, 6, 91, 203 | 1.1, 15, 229, 512 | 54, 30, 23, 22% | 0.0001 to 0.003 | 100, 400, 1,600, 2,400 |

- **Reading grows as the square of the faces**, 15 to 16 times for 4 times the holes, as every step reads the whole body again. **Searching grows with the holes**, some 4 operations a hole, and is nothing beside it.
- **As one operation or as many, the work is the same.** **The memory is not, and it is the kernel's**: on plain main at `63f2a17db78`, no recorder and nothing else running, 100, 400 and 600 round holes take 0.44, 5.80 and 12.83 GB at the most as one, and 0.07, 0.14 and 0.19 GB one a hole (`platemem/`, `raw/plate-memory.txt`). At 600, 12.5 GB of it is the bodies of the fold's steps before the last (`NaryRun::steps`), filed as `work/scalar/an-n-ary-operation-holds-every-fold-steps-whole-body-until-it-ends.md`.
- **The dearest outermost question** is always the last step's `volume.refine`, 4.3% of the work at 25 round holes and 0.23% at 600, as one operation. One a hole, it is 68 to 70% of its own operation. Under no question: 37, 31, 30, 29% of the work for round holes, 81, 78, 77, 77% for square ones; most of the structural checks are there.
- **No embedding check runs** in these cuts, so there is no first pass over the pairs of faces to split off.
- If the faces read again were called searching, it would be 3.7 times the reading for round holes and 0.4 for square ones, at 600.

## 8. The same entry, by object or by content

The certification memos and the degree table know an entry by its content, and the readings held on curves and surfaces by the object, a clone being another. **In the case that I built it makes no difference**: a drum of spline walls built twice, bit for bit alike, and both cut by a brick in one scope, counts 194,051,072 by the list, exactly as the one drum cut twice does. So it is in a validity check of two drums, two twisted lofts and two balls. This went through the kernel's doors and not through the evaluator, and no undo was made.

## What is not sure

- **The loft, the tour, the corpus and `geom-brep`'s `tests/all` ran warm only**, so point 1 was not checked on them.
- **Failures**: `geom-brep`'s and `sweep`'s known ones, two that want a process of their own or pin a count that emptied stores change (`REPORT.md`), and none else.
- **An earlier build of this recorder told stores apart by an address that is not stable**, so one store was seen as several. A test caught it; every number here is from the build after that.
