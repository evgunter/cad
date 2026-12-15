# Fork 12 — addendum 62: which shape the refusals are (2026-12-15)

The same for both of you. Data only; nothing is asked unless it
changes something for you. The implementer's report is below, word
for word.

- Both of you answered addendum 61 alike: the slanted cut closes the
  branch "the rule must cover ends", case 1 is not owed by this fork
  unless the cell still out (the section crossing a division column,
  the end 0.38 of a step away) meshes on main and refuses under the
  division; the slanted section gets its own tracker row,
  cross-referenced with the pole-map row and saying it is unmeasured
  below tube 0.01; one line in the question to Ev.
- **The corners.** At every gap dumped (tube 0.001 at 0.03 of a step
  under the fraction, and at 0.063 under a sixteenth; tube 0.01 at
  1/32 and 0.04 under the fraction) the fold is the rim-point shape:
  a section point on the first row, a node a column in, and the rim's
  division point. **The division point's line has no node laid in any
  row** on that face: the section edge stands within the box of every
  one of them.
- So B's computed reading of those cells (the middle-row shape) is
  not what the corners show, though its window fits their edges; the
  middle-row shape is the tube-0.01 cell at 0.076 only, where the
  first-row nodes are laid. The two cells on tube 0.01 that B could
  not place (1/32 and 0.04) are the rim-point shape.
- The trigger as agreed (a node in any row; an edge that meets that
  rim without crossing the line) fires on all of them. The
  implementer is building it.

---

## The implementer: the dumps (01:20Z)

The dumps, measured (face 8v1; rows −45°, 0°, 45°; the division line −315°, the rim 5v3 at v 90°).
- Tube 0.001, 0.03 of a step, State 3: REFUSES. First folds: B17 (−316.308°, 45°, a section 13v1 chord point at the first row), N10 (−270°, 45°, a node), B33 (−315°, 90°, the rim's division point). Its mirrors are B23/N4/B32 and N14/B25/B39.
  - Nodes laid on −315°: NONE, in any row. 13v1's points: B1 −316.350 (the end, v 90°), B17 −316.308 (45°), B18 −316.290 (0°), B19 −316.308 (−45°). All within the 2.81° u box.
- Tube 0.001, 0.063 of a step, State 2: REFUSES. First folds: B17 (−317.790°, 45°), N10 (−270°, 45°), B32 (−315°, 90°); also N0/B19/B26 at the other rim.
  - Nodes laid on −315°: NONE. 13v1 sits at −317.79 … −317.84, so 2.77–2.84° off: B17 and B19 are inside 2.8125°, B1 (the end) is just outside.
- Tube 0.01, 1/32 of a step, State 3 (4 rounds, meshes): the same shape, B17 (−315.985°, 45°), N10, B32 (−315°, 90°). Nodes laid on −315°: NONE.
- Tube 0.01, 0.04 of a step, State 3 (4 rounds): the same shape, B17 (−316.373°, 45°), N10, B32. Nodes laid on −315°: NONE.

So at every gap dumped, the refusals and the rounds are the rim-point shape: a first-row section point, a node a column in, and the rim's division point. The division line has NO laid node in any row.
- That is different from tube 0.01 at 0.076, where the first-row nodes on the line are laid and only the middle one is dropped, and the fold is the middle-row shape (section point, node, node).
- So the designers' new trigger (any row, on an edge meeting the carrying rim without crossing) covers both: here every row's node is dropped by 13v1, which meets rim 5v3 at B1 without crossing −315°.

Building the trigger next. I am checking how to evaluate the clearance before the rims are laid; I will say if it needs more than one pass.
