# Review of PR 10552 at 57e02240414 (full: claims and style)
## Verdict: NOT-MERGEABLE-AS-IS
The feature holds: bent polygonal bars come back with the right volumes, faces and edges, and no wrong
geometry was found at ordinary proportions (n3). Two things block, and both fixes are small. The hosted `gate ok` is **red** on this
head (M1), and files that import on the base now refuse (M2).

## MAJOR
**M1. The gate is red: rustdoc rejects four links.** `crates/step-import/src/build.rs:20, 76, 978, 1135`.
DEMONSTRATED (hosted run 51570602116, job `lint`), sure. `geom_brep::shared_ruling` is both a module and a
function, so each intra-doc link to it is ambiguous (`shared_ruling()` resolves it). The PR body says that
the docs gate was not run. The steps of `lint` after it have no result on this head.

**M2. A plane and a cone that cross in two close rulings imported, and now refuse.** `build.rs:899-902`
(`analytic_pair`). DEMONSTRATED on both trees, sure. Where the ruling reads Zero at the *file's* band the
new pre-ask returns `tangent(..)` at once. The crossing section is then never read, although at the run's
band the walls clearly cross. The base built that crossing.
- Probe `r52_slivers`: a wedge of a cone, height 1 m, cut by a plane through its apex; ε 1e-9 m.
- In files that declare `1.E-3 mm`, **23 of 114 poses import on the base and refuse here**: "its plane and
  its cone read tangent at the file's band and not at the run's, which the kernel does not yet construct".
- Where the file's uncertainty equals ε, no pose changed from importing to refusing. That is why the PR's
  tests and the corpus do not show it. The PR body does not say that anything stops importing.
- `[import]` 3 could be read to want this refusal, but `served_pair`'s own rule prefers the crossing. If
  the refusal is meant, it is a design choice to state.
- A trial that goes on to the section when the run's band reads no ruling gives all 77 coarse-file imports
  back as on the base, and keeps the 40 tests that I ran green (`section-after-the-ruling.patch`).

## MINOR
**m1. A crossing refused as a tangency withholds the lever that works.** `build.rs:904-909`,
`error.rs:77-87`. DEMONSTRATED, sure. When the ruling is in band at both bands, the code says "only touching
joins them" and refuses with `TANGENCY_READING`, which never offers a tolerance. A plane × cone can also be
joined by crossing. The wedge at half-angle 0.8, half-width 1.634e-4 refuses at file 1e-9 m and ε 1e-9, and
**imports** at 1e-10 and 1e-10. The base named the file's uncertainty there. `[tolerance.recourse]`.

**m2. `shared_ruling` does not answer every ruling the walls hold within the band.**
`crates/geom-brep/src/shared_ruling.rs`. DEMONSTRATED, sure on the numbers. Exact pairs are all found. I
then tilted one wall by at most 0.5 ε over the edge (bend radii 0.3 to 3 m, edges 0.2 to 1 m, half-angles
0.2 to 1.3):

| pair | poses | answered | undecided | "no ruling" |
|---|---|---|---|---|
| cone × plane | 37,917 | 100% | 0 | 0 |
| cone × cylinder | 11,535 | 27% | 69% | 4% |
| cone × cone | 7,272 | 27% | 72% | 1.5% |

At 0.1 ε, 14% and 9% are undecided. The turn of the meridian plane is charged at a far lever, a looser
bound than the walls' gap at the edge. It costs refusals and never a wrong line. Our own exports are not
affected, since their walls are exact; a foreign file printed to its uncertainty is. `Ok(None)` for a
ruling within ε of both walls contradicts the function's promise.

**m3. "In either order" is not so.** The doc of `shared_ruling`. DEMONSTRATED, sure. For cone × cone, swapping
the operands changes the kind of answer in 149 of the 7,272 poses above, always to or from undecided.
Exact pairs are unaffected.

**m4. Exports of ours that still refuse are not named.** DEMONSTRATED, sure. `[tolerance.boundary]`'s
*Not yet* list and the row behind it speak of *pipes* of two nearly equal bends; the closed row says that
polygonal sections re-import at 1e-9, 1e-6 and 1e-12. Native finishes and import refuses:
- rings that differ by d: hexagon at ε 1e-9 for d ≤ 1e-7 m; at ε 1e-12 hexagon and square for every d
  tried, 3e-9 to 1e-4 m. A square at 1e-9 refuses on the base too;
- a corner of 1e-8 rad between two sides at ε 1e-9; 3e-9 to 1e-6 rad at 1e-12;
- a side sloped 1e-6 m over 0.4 m from parallel to the bend's axis, at ε 1e-9. A side nearly square to the
  axis refuses at the at-rest gate (3e-8 at ε 1e-9, 1e-6 at 1e-12, 1e-5 at 1e-6).
  These are gaps, not regressions, but the row closes over them. They want a row, or a line in the pipe's.

**m5. No test pins the split between the file's band and the run's.** DEMONSTRATED by mutant, sure.
Replacing `ambiguous(..)` at `build.rs:908` by `untouched(..)` leaves the 40 related tests green. Nor does
any test import a plane and cone that cross closely. Both M2 and claim 8 rest on this branch.

**m6. PR 10476 and this one: a ball that this PR joins, that one refuses first.** `section_circle.rs`,
sphere arm. DEMONSTRATED on a trial merge, sure. They never give two answers. For a ball of the tube's own
radius a fraction of ε *outside* the bend's centre line, `shared_section_circle` answers the circle while
`crossing_section_circles` reads `Circles` undecided: from 0.3 ε at ring 1, tube 0.25; 0.1 to 0.3 ε at ring
3, tube 0.1; 0.9 ε at ring 1, tube 0.9. 10476 asks its reader first and refuses on an escalation. Through import,
the s-bend with its ball moved 0.9 ε joins on this head and refuses on the merge. Whichever lands second
must settle the order. The merge conflicts in `build.rs`, `section_circle.rs`, `lib.rs`, the nextest
config and one row; resolved by hand, both PRs' round-trip tests pass (18 of 18).

## NOTE
- **n1.** The body says that a built section "now runs the way the printed edge does, for every analytic
  pair". `topo::section_near` already turned it (`crates/topo/src/offset_derive.rs:992`), so the new
  `running_with` changes only what `read_section`'s new circle returns. Sure. It is needed there: without
  it four of the new tests fail.
- **n2.** For a wall 1e-7 to 1e-5 m off its neighbour the refusal prints 9.99999999e-9 m, which is the
  escalation edge and not the miss, so its lever moves the number and not the outcome. An older route,
  newly reachable by these edges. Likely.
- **n3.** `shared_ruling` on cones of half-angle down to 1e-6 leaves 1.5 to 2.5% of exact pairs undecided, from
  rounding at an apex about 1e7 m away. A line that it does give there is up to about 6 ε off the walls. Sure.
- **n4.** `work/sectcone/three-cone-poses-have-no-section.md` says that a hand-written file states two cones
  through one apex. I have no result for a cone × cone edge that runs *to* that apex: my probe file did
  not parse.

## The claims
| # | Finding |
|---|---|
| 1 | Holds for exact walls: every pair found, on the line, also 1 km from the origin; none of 60,000 unrelated pairs answered. Fails within the band (m2) and on order (m3). |
| 2 | Holds: 20,000 poses a cell, either nappe, any slopes. Worst error 3.45 ε, at slopes of 1e-5. |
| 3 | Holds: never a circle in a wrong place. With 10476: m6. |
| 4 | **False**: M2. |
| 5 | No harm: all 134 committed STEP files give the same outcome, census, volume and byte-identical re-export, bar `glue_connector_bottom.step`. The old direction was already the printed one (n1). |
| 6 | Holds as far as run: only `step-import` calls the new functions (by search). 15 Booleans with tools square to the axis or on the straight match the native bar's volumes. Oblique cuts through the cones refuse alike on both (`GermSectionOpenConic`). I did not probe tessellation. |
| 7 | Hexagon: the same edge census as native. Plane × cylinder joints read "tangent" imported and "structural" native, on the base too. The apex fallback is needed: without it three corpus tests fail. `path_sweep` refuses a section that touches the axis, so that ruling has no native twin. |
| 8 | "Undecided only at the file's band is the file's ambiguity" holds by reading, and is untested (m5). The levers: m1, n2. |
| 9 | Holds: 4.719856709096e-6 m³ against the oracle's 4719.856709095644 mm³; 6 planes, 4 cones; 22 kernel edges. |
| 10 | "Done when" is met. What is left is not all filed (m4, S2). A second home for a plane's tangent ruling is a defect that wants a row. |

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in passing. **S1 and S2 matter most.**

- **S1 (Q1, Q7), sure.** `build.rs:670, 884-985, 1138-1250`. Yes, it is a list of arms that wants one home.
  `tangent_locus`, `coaxial_tangent_circle`, `shared_section_circle`, `shared_ruling`, `coaxial_cones_circle`
  and 10476's `crossing_section_circles` answer one question: which closed-form curve do these two walls
  share near here, and is it a tangency or a component of a crossing? Import keeps their order in nested
  matches in `tangent`, in a pre-ask in `analytic_pair`, in another in `read_section`, and in `tubes`. That
  no pair is of two kinds at once is prose. M2 and m6 are both faults of that order. The home would be one
  function in `geom-brep` over the pair of kinds, matched exhaustively, that returns the curve with what it
  is: tangent with sides, tangent as a row, or one component of a crossing. Import would then only choose
  by that tag.
- **S2 (Q1, Q6), sure.** `crates/geom-brep/src/locus.rs:175`, `shared_ruling.rs`. A plane's tangent ruling
  has two homes, by whether its partner is a cylinder or a cone. The plane × cone arm keeps
  `tangent_locus`'s promise, so other readers of that function (`topo/src/census.rs`) go without it. The PR body
  discloses this and no row schedules it.
- **S3 (Q1), likely.** `shared_ruling.rs` repeats `shared_section_circle`'s "the longest of three products
  names the plane" and its sum of leans, and takes the same loose bound along (m2). `running_with` exists
  in `topo` and in `build.rs`, and most sections now go through both.
- **S4 (Q7), likely.** `build.rs:899-909, 1185`. One ruling is read up to three times for one edge, at two
  bands, and the first answer is thrown away. The reader has to work out that the third can differ.
- **S5 (Q2, Q5), sure.** Comments that promise too much: "only touching joins them" (`build.rs:904`, m1),
  "in either order" (m3), and `Ok(None)` "for a pair tangent along none" (m2).
- **S6 (Q4), likely.** `crates/geom-brep/src/row_contact.rs:73-95`. `row_reaches_a_singularity` returns
  `false` where the reading is undecided or the chart image fails, so a `bool` hides an escalation from its
  caller, in a kernel that says it is fail-loud.
- **S7 (Q3), likely.** `a_swept_bar_round_trips.rs`: walls off their ruling are only offset outward, never
  tilted, and always with the file's uncertainty at ε. The refusal rows accept any of three refusal types,
  so they would not notice one replaced by another (m5 is such a case).
- **S8 (Q6), unsure.** `.config/nextest.toml:1150`: the new timings are "this box", with no retake named.

## Spec deviations
Reported: plane × cone left out of `tangent_locus`; docs gate not run. Silent: M2 (files that stop
importing), m1 (`[tolerance.recourse]`), m4 (`[tolerance.boundary]`'s list).

## Gate and what I executed
Hosted on this head: `test (kernel)` (default, 1e-6 and 1e-12), `slow set`, `mesh budget meter` and `closure
tests` pass; **`lint` and so `gate ok` fail**. That does not cover the gate: it needs a green run on the
fixed head. The interval, Python, tools and demos jobs were skipped by the change filter.

I ran, on head and on a separate base worktree at 64826dda: the 134-file corpus with re-exports, 49 native
wedges, the 228 slivers at ε 1e-9, 1e-10 and 1e-12, wall offsets, slopes, corners and unequal rings (head
also at 1e-6 and 1e-12), Booleans, and fuzz of the two new functions. Three mutants: no turn of a built
section (4 fail), no apex test (3 fail), file ambiguity as a tangency (**survives**). One trial fix and one
trial merge with 10476 at e12a46351d8. Probes: `import-probes.patch`, `ball-on-the-merge.rs`. No product
code is changed on this branch.
