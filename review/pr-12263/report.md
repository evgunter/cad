# Review of PR 12263, FULL, at `5e354faf120`

**Verdict: approve.** Every scene that panicked for this reason now builds, with the right volume and the same names in both orders. Nothing else moved. The findings below are about a comment, a missing row and the P2 row's text.

## How it was read

One build, with a switch that puts the old pass back (`switch.patch`), so both sides differ in the change alone. "Main" below is that old pass, on this branch.

| scenes | answers | panicked, now build | panicked, now refuse | unlike before otherwise |
|---|---|---|---|---|
| written out, ε 1e-9 | 234 | 36 | 0 | 0 |
| the same and two more posts, ε 1e-6 | 270 | 36 | 0 | 0 |
| the same, ε 2e-12 | 270 | 36 | 0 | 0 |
| grid: 14 balls × 8 tools × 4 turns, sampled | 222 | 84 | 0 | 0 |
| random turns, tilts and lengths, a third with a cut or union after | 286 | 49 | 0 | 0 |
| two overlapping solids as one cut's tool, and unions of three | 32 | 11 | 1 | 0 |
| **all** | **1,314** | **252** | **1** | **0** |

The other 1,061 answers are the same in words, volume and names: 430 build, 595 refuse, 36 are empty.

- **Volumes:** each was compared with a count of points in the solid. None is wrong. The count is good to about 0.04 in the first runs and to 0.006 in the last. My count had the three-sided prism upside down in the first runs, so of its scenes there I checked two again, and both are right.
- **Shapes beyond the author's:** balls with a cone, a pipe, a ring, a three-sided hole, two crossed bores, a blind bore, a bore opened by a second cut, and a rod with a hole; tools a post, a wide post, a rod, a pipe, a cone, a three-sided prism and two posts at once. A post that crosses both rims is in most of them.
- **Not reached:** the grid and the random runs were stopped part way.

## The claims

| claim | result |
|---|---|
| what panicked builds and is right | holds: 252 of 253. The one refusal is `UnsupportedUnionName`, two posts less the drilled ball and a bar in one cut; the panic had hidden it |
| nothing that built changes | holds, names included |
| both orders | volumes and names agree, but for two older cases, below |
| ε 1e-9, 1e-6, tight | holds |
| P2 is another fault | yes (3) |

**The three tables left in clone keys.** Leaving them is right. For `null_copies` and `unread_partners` so is the reason: their cells are vertices, the naming only matches them against other clone keys, and a cut's end is a vertex on an edge's inside like any the reduction makes. For `reduction_contacts` the reason does not cover the whole table (1).

## Findings

**1. MINOR, demonstrated. The reason given for `reduction_contacts` is not true of its faces.** The doc of `name_the_inputs_edges` says that its cells are like a cut's end, a vertex no input holds. Its vertex-on-face rows also hold *faces*, and those can be the piece a cut made: that was so in 87 of the 573 cut-ins that I read. The reduction makes no such face by itself. It does no harm, since the naming reads only the vertex pairs (`contact_identity`, `emit_topo.rs`). Say that instead.

**2. MINOR, demonstrated. No row reaches the two new lists.** In 573 cut-ins, 329 had an `edge_classes` row on a split rim; none had a `shared_rims` or `rim_chords` row on one. The PR says so openly. The function can be tested without a scene: `the_read_back_takes_each_mint_to_its_input_cell` (`ops.rs`) already builds a `ChartCuts` by hand, and one naming with a row of each kind would pin both, the dedup and the sort.

**3. MINOR, demonstrated. The P2 row can say much more.** It is another fault than this one, and seems to be two:
- *No cut-in is made in any of its scenes*, and the switch changes nothing there.
- *At 30 and 45°* the interior-loop guard refuses the pair, and that refusal is raised only after the finish check (`gate(..)?` and then `interior_loops?`, `ops.rs`), so a body with an uncut loop is reported first. This is what `work/germ/a-post-less-a-ball-poled-off-its-axis-finishes-with-a-negative-volume.md` (P0) traced already. The cut and the meet show the guard's own words. That the union's words come from the same place is by inspection.
- *The row's table is not right for one order:* the tool less the drilled ball refuses with `NegativeVolume`, at 30 and 45°, and not `CurvedPairUnsupported`.
- *At 0°*, with the post from −0.3 to 0.3, the union gives the same `EdgeEdgeOverlap`, while the ball less that tool builds. So there the guard passes, and that is a fault of its own.
- Without any plug: a lying rod of radius 0.55, from −0.6 to 0.6, less the drilled ball gives `NegativeVolume` too.

**4. NOTE, older, not this PR's.** Two name tables turn on the order of the members:
- the drilled ball joined with *post and rod* at 0°, the same with the switch either way;
- the drilled ball less *two posts and a bar* in one cut, where three walls meet on the bore: a `Crossing` in one order and an `EdgeCrossing` in the other. It panicked before. No cut-in's end is there.

## Not run

`sweep`'s and `editor-core`'s own suites: I read the hosted run, where all checks are green, the slow set with the two new rows included. Interval scalars. Bodies saved and loaded.

## Style

Nothing here blocks.

- **Q7, how I would have done it (unsure).** `piece_classes`, `shared_rims` and the chords already read each edge through `Mints::root`. Were the cuts' splits in that root, the rows would be born with the input's edge, and no later list could forget the pass. The pass is smaller and safe; the risk it leaves is a fourth list.
- **Q2 (likely).** "Every other column that is no edge of an operand as given stays as it is" is hard to read, and the reasons after it are one per table. A line for each table would show at once which is which.
- **Q4 (sure, older).** `guard_refusal`'s doc says the finish check's "tiers hold for a correct surgery whatever the classification". The scenes of (3) show that they do not.
- **Q3 (sure).** The new rows can fail: they need rows on real edges, and the eight crossings by name.
- **Q1, Q5, Q6, Q8.** Nothing to add. What still refuses is stated.
