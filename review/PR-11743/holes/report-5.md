# PR 11743, holes in spline walls: the three fixes after the join

Run at `b3818741ae`, against `6151589a99`. The head has since moved to `99fc984dbd`:
one commit that changes one unit test, which I read, and a merge of main, which I did
not review. `opened` is the same there. ε is the run's.

**Verdict: APPROVE-WITH-FIXES.** M3 and n12 are mended. The new cut does what it is
for, and costs one thing:

- **n13, MINOR** (`crates/step-import/src/build.rs`, `opened`, the arm
  `spec.start == spec.end`; confidence high, by run): a loop whose vertex record is
  within a sixteenth of ε of the limit is refused, where its curve starts beside a
  knot on the other side. Section 3 has it.

## 1. Cones seen along their axis (`43c093b63f`)

All 312 cone files are as on main: the same 232 import with the same counts, and the
17 that were lost are back. Volumes are the same to the last digit on the 124 of them
where I read one; on the other 108 I read none.

The reading is right. A spline projected along the axis is the spline of its
projected poles, with its weights, so `length_upper_bound` of that one bounds what is
seen, and is as near to it as the 3-D bound is to the run. The sides are now halved
by how they follow what is seen. The two samplings of a ring may differ in number.
That does no harm: nappes and windings are read off the one and the holding off the
other, and they meet only by the bound's index. A conic's side is its projected
chord, as before. A periodic spline keeps its own 3-D bound, which is loose but sound.

## 2. A touch farther than a crossing (`ff0754f38d`)

Right for both readers. My two cases of the last report, a cylinder and a plane, now
answer the crossing.

- **Import, and a corner beside its seed:** a proved touch holds no root besides
  itself, so one farther off than a crossing read cannot change which crossing is
  nearest. A nearer touch still answers `Graze`: there the point may be the touch's,
  and taking the crossing would be a guess.
- **A corner that travels:** nothing changes. Its walk ends at the first root, and a
  touch past that was off the walk already. One before it is nearer, and still
  refuses.
- Stretches that are not read, as against proved touches, are still never passed
  over. A spline wall's touches are of that kind, so nothing changes there.

## 3. A whole loop cut at the knot beside its vertex (`b3818741ae`)

Nothing refuses just outside the sixteenth, on either side of a knot. But the edge's
end can leave its vertex past the band.

**How I set the offset.** The fit's knots follow the middle of the printed loop, so a
moved vertex takes its knot along. I ran the printed curve a hair faster over its
first quarter instead: same curve, same vertex, and the knot moves by as much as
asked, which I read off the import itself (`round-5/kn2.py`, `offsets.txt`).

| ε | loops | offsets, both sides | files | refused | refused with the cure off |
|---|---|---|---|---|---|
| 1e-9 | 4 | 0 to 1e-9 m | 108 | 0 | 15 |
| 1.37e-12 | 9 | 0 to 1e-11 m | 207 | 0 | 3 of the 69 tried |
| 1e-6 | 2 | 0 to 2e-7 m | 30 | 0 | not run |

- **The fault is at small offsets only:** up to 3e-12 m at 1e-9, and up to 5e-14 m at
  1.37e-12. So the sixteenth (6e-11 and 9e-14 m) covers it at both. At 1.37e-12 the
  margin is small: the least offset tried outside it is 8.6e-14 m, and that imports.
- **The edge's end and its vertex (n13).** `off` is read from the foot of the printed
  curve's start, and not from the vertex. Where the vertex record is the curve's start
  the two part by the sixteenth at most (6.2e-8 m at 1e-6). Where the record stands g
  along the curve and the knot is on the other side, they part by g and the sixteenth
  together, which passes ε from g = 0.94 ε on. I moved the vertex record of four loops
  by 0 to 1.5 ε, with a knot 0.06 ε from the start (`vx.py`, `vertices.txt`). Of the
  224 files, **18 at 1e-9 and 24 at 1e-6 are refused that import with the cut at a
  knot off, and that `6151589a99` imports**; all have g from 0.94 to 0.999. Past ε
  both refuse, rightly. One file is `round-5/refused-by-the-cut.step`, at 1e-9:

  > edge #1047: … the start-endpoint residual at sample 0 escalated: margin
  > 1.0399988756710947e-9 lies inside the ambiguity band (1e-9, 1e-8)

  Main refuses all 42 too, for other reasons, so nothing of main's is lost. It takes
  two rare things at once, so I rank it MINOR. Asking also that the knot be within ε
  of the vertex's own point would keep these files as they were. I have not tried it.
  On files I did not make for this, the most on a loop that the cut moved is 7.1e-8 m
  at 1e-6 (`40-n7`).
- **The loop's own start and end**, and every other knot: on three loops of 64, 128
  and 513 points a cut at each knot gives a view with no short span, its ends on the
  knot to 3e-13 m on a loop 12 m in radius and 1e-15 m on the small ones
  (`cutstart.rs`). That is the curve type alone: no file of mine has its vertex by
  the fit's start, since the fit starts at the middle of the print.
- **A knot near but not nearest:** by reading. The nearest is taken by the parameter
  and the share is read in metres. The two could differ only between two knots both
  within the sixteenth, which would be a short span of the fit's own.

## The 808 files and the bumps

- 808 files: nothing lost, nothing gained. 677 of the 696 bodies that come back are
  the same byte for byte. The other 19 are cuts of bodies whose loop
  starts beside a knot. I traced 11 at 1e-9 (2.7e-11 m from it), and 13, 38 and 40 at
  1e-6 (2e-8 to 5e-8 m); the cut is the cause there. I did not trace each of the 19.
- 205 bumps: the same, file for file.

## Style

- `crates/topo/src/offset_derive.rs:2026` (at `3aaa3c8d6a`): the doc line with "Only
  the analytic arm's escalation" was not wrapped again, and is 112 characters wide.

## What I ran, and what I did not

- A release driver of `b3818741ae`, and one that prints each loop's offset and can
  turn the cure off (`round-5/driver.patch`).
- Not run: the suites, unit tests, clippy and gates, which are the author's.
