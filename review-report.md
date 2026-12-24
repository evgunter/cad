# Review of PR 10460: the elliptic cylinder as a surface kind

Head read: `4dfd31b648`. The change was isolated as the diff from the merge of
`ovoid/spheroid-kind` (`a13b0fc0f2`) and main (`d29b9aae75`) to that head: 178 files.
Confidence is `sure`, `likely` or `unsure`.

## Verdict

**Not ready to merge: two MAJOR.** Both are a missing arm that answers in silence, the class that
claim 4 says was swept. The kind itself is sound: chart, inverse, sections, arc length, area,
volume, containment, mesh and STEP held against my own oracles. What fails is the readers around it
that take "not one of the kinds I know" as "nothing here".

Four rows in `crates/step-import/tests/an_elliptic_wall_is_read_where_a_round_one_is.rs` state
M1, M2, m1 and m2. Each runs a round twin as control. **All four are red at this head**, on the
nearly round or oval body alone.

## MAJOR

**M1. A solid pinched along a ruling of an elliptic wall passes as valid.** `sure`
- `crates/topo/src/census.rs:9672` skips a face pair unless `geom_brep::tangent_locus_kinds` names it,
  and `crates/geom-brep/src/locus.rs:175` names plane × cylinder and cylinder × cylinder only.
- Repro: import a block with an oval cavity tangent to its side (`void_tangent_oval.stp`). It
  imports as a finished body. The round twin is refused: "two faces of one part are pinched together
  along a line".
- The same with an oval cavity against a round bore and against an oval bore. A gap of 3 nm, which
  refuses as undecided on the round wall, also passes.
- Reach: any STEP file, by the public door. `work/embed/the-census-reads-within-one-solid-…` plans
  to move this search to the embedding question, and says that until then such bodies must not be
  "read by nothing". That is what happens here: the embedding certificate refuses the kind, and no
  finish asks it.
- Not in the PR's census list, nor in any of its rows.

**M2. A wall that runs back through an elliptic bore, or an elliptic wall that runs back through a
round one, is confirmed as a clean touch.** `sure`
- `census::wall_comes_back`, `crates/topo/src/census.rs:5753` (the face) and `:5763` (the wall), answers
  `false` for anything but a circular cylinder or a plane, and `wall_beside` reads `false` as
  `Beside::Clear`. Its doc excuses a cone, whose second meeting is not parallel to the line. On an
  elliptic cylinder it is parallel, so that reason does not cover the kind.
- Repro: a plug in a bore, its side running past the far wall, its edge recorded in the bore.
  Round, 0.05 m past: `TouchInterference`. Oval, 0.05 m and 0.4 m past: finishes. A round bore with
  an elliptic plug wall 4 mm through it: finishes.
- Reach: `topo::finish` with records. No operation mints such a record on the kind yet, since the
  Boolean refuses it, so users meet this when `a-boolean-cuts-no-elliptic-cylinder-wall` opens. It is
  not on that row's list of arms to decide.

## MINOR

**m1. A nearly round wall under a leaned cap is refused at import, with a false distance.** `sure`
- Any wall stored as the stand-in, with a cap leaned off both its axes, refuses at every ratio I
  tried from 0.1 to 0.4999 ε, at ε 1e-6, 1e-9 and 1e-12 and radii 0.01, 1 and 50 (one of the 54 bodies
  aside, which rounding stored elliptic). Past the threshold the same bodies import. So a body
  refuses for being slight, which PR 10337 decided it must not. A lean of 0.5 rad passes at 0.1 ε.
- `crates/step-import/src/on_built.rs:421` (`bound_from`) pairs two ellipses by their axes only. The
  stand-in's cut has its axes elsewhere, so the turn is read as a miss. A 1 m post 0.3 ε from round
  with a cap leaned 1e-4 is told its file is off by **58 mm**; the curves are under a nanometre apart.
- The instrument predates the PR (an exact circle at a lean of 1e-4 trips it by rounding). The
  stand-in is what makes it certain. The kernel's own certificates do hold there (below).
- The PR's tests lean the cap along an axis of the section, the one direction that does not turn it.

**m2. A flat wall tangent to an elliptic one does not import, so a kernel body does not round-trip.** `sure`
- An obround with oval ends refuses at every ratio past the threshold: "a tangency of its plane and
  its elliptic cylinder with no closed-form locus" (`crates/step-import/src/build.rs`, `tangent`). It
  has one: the PR's own `PlaneEllipticSection::TangentLine`. Same missing arm as M1.
- The refusal is typed and cites `work/importgate/an-imported-tangency-with-no-closed-form-locus-refuses`,
  whose text does not cover this pair. The PR's "What still refuses" does not say it.

**m3. Three of the four silent fixes have no test that goes red without them.** `sure` for `extent.rs`,
`winds.rs` and the conic-pair lever: the plants P3, P4 and P23 below reverted or spoiled each, and every
test that builds the kind in geom-brep, topo and step-import stayed green.

**m4. An edge within ε of the wall is refused once the walls are far from round.** `sure`
- `RoundWall` measures a miss on the stretched wall, so a miss across the short axis reads `a/b` times
  its size (`pcurve_cache.rs:9609`). A rim 0.9 ε off refuses at 3 : 1, 0.3 ε at 30 : 1, 0.001 ε at
  1000 : 1. On a circular wall 0.9 ε certifies.
- It is loud and on the safe side, but the message states the stretched number as the distance, and no
  row says that the tolerance shrinks with the ratio.

**m5. Four sentences are false.** `sure`
- `docs/predicate-dimension-audit.md:447`: `CylinderForm::Round` "Zero, or in the band, takes the
  circular form". In band takes the elliptic one, and that is the decision.
- `:451`: `PlaneEllipticRound` "in band refuses". `closed_form_shown` answers `None` and the ellipse is
  stored.
- `:452`: "bounded through the wall's conjugate semi-diameter". The code uses the two semi-axes.
- `crates/mesh/src/types.rs:131`: an elliptic cylinder is a kind that "no lane meshes yet". It meshes.

## NOTE

- **n1.** `pcurves/decision.rs:1340` `axis_distance` is documented as the rate of `u` at the vertex,
  "exact … and so a sup". On this kind it returns the distance from the axis, which at the flat side is
  `b` where the rate is `a`. `Levers.azimuth` (`pcurve_cache.rs:12602`) does the same. I found no wrong
  answer from either, since both only place a value against a half-period mark. `sure` of the misstatement.
- **n2.** A full elliptic tube stated as two bounds with no seam refuses, because
  `step-import/src/entities.rs:2498` knows cylinders and tori only. The message speaks of "an interior
  ring on a curved patch". No row. (My round control stated its rims as ELLIPSE and refused for that
  instead, so I have no like-for-like pass.) `likely`
- **n3.** Meshing grows with the ratio, as the TESSLANE row says, but the row's "three times" undersells
  it: at a target of 1e-3 m, 844 triangles at 3 : 1 and 84 300 at 300 : 1. At 1000 : 1 and 1e-4 m it
  did not finish within a minute (debug build).
- **n4.** A concentric oval plug in an oval bore, 0.1 m clear, refuses at the gate where the round one
  passes. Loud, and near the embedding row.
- **n5 (not this PR).** A cavity that pokes through its block's side by 0.05 m or 0.6 m imports as
  valid, **round or oval**, with a volume that counts the part outside. A row in `work/atrest`
  says that check 10 catches this. A square cavity is caught. `sure` of the behaviour, not of the cause.

## Claims

1. **Exact kind: held.** Outline and cap families from my own STEP generator: ratios 1 + 1e-9 to 1e4,
   radii 1e-3 to 1, random frames, full, thirds, quarters and partial walls from 0.6 to 6.0 rad, bores and tubes.
   Volume within 2e-13 relative; area within 6e-14 (at 1e4 : 1 my quadrature, not the kernel, was
   short). Arc length and its two companion integrals: 144 checks against 30-digit values, none outside
   its enclosure, `f64` error at most 2.3e-15 of the size. Dual sweeps match closed forms from a lean of
   1e-6 to 1.2. At radius 1000 my bodies left the session box, so 1e3 is untested.
2. **Form off `2|a − b|`: held in the kernel, broken at import (m1).** The bound is derived (the normal
   turns by at most `|a − b|` at the lever); giving each half of ε to the stand-in and the joint is a
   choice, and a sound one. I looked for a joint that needs more: two stand-ins with crossed long axes
   still read smooth at 0.499 ε, inside and outside. Leaned rims to 1.2 rad certify at all three ε.
3. **`RoundWall`: no silent error found.** Its readers are the closed-form image and its class,
   the envelope's incidence terms, and the ruled region. The region reads "on an edge" on the wall itself.
   Containment was right on 108 bodies up to 1000 : 1 with a seam 0.1 to 300 ε off the chart's cut. The cost is m4.
4. **Census: broken (M1, M2).** My sweep listed 823 matches and lets with no arm for the kind, by syntax and
   not by the word `Cylinder`; I read those outside tests. A differential run of 40 shapes, round
   against oval, found no other silent difference at the import gate.
5. **Refusals: mostly held.** m2, n2 and m4 are the unsaid ones.
6. **STEP: held** for six ways of stating the sweep (oblique, wound back, axes swapped, a slanted
   circle), both senses, metres, millimetres and inches, vectors of 25.4 and 0.039. All round trips
   but those of m1 and m2.
7. **Shared code: cylinders held by reading** (the round path is the same operations in the same
   order; I did not run a base build). **Spheroids are not bit-identical**: `implicit_gradient` off
   the surface differs in the last bits at 713 of 4000 points, worst 4.6e-16 relative, because
   `under_metric` (`implicit.rs:232`) now sums over a frame. Harmless, but the claim is false.
8. **Planted faults**: next section.

## Planted faults

24 faults behind a run-time switch, one at a time, against every test that builds the kind in geom-brep,
topo, mesh and step-import. The envelope fuzz ran for P9 to P12 and P14 only. "Alive" means that nothing
in that set went red.

| Fault | Result |
|---|---|
| P1 form read at `\|a − b\|` | red |
| P2 `contact` gradient radial | red |
| P3 `surface_anchored_at` skips the kind | **alive** |
| P4 `winds::channels` empty | **alive** |
| P5 `section_rate` is the distance from the axis | **alive** |
| P6 `arms_along` low arm is the longer axis | **alive** |
| P7 tangent step's bending term dropped | **alive** |
| P8 `face_excess` at `A/b` | **alive** (right on a whole turn, low on a partial face at the sharp end) |
| P9 `azimuth_lever` the shorter axis | red (fuzz) |
| P10 `azimuth_lever_inf` the longer | **alive** |
| P11 `farthest_at` the shorter | **alive** |
| P12 `frame_defect` the shorter | **alive** |
| P13 `elliptic_touch` removed | red |
| P14 line's deepest point not sampled | **alive** |
| P15, P16 `walls_stand_still`, `developable` lose the kind | **alive** (both only refuse more) |
| P17, P18 region's boundary read on the image, by point or by edge | **alive**: no test asks at a point on a wall's edge |
| P19 `certified_arms` the longer axis | **alive** |
| P20 mesh certificate `max(a, b)` | **alive** (sound but loose) |
| P21 mesh step from the shorter axis | **alive** |
| P22 file's reversed normal ignored | red |
| P23 conic-pair lever a million times the axis | **alive** |
| P24 `face_outward_normal` accepts a point off the wall | **alive** |

P5, P6, P10, P11, P12 and P19 are each a bound that must be the longer or the shorter axis, and turning
it round changes nothing a test sees. One row per bound on a 10 : 1 section would hold them.

## Style

Asked: Q1 to Q8. The two that matter most are marked **(!)**.

- **(!) Q1, Q7. "Which kinds does this lane serve" is written by hand in many places, and a pair off
  the list is dropped in silence.** `locus.rs:175`, `census.rs:9672`, `:5753`, `step-import/entities.rs:2498`,
  `one_record.rs` (`joinable`), `snap.rs` (`candidates`), `normalize.rs` (`wall_inversion`). A `bool` or a
  `return false` cannot say "not read". This is the shape of M1 and M2, and the next kind meets it again.
  I would look at every `matches!(…kind…)` whose `false` leads to `continue`. `sure`
- **(!) Q1. The form `x/a, y/b` is written out about nine times**: `implicit.rs` (`StretchedForm::elliptic`),
  `elliptic_wall.rs` (`Wall::line_form`), `props/elliptic.rs` (`Wall::scaled`), `curvature_arm.rs`
  (`section_rate`), `line_quadric.rs` (`elliptic_quadratic`), `line_incidence.rs`, `mesh/cert.rs`,
  `step-import/build.rs`, `chart_point.rs`. `SectionAxes` is the natural home and has no such method.
  Two of them are private structs both called `Wall`. `sure`
- Q1. `props/elliptic.rs:299` (`shape`) is `curved.rs:2013` (`cylinder_shape`) again under the stretch:
  the same near and far forms, axis fallback and half-way switch, with the reasons restated. `likely`
- Q7. `RoundWall` keeps `radius` beside `size`, one number twice, and `RoundWall::of` answers for a round
  wall with `stretch: None`, which `cylinder_class` then branches on for a second way to meter a
  ruling's miss. "The identity on a round one" is not quite what the code does. `likely`
- Q5. `ConeFaceRead::EllipseSpanForward` and `PROPS_CONE_ELLIPSE_SPAN_WINDING` now decide an elliptic
  cylinder's edges, so a log names a cone that is not there. `sure`
- Q3. `an_elliptic_cylinder_face.rs:242` and `:272` allow an enclosure to miss the true value by 1e-10,
  under a doc that says it "holds the quadrature". A degraded enclosure passes. My strict check found none. `sure`
- Q2, Q4. `wall_comes_back`'s doc gives the reason that a cone answers `false`, which now reads as if it
  covered every kind not named. `sure`
- Q6. The "circular or elliptic" reading at import is on the file's ε_in. With ε_in 1e-5 m, a wall 4.5 µm out of
  round is stored round and its volume moves by 2e-6 relative. The ledger does report the moves. Worth a
  sentence in the PR. `unsure` that it needs more.
- Q8. `pcurve_cache.rs` gains two more functions near 16 000 lines; `elliptic_wall.rs` is the better home
  for `cylinder_class`' stretched branch. `unsure`

## Not done

- The full suites, the slow set, clippy, the source gates and a base build. I ran the kind's own tests, green
  at ε 1e-9.
- `Interval`, `Sym` and `Dual` on whole bodies; a radius of 1e3; a spheroid beside an elliptic cylinder in one body.
- The viewer, Python and the demos, beyond reading their diffs.
- P3 to P24 against suites in `sweep` and `editor-core`; few tests there name the kind.
- 47 of 81 patterns inside `injective.rs` and `clearance.rs` were not followed, since both refuse the kind
  at the door (`by_kind`, `window_of`).
