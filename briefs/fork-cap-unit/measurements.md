# Work counted in operations: five more facts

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

## What is not sure

- **The loft, the tour, the corpus and `geom-brep`'s `tests/all` ran warm only**, so point 1 was not checked on them.
- **Failures**: `geom-brep`'s and `sweep`'s known ones, two that want a process of their own or pin a count that emptied stores change (`REPORT.md`), and none else.
- **An earlier build of this recorder told stores apart by an address that is not stable**, so one store was seen as several. A test caught it; every number here is from the build after that.

## Added 2026-12-27 09:45Z, from the same logs

**The seven operations over 1.5 billion** (36 s), and the share of the dearest question in each, by what a user would name, then by outermost search or first reading:

| operation | billions | named | outermost |
|---|---|---|---|
| `mass_properties`, `projectbox` | 13.4 | 100%, itself the volume | 82%, refining |
| `shell`, the loft at factor 2 | 13.1 | 43%, the validity check | 14%, a first reading |
| `mass_properties`, `budfillet` | 3.5 | 100% | 98%, refining |
| `nary_placed`, `teapot` | 2.6 | 8.7%, validity | 7.7%, a first reading |
| `sweep_body`, `projectbox` | 2.4 | 97%, validity | 97%, a first reading |
| `finish`, `projectbox` | 2.4 | 100%, validity | 99.9%, a first reading |
| `union`, `budfillet` | 2.1 | 9.9%, a section | 17%, `exhaust.rs:920` |

**The dearest operation that builds a body** (the loft's `shell`, 13.1 billion, at factor 2; in the tour `teapot`'s 2.6) **over the dearest question that answers**: a validity check of 5.6 billion, 2.3 times; an embedding of 1.05, 12 times; the dearest innermost question but volumes, 0.36, 37 times. The dearest question of all is `projectbox`'s volume, which is an operation too.

**"The same entry"** is told by content in the certification memos and the degree table, and by object for the readings held on curves and surfaces, where a clone is another object. So two equal surfaces built apart are paid for twice there today.

**Being measured**: searching over reading by operation and by number of faces, and the plates of 25 to 600 holes.

## Added 2026-12-27, 11:25Z, after round 3

`stepcost/REPORT-2.md`, points 6 to 8, at `1322d72591` on `scalar/what-a-step-costs`. No
designer saw it, and it moves nothing in the agreed rule.

- **Searching over reading** in operations of a million units and more: at the median
  0.003 (tour) and 0.39 (`sweep`), at the most 589 and 28. So no steady relation.
- **A plate of 600 round holes** counts 2.6 billion units, nearly all of it reading, which
  the rule does not limit. Its searching is under 0.003 million, over 2,400 questions.
  Reading grows as the square of the faces.
- **Two equal bodies built apart** count what one body used twice does, through the
  kernel's doors. The evaluator and an undo were not tried.
