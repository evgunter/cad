# Review of PR 11955: the one-face offset's corner between planes

Head `f8196d165e809d1e6a297a59781776bf1dd1f210`, read against PR 11883's head
`e9d4b886fcee4caec112929b4bc3dc77c0ff31ed`. "Main" below is main's corner code:
the same tree with `planar_corner` switched off, which also leaves
`between_its_corners` with nothing to do.

## VERDICT: NOT-MERGEABLE-AS-IS

The corner solve is good: it builds far more than main does (10,159 moves
gained in the sweep below). But the step that decides which line an edge runs on
loses moves that main builds, on ordinary prisms as well as bent ones. The cure
looks small: on a seed where the head lost 481 moves, a trial of it lost 5.

## Findings

### MAJOR

**M1. `between_its_corners` (`crates/topo/src/replace_face.rs:5990`, the read
at 6020) keeps a section's line that stands up to 2 ε from a corner, and the
certificate then refuses the edge. Moves that main builds are refused.**
DEMONSTRATED. Confidence: sure.

`within` goes through `gaps_apart`, which decides `ε − gap` on the band, so a
gap of up to 2 ε reads as within. The certificate
(`geom_brep::CertifyRead::EndpointStart` / `EndpointEnd`) decides the gap
itself, and is in the band from ε. Where the section's line is between ε and 2 ε
from a corner, it is kept and then refused. Main put the corner on a root along
an edge, so its section met it more closely. The corner is now carried from
where it stood, and keeps its stand-off.

It needs no near-parallel walls. Take a regular hexagonal prism, 1 m, with one
wall stored 0.9 ε off its corners, and move each wall by ±0.1 m. Tier 3 and the
at-rest gate both accept the prism. The row is at the end of this report; the
counts were the same at 1e-9, 1e-6 and 1.37e-12:

| code | moves refused, of 12 |
|---|---|
| main | 4 |
| head | 6: main's four, and both moves of the wall that is off its corners |
| head, line kept only where each gap decides zero against ε | 0 |
| head, edge always run between its corners | 0 |

```
$ CAD_TOLERANCE_EPS=1e-9 rvrow          # the row below, at the head
6 of 12 moves refused: [ (0, 0.1, "Op { ... DescriptionUncertified { ...
  Escalated { check: EndpointStart, sample: 0, cause: Indeterminate { margin:
  ... 1.0392304395914098e-9 ... band: Band { zero: 1e-9, escalate: 1e-8 } ...
```

Random bodies, one wall moved (every wall for the general door), head against
main. 36 runs of 700 bodies: four families (ordinary prisms, bent prisms,
pyramids, the general door), three stand-offs, three ε.

| bodies stored | moves | both build | head builds, main refuses | **main builds, head refuses** |
|---|---|---|---|---|
| on their corners | 91,441 | 62,441 | 2,240 | **72** |
| up to 0.5 ε or 0.9 ε off | 182,778 | 111,878 | 7,919 | **3,442** |

The 72 are bent prisms, which is the PR's own case: 24 through the one-face
door and 48 through the general one, at 1e-9 and the least ε. Ordinary prisms
stored on their corners lost none. Another seed, 300 bodies a family at 1e-9,
with the trial cure beside the head:

| family, stand-off | head loses | trial loses |
|---|---|---|
| ordinary, 0 / 0.5 ε / 0.9 ε | 0 / 44 / 108 | 0 / 0 / 0 |
| bent, 0 / 0.5 ε / 0.9 ε | 3 / 62 / 66 | 0 / 0 / 0 |
| pyramid, 0 / 0.5 ε / 0.9 ε | 0 / 12 / 59 | 0 / 0 / 2 (`SurfaceResidual`) |
| general door, 0 / 0.5 ε / 0.9 ε | 6 / 54 / 67 | 0 / 0 / 3 (`SurfaceResidual`) |

The PR body does not say any of this. Its claim 4 was counted on bodies stored
on their corners only, and its own rows stop at 0.45 ε.

`planar_corner` reads a held edge's end by the same gate
(`replace_face.rs:5974`). I saw no body refused through that one.

### MINOR

**m1. Where two solids touch at a corner, the general door now carries one
solid's corner with the other's, depending on the order of the faces.**
`solve_corners` / `planar_corner`. Executed. Confidence: sure of the behaviour,
unsure how often it is met.

A cube stands on its tip on the ridge of a bent prism, and the two are moved
apart along the prism's side. The solve is tried on both solids' planes
together before `split_by_solid`, and it takes any point within ε of all of
them. Between near-parallel walls that point can be far along the wall. At
1e-9, with a bend of 1e-6, the prism's corner lands 0.8 mm from its own place
when the cube's faces come first, and within 1e-17 m when they come last. Main
parts the corner correctly in both orders. The result passes tier 3, so nothing
reports it. `offset_planes_together` does the same already, when the cube is
the union's first operand, so this may belong in a row for both doors.

**m2. Very rarely the head builds a body that fails tier 3, where main refuses
the move.** Executed. Confidence: sure.

Two seen, both pyramids whose bend is under 30 ε over its length: 1 in 300
random pyramids, then 1 in a further 12,000 run to look for it. Moving the base
shortens the bend's edge, and the two walls are then in the band over what is
left of it: `MergeUndecidedAtRest`, `PlaneEqRead::Parallel`, margin 9.7e-9 and
9.9e-9 against a band of 1e-9..1e-8. The geometry is right, and the next
at-rest gate refuses it, so this is a late refusal and no wrong body.

**m3. "It stands off its walls as it did before" is not so where the corner goes
along an edge.** `planar_corner`'s doc (`replace_face.rs:5916`) and the PR body.
Executed. Confidence: sure.

The stored edge may itself lean off a wall that is stored off its corners, and
the corner then gains that lean. The most seen was 0.010 ε before and 0.542 ε
after, on a pyramid. The corner stayed within ε of every wall in every body I
checked. The sentence holds for the planes' solve, and should say so.

**m4. No row can tell which line an edge keeps.** `between_its_corners`.
Executed. Confidence: sure.

With the edge always run between its corners, all 6 rows of
`a_wall_bent_by_a_little_moves_with_its_solid` stay green, and so they do with
the trial cure. So the PR's sentence "keeps its section's own line where that
passes both corners" has no row, and M1 went unseen. The held edge's own gap
(5974) has none either: with the read removed, those 6 rows pass at 1e-9 and the
least ε, and so do the 84 rows of `topo` named below at 1e-9.

### NOTE

**n1.** A pyramid's tip with one side bent still refuses `VertexDisagreement` in
some moves where a point within ε of every plane exists, since the held ridge
would have to turn to it (89 of 7,545 moves at 1e-9). Main refuses these too.
Confidence: sure.

**n2.** `caps_line_of` (`boolean/vtxfac.rs:2869`) re-normalises each normal with
`UnitVec3::along`. Its doc says that this is bit for bit for a plane's stored
axis. At `Interval` it can widen an enclosure a little, and the doc does not say
so. By reading only. Confidence: likely.

**n3.** After a refused joint solve, `solve_corners` truncates `rooted` and
`solved` and not `planar` (`replace_face.rs:5889-5901`). I found no way for the
planar path to push and then refuse, so nothing is wrong today. Confidence:
likely.

## The claims

| | claim | result |
|---|---|---|
| C1 | the corner goes where the move puts it, no further off its walls | **falsified in part** (executed): m3, and m1 for two touching solids. Otherwise it stands: on bodies stored on their corners it lands within about 11 roundoffs over the walls' sine of a double-double solve, and no further off a wall than before, to 5e-5 ε |
| C2 | along the one edge that stays | stands (executed) for prisms and pyramids. Two staying edges and an edge nearly in the moving wall were met only as the random bodies gave them |
| C3 | refuses what has no answer, and builds nothing wrong | **falsified in the letter** (executed): m2. No built body had a wrong volume, a reversed edge or an edge that misses its vertex |
| C4 | the fall-back is main's | **falsified for parting by solid** (executed): m1. Stands (read only) for a curved wall at the corner: `plane_normal` answers `None` and main's path runs |
| C5 | the edge keeps its section's line where that passes both corners | **falsified** (executed): M1. The bound on both faces is asked at the two ends, and a line's distance from a plane is linear, so that is enough for its whole length (read only) |
| C6 | ordinary moves unchanged | **falsified** (executed): M1, for a wall off its corners. Stands for ordinary prisms on their corners: 29,580 moves, none lost, corners within 1.2e-12 of the body's size of main's |
| C7 | `NodeCapLine` follows exact arithmetic, and no Boolean changes | stands (executed). Over 1,000,000 near-parallel pairs, angles from 1e-11 to 1, the new cross ran the wrong way 0 times and the plain one 125,120 times. In 54 node rows of `sweep` the two readings gave the same results; the flattest pair of caps there had a sine of 0.135, so those rows do not test the change |
| C8 | a box answers as its members do | stands (executed), but for 3 reads. 150 `Interval` bodies at each of three ε: none that main built was lost, and the 1,685 corner sets built by both are as wide as main's. 15,405 member moves built, each corner inside its box to a rounding. At 1e-9 one body's box built where 3 of its member moves were refused, all at `EndpointStart` in the band |
| C9 | the rows can go red | in part (executed), below |

### C9: each plant, and what went red

"bent" is `a_wall_bent_by_a_little_moves_with_its_solid`, 6 rows, at 1e-9 and
the least ε. "topo" is the 84 unit rows of `offset_together`, `replace_face` and
the caps' line, at 1e-9.

| plant | caught by |
|---|---|
| planes solved in place of the staying edge | bent: `an_end_that_leans_moves_along_the_ridge` |
| corner solved absolutely, not as a move | bent: `a_wall_of_the_bend_moves_alone` |
| fall-back never taken (planted as a panic on a miss) | bent: `a_tip_of_four_planes_refuses_one_that_moves` |
| fall-back always taken | bent: `a_wall_of_the_bend_moves_alone`, `an_end_that_leans_moves_along_the_ridge` |
| plain cross at the caps' line | topo: `two_near_parallel_caps_line_runs_the_way_exact_arithmetic_says` |
| `between_its_corners` never acts | bent: `a_wall_of_the_bend_moves_alone` |
| concurrence not asked | topo: `a_corner_goes_along_the_edge_that_stays` and two more; no bent row |
| **edge always run between its corners** | **no bent row**; not run over topo |
| **held edge's gap not asked** | **none** |

## Against the row that it closes

`work/oneround/a-corner-of-near-parallel-planes-is-read-once-along-each-edge-and-the-readings-disagree.md`

- **SILENT.** The row's cure says that "an edge there runs between its corners".
  The code keeps the section's line where it reads as passing both. The PR body
  says so, and the row does not. That exception is where M1 is.
- **SILENT.** The row is about refusals, and the unit adds some of its own (M1).
- Reported: the general door changes too, and a bend of 40 ε over its length
  still refuses at 1e-9 and 1e-6.

## Style

Questions exercised: Q1 (copies), Q2 (comments doing the code's work), Q3 (rows
that cannot fail), Q4 (premises cited elsewhere). The first two below matter
most.

- **s1. Q1.** `replace_face.rs:6016` and `:5974`, against the edge certificate.
  The crate has two readings of "within ε": `ε − gap` on the band (true to 2 ε)
  and the gap on the band (true to ε). `within_eps_along`'s doc calls itself
  "the file's one reading", and its answer is handed to a check that uses the
  other. M1 is one case of this. Any place where the first reading decides what
  the certificate will see is the class. Confidence: sure.
- **s2. Q1.** `offset_together.rs:765` `carried_along` writes out
  `solve_planar_corner`'s conditioning loop and its concurrence loop a second
  time, over the same reads. Only the middle step differs: a quotient along a
  direction against `UnitVec3::meet`. The doc says that the planes, the arms and
  the reads are the other function's, and nothing holds them together.
  Confidence: sure.
- **s3. Q2.** `replace_face.rs:72-79`, `:5912` and `:5983` tell three stories of
  the edge. The module doc says that it "runs between its corners". The
  function's first sentence says the same, and its last one takes it back for a
  section that passes both. A reader of the module doc alone has it wrong.
  Confidence: sure.
- **s4. Q2.** `offset_together.rs:570`, `line_of_two_planes`: where `held`
  answers false it returns the carried line, which is already known to miss the
  end corner, and leaves the refusal to a later gate. The doc says when the new
  line is taken, and not that the other answer is a line expected to fail.
  Confidence: likely.
- **s5.** `replace_face.rs:5936` and `:5961`: `planar_corner` checks that every
  carrier is a line, drops what it learned, and matches again with an
  `unreachable!`. The check could hand the lines on. Confidence: likely.
- **s6.** `replace_face.rs:5957`: that the moved plane comes first in `around`
  is a comment here, and `carried_along` relies on it by position. Nothing
  checks it, and a change of order would divide by the wrong plane's sine.
  Confidence: likely.
- **s7.** `offset_together.rs:772-777`: "fewer than three planes" is two checks
  with one answer, a slice pattern and then `others.len() < 2`. One pattern
  would say it. Confidence: sure.
- **s8. Q3.** `a_wall_bent_by_a_little_moves_with_its_solid.rs:266`: the walls
  are stored 0 or 0.45 ε off. That is under the half ε past which two
  stand-offs can add to more than one, where
  `a-drafts-hole-test-adds-two-corners-stand-offs-and-refuses-a-body-within-eps`,
  filed by this same PR, found its class. Confidence: sure.
- **s9. Q4.** `a_wall_bent_by_a_little_moves_with_its_solid.rs:1`: the file's
  doc says that the prism is "shelled and drafted", and it now also holds the
  one-face offset's rows and a pyramid's. Confidence: sure.

## Rubric

- **Idiom and structure: 3.** The corner step is small and in the right place,
  but `carried_along` copies its neighbour's loops (s2) and two readings of ε
  meet (s1).
- **Test quality: 3.** Seven of the nine plants are caught, and each row's "Red
  where" is accurate for those I planted. The line that an edge keeps, and the
  held edge's gap, have no row (m4).
- **Doc and comment honesty: 3.** The PR body dates its counts and says what it
  did not find. It does not say that claim 4 covers only bodies on their
  corners, and two sentences promise more than the code does (m3, s3).

## What was executed, and what was only read

Executed, in a clone with my own probe and a switch for each plant:

- the 36 runs above, 274,219 moves, and the second seed of the M1 table;
- 12,000 pyramids for m2, and the touching solids of m1 at 1e-9 and 1.37e-12;
- 1,000,000 cap lines against double-double, and 54 node rows of `sweep`. One of
  the 54 is red with either cross:
  `a_pair_equal_to_within_the_band_escalates_on_the_partner_wall`, which has a
  row in `work/onecopy/` already;
- 150 `Interval` bodies at each of three ε;
- the plants: 11 switch settings over 6 rows at two ε, and 9 over 84 `topo` rows
  at 1e-9. The `topo` plants at the least ε were stopped after two settings
  (the head and main's code, both green), for time.

Only read: a curved wall at the corner; `Interval` in `caps_line_of`; the
author's counts for claim 4 and the 385 poses; the slow rows, which I did not
repeat. No seed or run was dropped. Before the trial cure of M1 I had tried one
other, the edge always run between its corners: over
three runs of 4,512 ordinary moves it lost 3, where the head lost 196.

## The row for M1

Red at the head (6 of 12) and on main (4 of 12), green with the trial cure, at
1e-9, 1e-6 and 1.37e-12. It goes in `crates/sweep/tests/`.

```rust
//! **Every wall of an ordinary prism moves, where one of them is stored off
//! its corners by less than ε.** Six equal sides, no two near parallel: the
//! wall's four corners are 0.9 ε from it, above it at one end and below it at
//! the other, which tier 3 and the at-rest gate admit. Red where an edge keeps
//! the section of its two planes although that section stands between ε and 2 ε
//! from a corner: the certificate asks the edge's end within ε of the vertex.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3, WorkAllowance};
use profile::test_support::bulge_loop;
use sweep::test_support::{corners, extruded, finished};
use topo::construction::{Construct as _, Rechart, Redescription};

const SIDES: u32 = 6;
const OFF: f64 = 0.9;

#[test]
fn every_wall_moves_where_one_is_stored_off_its_corners() {
    let (tol, up) = (Tol::witness(), Vec3::unit_z());
    let ring: Vec<(f64, f64)> = (0..SIDES)
        .map(|i| (std::f64::consts::TAU * f64::from(i) / f64::from(SIDES)).sin_cos())
        .map(|(y, x)| (x, y))
        .collect();
    let floor = RigidMotion::from_aim_and_reference(
        Point3::origin(),
        UnitVec3::along(up),
        Vec3::unit_x(),
        geom_core::test_support::StandIn::Reading,
        Band::linear(tol).unwrap(),
    )
    .unwrap();
    let plane = profile::SketchPlane::from_frame(floor);
    let mut body = extruded(plane, vec![bulge_loop(corners(&ring))], 1.0, tol);

    let walls: Vec<_> = body
        .faces()
        .filter_map(|(f, face)| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) => Some((f, *frame, face.sense)),
            _ => None,
        })
        .filter(|(_, frame, _)| frame.axis().dot(up).abs() < 0.5)
        .collect();
    assert_eq!(walls.len(), SIDES as usize);

    // The first wall turned about its level middle line, its top and bottom
    // edges then `OFF` ε from it.
    let (face, frame, sense) = walls[0];
    let level = frame.axis();
    let on = Point3::origin() + level * level.dot(frame.origin() - Point3::origin()) + up * 0.5;
    let normal = UnitVec3::along(level + up * (OFF * tol.eps() / 0.5));
    let charts = vec![Rechart::new(
        geom::Surface::Plane {
            frame: geom::Frame::new(on, normal.get(), frame.u_ref()),
        },
        face,
        sense,
    )];
    let specs = Redescription::keeping_curves(body.carried_redescriptions(&charts).unwrap());
    body.set_face_surfaces_describing(charts, &specs, tol)
        .unwrap();
    let body = finished("the prism", body, tol);

    let mut refused = Vec::new();
    for (i, &(wall, ..)) in walls.iter().enumerate() {
        for d in [0.1, -0.1] {
            let mut one = topo::Body::clone(&body);
            match topo::replace_face_offset(&mut one, wall, d, tol, WorkAllowance::ONE) {
                Ok(_) => topo::validate_geometric(&one, tol).unwrap(),
                Err(e) => refused.push((i, d, format!("{e:?}"))),
            }
        }
    }
    assert!(
        refused.is_empty(),
        "{} of {} moves refused: {refused:#?}",
        refused.len(),
        2 * SIDES
    );
}
```
