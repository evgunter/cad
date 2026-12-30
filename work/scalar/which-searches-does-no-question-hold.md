---
id: which-searches-does-no-question-hold
kind: unit
title: Every search runs inside a question: the work that no question holds today is traced, and each loop of questions is placed
status: closed
opened: 2026-12-28
priority: P1
cost: M
closed: 2026-12-28
pr: 11996
---

`docs/DESIGN.md` `[failure]` puts one cap on each question, and says that a loop which asks
questions, and whose length the input does not fix, is itself a search. Both have to be true of
the code before the cap ends anything (Ev, PR 11000, 2026-12-28).

**Done when** each of these is answered, by reading and by the recorder on
`scalar/what-a-step-costs`, and the answers stand here:

- What the 43% of the shelled loft's work is that ran under no question (13.1 billion in all;
  17% in `sweep`'s suite, 89% in the corpus): which of it is fixed by the input, and which is a
  search that nothing holds.
- Which loops ask questions with a length that the input does not fix. `Banked::closed_loops`
  (`geom-brep` `ssi/handle.rs`) is the first to read.
- Whether any validity check, taken whole, has a search over all its parts, or is a list whose
  length the body fixes. The loft's is 5.6 billion, over the cap, so it must not be one question
  by accident.
- The dearest questions of the kernel's own at ε 1e-12. The cap of 4 billion comes from runs at
  1e-9, whose dearest answer is 1.05 billion. If one at 1e-12 comes within a factor of two of
  the cap, say so.

## Answers (2026-12-28)

**Ran**: the recorder with a sampler of the stack, one stack in so many units of work, so each
share below is of work and not of time (`stepcost/README-3.md` on `scalar/what-a-step-costs-2`, which
never merges; the kernel there is main `02e2b622d81`). **Read**: main `405b44efc9`, by a list of every
`loop` and `while` outside tests in `geom-core`, `geom`, `geom-brep`, `topo`, `sweep`, `mesh` and
`editor-core`. Each one says below which it was. The unit is `[failure]`'s: one an interval operation, two a
margin. Only the fits' counts below 1e-9 leave the margins out.

### 1. What ran under no question

**The loft turned 0.6, shelled at factor 2, ε 1e-9 (ran).** 42.5% of 13.1 billion:

| share of the whole | what | which |
|---|---|---|
| 30.0% | a wall's speeds, read over its whole net (`NurbsBoxes::chart_speeds`), again for each edge that lies on it: 13.3% when a surface is attached, 13.3% at rest, 3.3% for a section | fixed: the net fixes it |
| 2.2% | the fit's certificate, read once more when the surface is attached | fixed: the fitted net fixes it |
| 10.2% | the ladder of tube radii (`climb_tube`, `ssi/certify.rs`): 3.4% attaching, 3.4% at rest, 3.4% in sections | **a search that nothing holds** |
| 0.1% | everything else | |

**Where the ladder belongs.** Attaching a surface and at rest, it runs in the certificate of an edge on its walls
(`LocusCertificate::of_spline_edge`), and the question is that one: does this curve lie on both walls as their one arc. It is
outermost there, one for each edge. In a section, `refine_by_certificate` asks for the same certificate, and it is part
of the section. It is not a question of its own: a ladder that fails sends its asker on another way.

So three quarters is fixed, a quarter is the one search. A fitted net is itself the answer of a
search (the fit), and by then it is an input: nothing goes on trying.

**`sweep`'s rows (ran, 216 of 390, ε 1e-9).** 14.8% was under no question, and of that about a third
was in a loop that refines. The rest is spread over the topology of the operations and the checks of one
face or edge, by a list that the body fixes. The searches there that nothing holds, by share of the
14.8%:

| search | share | its bound today | the question that it belongs to |
|---|---|---|---|
| the reading of an edge's wedge at rest (`WedgeWalk`, `geom-brep/src/edge_wedge.rs`), with the contact cover in it (`explore`, `contact.rs`, 7%) | 16% | `SPAN_HALVINGS`, `SPAN_STATIONS`; `DEPTH`, `READS` | this edge's wedge |
| `climb_tube`, and `narrowest_proving` after it | 11% | `SSI_TUBE_RUNGS`, 20 rungs, floor in ε | the edge's certificate, or the section that it certifies |
| the touch of two walls along an edge (`touch_enclosure`, `pcurve_cache.rs`) | 6% | `TOUCH_ROUNDS`, 12 | the edge's certificate |
| `refine_by_certificate` (`ssi/refine.rs`), its tubes with it | under 4% | `max_steps`, 20,000 samples | the section |
| a pcurve row read over halved spans (`read`, `pcurve_cache.rs`) | 1.4% | `WORK` | the row's certificate |

**The corpus's 89% was not sampled**: the build of `editor-core` ran out of memory here (8.5 GB). By
`REPORT.md`, 59% of its time is the structural checks, and its dearest operation is 16 million.

### 2. Loops that ask questions, with a length that the input does not fix (read)

| loop | what fixes its length | where it belongs |
|---|---|---|
| `Banked::closed_loops` (`ssi/handle.rs`); the same in `march_seeds` (`ssi.rs`) | nothing but the sweep that made the seeds: up to `SSI_MAX_CELLS` (200,000) seeds, each that no tube holds yet marched up to 20,000 steps, fitted and certified. No count is kept over the loop | the section: `Section::read_all`, `ImplicitSection::all`, or the ℝ³ door |
| `Ends::branches` (`ssi/ends.rs`) | the crossings that the boundary pass found | the section |
| `refine_by_certificate`, and the grades inside it | rounds until the certificate holds; the samples about double | the section |
| `climb_tube`, `narrowest_proving`; `node_ends`, `cube_ends`, `crossing_cube`, which halve a reach down to a floor in ε | at most 20 rungs or some 40 halvings, each a cover and a one-arc proof with searches of their own | the edge's certificate, or the section |
| `refine_rounds_at` (`offset_fit.rs`) | held already: the wall's fit | itself |
| `Construct::part_at_changes` (`topo/src/crease_run.rs`) | at most `CUTS`, 64: each piece of a loft's edge is read again, by the contact cover | "where this edge turns", one for each edge |
| the drive over a box and the range search (`editor-core`) | the caller's budgets, and each step is a whole replay | **not settled by the text**: `whether-a-boxs-drive-and-a-range-search-are-one-question-each` |

So a section has to be one question from its door down, and not one for each seed: with a cap for each
march, 200,000 of them could each spend one. The frame goes at the door that a caller asks.

**Bounded by a constant, so no search of their own:** a section read over up to four widths of region
(`region_widths`, `replace_face.rs`); a blend tried smaller (`answered`, `sweep/src/blend/build.rs`, at
most 6 sizes, a split both ways and 3 halvings, within `MOST_EDGES`), which asks the whole blend each
time. The blend reads a try that ran out as one that does not build and goes on, where `[failure]` has a
spent cap end the operation.

**Ladders** (`geom_core::ladder`, some 60 callers in these crates) climb a list that the body or a
constant fixes, but for those above. `decided_glue` (`boolean/glue.rs`) reads its pairs again until none drops
out, so at most once for each pair.

**Length not shown.** No proof, and no input known:
- `wall_touch` (`geom-brep/src/wall_touch.rs`): its second loop has a floor on progress and no count.
  Filed: `a-spline-walls-touch-on-a-plane-is-narrowed-by-a-loop-with-no-count`.
- `Orders::search` (`sweep/src/strut.rs`) goes back on its choices over the orders of a loft's struts. The struts
  bound it, but I did not show that it is short, and it does no interval operation, so only a count of its rounds sees it.
- `settle` (`mesh/src/division.rs`) raises a count by one until no vertex pair has one line between.
- Searches in plain `f64` (`invert_within`, `nearest_from`, `project_from_seed` in `geom`) have caps of their own, and do
  work that the unit sees only as rounds. `invert_within` is where a loft's minutes go at the least ε
  (`work/loftmatch/random-loft-row-runs-for-minutes-at-the-least-eps-in-one-foot-search.md`).

### 3. The validity checks, taken whole (read, and ran on the loft)

**A list whose length the body fixes, but for one walk.** `validate_composed` runs `structural_via`, whose checks each read one
face, edge, vertex, loop or solid (`tier3_local_checks_marked` says so of itself), and then the sign of the volume
and the shells. The loft's 5.56 billion (ran): 59% is check 2, each edge's certificate read again; 33%
is the volume's first reading, which is not charged; 5% the pcurve rows, 3% the wedges. So the question is **each edge's**, and
a frame at `validate_composed` or `structural_via` would be the accident that the row warns of. What goes over
more than one part:

- **The sign of the volume, the one walk** (`role_walk_set` into `walk_set`, `topo/src/props.rs`): one walk over every solid of
  the body, each with a budget of its own. A frame at `walk_set` makes them share a cap. It goes round each solid.
- **Whether the body passes through itself** (`topo/src/clearance.rs`): one search over all pairs of faces, as Ev chose
  (PR 7101). A shell and a draft ask it; a validity check does not.
- **The shells of a solid against each other** (`shell_winding_errors`): a list over its shells, each read for itself.

### 4. The dearest at the least ε (ran)

**ε 1e-12 cannot be run.** The kernel admits none under about 1.37e-12 at K = 10, and outside nextest falls
back to 1e-9 in silence. All below is at 1.37e-12, in billions. **Two of the kernel's own questions pass the cap of 4:**

| question | 1e-9 | 1.37e-12 |
|---|---|---|
| one wall's offset fit, the loft turned 0.6, its own caps lifted | 0.19 | **4.71**, and it certifies |
| whether the kiss body passes through itself (`a_lofted_kiss_cut_across_…`) | 1.06 | **7.07**, and it answers yes (17,081 pairs, from 4,169) |
| the same, a narrow sector of a thin rod, in two poses | 0.002 | 0.90 (54,003 pairs); refused at 0.73 by today's cap of 65,536 pairs |
| the same, a thin tube turned | 0.001 | refused at 0.66 by the same cap |
| the same, a small cross-drilled rod | 0.15 | 0.55 |
| the same, the bracket a hair short; the rounded octagon | 0.32; 0.26 | 0.44; 0.34 |
| a section: a moved cone pair; moved grazes and lobes; two donuts | 0.18; 0.16; 0.29 | 1.12; 0.93; 0.89 |

- **The fit alone, finished and certified at each ε**: 0.192 at 1e-9, 0.780 at 1e-10, 1.90 at 1e-11 (40 s, in a counting
  build on a busy machine), 4.71 at 1.37e-12. That is 4.1 times and then 2.4 times a decade, and 3.1 on the average. It
  is about √10, as a bicubic fit would have it: its error falls as the fourth power of the spacing, so the samples of a
  surface go as 1/√ε. So at 1.37e-12 a cap of 4 refuses a fit that would answer.
- **Not charged**, so not in the table: first readings of volumes, the fit's certificate read once (1.56 billion a wall),
  and volumes that a test asked for (1.05).
- **Not finished**: the loft's whole shell at 1.37e-12. Its four fits took 28 billion with their certificates, and it was
  killed for memory at 6.4 GB in the sections of the fitted walls, other jobs beside it. So **the sections of finely fitted walls are not
  measured**. At 1e-9 the dearest is 0.22, and their nets have about 21 times the work in them at 1.37e-12.
- Ran at 1.37e-12: `sweep`'s 385 rows, and some 30 of `geom-brep`'s `tests/all`, the dearest sections at 1e-9 among them, one of them stopped at 240 s. Fifteen of `sweep`'s
  failed there, some at today's caps; I compared none with main. Not run: `topo`'s rows, `geom-brep`'s own, the corpus and the tour.
