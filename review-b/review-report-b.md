# Review: lathe/boolean-elliptic-wall at 1f5b33b8b745

- **A, (b)+(c), a9e61764667..039a16b2ac4: APPROVE WITH FIXES.** No wrong section and no wrong volume found.
- **B, the delta 039a16b2ac4..1f5b33b8b745: APPROVE.**

"Seen" means that I ran it. Paths are relative to the repository. My probes are in
`review-b/`.

## A. MAJOR

None.

## A. MINOR

**A1. A Boolean on valid input panics though its section is right.** Seen. `crates/geom-brep/src/ssi.rs:4389`, from
`pair_section::ruling::coverage`: "the count missed a component, or a tube is not its branch's". The check ran out of
its cells (1024 for each tube box; 683010 of 683008 used, at 667 tubes); my own count agrees with the kernel's.
- Smallest case, at the section: wall of semi-axes 1 x 1/8, round drill of radius 0.15/8, its axis 0.87 of the half width
  off the wall's, axes at 0.7 or 2.5 rad, frame origins 5 away, eps 1e-6. The round post of radius 1 with that drill
  closes in 158922 cells. Same pose at ratio 5: 214538; ratio 3: 44350; ratio 2: 17792.
- As bodies at 1e-6: meet, union and cut of a ratio 8 post with an elliptic drill (`bodies` seed 1 case 13), and a
  shorter one (seed 9 case 24).
- The release profile keeps debug assertions, so it panics there too.
- The false alarm is known for a cone and a rod
  (`work/sectarms/a-boolean-of-a-thin-rod-30-eps-off-a-cone-panics-in-a-debug-build.md`). This unit brings a new and
  less delicate pose, nowhere near tangent. No row under `work/lathe` names it.

**A2. Whether a loop's Boolean builds depends on where the operands' seams stand.** Seen, eps 1e-6. The refusal is told
as an internal one: "euler operation refused: edge 9v1's description does not certify: a periodic cubic has no clamped
view over [-0.572, 0.428]: a view is a forward span inside [0, 2]". The span is a good one, one turn below the stored
range. Ratio 1.5, drill 0.4 of the half width, gap 0.62 of it, crossing at 1.47 rad: 2 of the first 15 seam placements
refused, and 1 of 25 at gap 0.9. **The round pair has it too** (1 of 14), so the unit does not introduce it. I found no
tracker row by searching for the message.
- Perhaps the same cause (unsure): `bodies` seed 1 case 31 (ratio 8, drill 0.15 h, gap 0.87 h), meet at 1e-6: "this
  edge's parameter interval runs backwards by 0.2543412779 m". The round twin builds. Not minimised.

**A3. Three planted faults leave every row that I ran green.**
- `Section::greatest` made the least in `ExtentBall::of_crossing_cylinders` (`pair_section/cylinders.rs`, `greatest`):
  571 of 1500 sections wrong in my probe; geom-brep's 182 lib and 43 `all` rows and the 4 drill rows green.
- The sign of the elliptic `across_slope` (`pair_section/ruling.rs`): 2 wrong sections in my probe; the geom-brep rows green.
- `oval_per_metre` without its `w` terms (`conic_distance.rs:613`): geom-brep and the drill rows green. The doc of
  `a_round_span_is_apart_where_it_is_past_the_escalation` names a mutant about this ceiling as red.

## A. NOTE

- **A4.** Green too, with no wrong answer seen: the pair's lever as the greatest semi-axis (`cylinders.rs:251`),
  `point_floor` with the longer axis (`elliptic_wall.rs:81`), and `implicit_reach` without the ratio
  (`ssi/enclose.rs:425`; only a cone's apex reads it, which no elliptic pair reaches yet).
- **A5.** An end arc of the drill standing on the wall refuses where the round twin builds: `bodies` seed 5, cases 3, 9
  and 21, at 1e-6, all four operations, in words ("whether an edge leaves a curved face steeply enough against its bend
  ... undecided"). At 1e-9 case 3's meet, union and cut and case 9's meet and union build and measure right; case 21
  refuses there too.
- **A6.** `crates/geom-brep/README.md:649-652` still lists as *Not yet* "the roots and touches of a circle or an ellipse"
  against an elliptic wall. The roots are read since 039a16b2ac. Its tracker row says so already.
- **A7.** At ratio 3, drill 0.8 h, gap 0 and 29 long, all four operations refuse at 1e-6 ("where a section runs across a
  face is undecided: 3.8366e-6"); the round twin builds. Not tried at 1e-9.

## B. Findings

- M2 is closed: the incidence row is green at my red seeds 378, 545 and 677 and at seeds 1 to 260.
- The faults of M3 that I replanted (31, 32, 33, 34, 36, 37, 38, 39 of `faultsb.py`) each turn a new row red. The arm that
  fault 35 sat in is gone.
- README's elliptic image sentence and the turning bound in `projected_edge.rs` are right now.
- **"No conic" taken for "a line": I found no other such reader** (read only). The closed forms for a cylinder, a cone, a
  sphere and a torus refuse the spline kinds first. `topo/src/props.rs:7441` sends a trimming non-conic to quadrature,
  `loop_area.rs:380` to the spline's bulge. `contact.rs:319` reads any other kind by its point and tangent at one
  parameter, which is true of it. `factored_crossing.rs`, `carrier_distance.rs`, `pose.rs`, `replace_face.rs`,
  `reduce.rs`, `join.rs` and `curved.rs` name the line apart.
- NOTE. My M1 on (a) (a seam cut a whole turn past its window, refused as "the stated chart image's miss"): the delta
  does not touch it. See the end of this file for the tracker search.

## The half width

Checked by hand and by the count. With (x, y) the common perpendicular in the section's axes, h = sqrt(a^2x^2 + b^2y^2),
p = (b^2 - a^2)xy/h, q = ab/h. It is right off the principal axes: p is the lean that a slanted perpendicular adds, and
the strips' crossing uses it.

## conic_elliptic's floor in metres, and `nearest`'s greater length

The floor has a body row now, `a_disc_a_hair_inside_a_post_is_told_by_how_far_in_it_is`, and it is red with the floor
removed. I found no body that shows `nearest`'s greater length: with it planted, two geom-brep rows go red and 30 sweep
rows stay green. I did not search for one beyond that.

## What ran

- `sections`, my own count by the rulings' discriminant and strips: ratios 1 to 100, both orders, perpendicular along the
  major, the minor and slanted axes, drill 0.1 to 10 of the half width with 1 +- 1e-3 and 1 - 1e-5, gaps at 0, 3 eps,
  100 eps, nested and almost the sum, angles to 1e-6 rad and opposite leans. 3000 + 6000 at 1e-9, 6000 at 1e-6, 6000 at
  1.37e-12: 0 wrong, 0 panics. Touches and pinches answered in words or by name.
- `twins`, ratio 1 against the round pair: 9000, the same but for 246 equal widths on meeting axes (refused by name,
  tracked) and 91 where only the witness differs, on a tie.
- `panics` (the carry at 1e-6): 540 pairs at ratios up to 8, no panic; 2 or 3 pinch refusals a set, as on round.
- `bodies`, against my quadrature over the drill's chords: at 1e-6, 75 operations of one mixed run built and measured
  right and 29 refused in words, beside three smaller runs; 0 wrong volumes. At 1e-9 only five operations.
- geom-brep rows, 134 lib and 43 `all`, at 1e-6 and 1.37e-12, seeds 1 to 3. One red, at 1.37e-12 only:
  `a_walls_touch_is_a_ruling_all_round_at_every_scalar`, tracked in
  `work/lathe/an-elliptic-walls-touch-escalates-at-interval-at-the-least-tolerance.md`.
- 30 sweep rows of the drill, box and clear-wall files: green in 618 s.
- topo lib, 207 rows by name: 3 `torus_ring_rows` red with no fault planted; nothing of theirs is elliptic. I did not run
  them on main.
- `scripts/work.py lint`: 0 problems.

## Planted faults, A

Red: strips' partner offset, both jet faults, `step_fourth`, `oval_per_metre` = 1, coverage's two axes, `nearest`,
undecided -> ladder, `conic_elliptic`'s floor, `join.rs::cylinder_read` (3 sweep rows), chord_join's shrunk arc (1).
Green: the six of A3 and A4.

## Not checked

Main merged in; sweep's and topo's whole suites; `germ_interior_oval`; bodies at 1.37e-12; ratios above 8 as bodies
beyond four refusals; volumes with the A1 assertion off; case 31's cause; `one_form_rows` and
`admission_family_rows` line by line. Body runs are slow (10 to 470 s an operation, round as slow), so they are few.

## Style

Exercised: Q1, Q3, Q4, Q5, Q6, Q7. The two that matter most are S1 and S2.

**S1 (sure). Q4.** `crates/geom-brep/src/ssi.rs:4376-4386`. The calibration says that every coverage closed "within 1324
cells" by the 7th halving, over round pairs, and concludes that a firing one is a missed component or a bad tube. This
unit feeds the same check elliptic walls, which take 17792 to more than 683008 cells. Both the numbers and the
conclusion are out of date, and the panic's text repeats the conclusion.

**S2 (sure). Q3, Q5.** The three green faults of A3. For the third, the row's doc promises a red mutant that the row did
not give in my run. The class: the new rows hold the count and the roots, and not the helpers that size a region or a slope.

**S3 (sure). Q4.** README's stale *Not yet* (A6).

**S4 (likely). Q6.** `work/lathe/an-elliptic-wall-of-its-partners-width-has-no-bisector.md` is P2 and says "It is an
everyday pose": one circle extruded along two leans. The Boolean refuses it. The row does not say why an everyday refusal
ranks P2.

**S5 (unsure). Q1, Q7.** `conic_distance.rs`: on `Surface::Oval` the step's reading is the wall's form, without a unit,
under functions whose names and other arms speak of a distance in metres; `oval_per_metre` converts later. A new caller
could read one for the other.

## Tracker search for M1 of (a)

Five files under `work/` name `StatedImageMissed` (four in `pcert`, one in `boxfinish`). By their titles none is the cut
seam a whole turn off, and nothing under `work/lathe` names it, so it looks unfiled. I read titles, not every body.
