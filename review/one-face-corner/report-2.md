# Second read of PR 11955, after its fix pass

Head `1a7ac0fcbc6418513c78bac94089a1eff6d6896b`, read as
`14845b97bf1..1a7ac0fcbc6`; the fixes are `3fdb723392b` and `1a7ac0fcbc6`.
"Main" is main's corner code: this same tree with `planar_corner` and
`touching` switched off.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. The first read's MAJOR is cured: on bodies stored on their corners the
head loses no move that main builds, in 91,447. The fix that I would make before
it lands is R1, a small one: a move of several walls can be refused or built by
the order in which its walls are listed.

## Findings

### MINOR

**R1. Where several walls move, the corner goes as far as the first one listed
says, and the listing decides whether the move is refused.**
`crates/topo/src/replace_face.rs`, `planar_corner` (the arm
`&[wall, ref others @ ..]`). Executed. Confidence: sure.

`carried_along` divides the first moved wall's distance by its sine with the
edge. Where that wall runs close to the edge, a difference of `x` between the
walls' distances becomes `x` over that sine along the edge, and the other walls
then read as not agreeing. Take a pyramid on four base corners, where one moved
wall leans 0.026 off the staying ridge and is asked 0.4 ε less than agrees.
With the steep wall first the move builds. With the leaning one first it is
refused, `VertexDisagreement` by 15 ε. No walls there are near parallel. The row
is at the end.

Random pyramid tips, two to five walls moved along a staying ridge, the same
1,038 moves listed forwards and backwards:

| bodies, and how exactly the walls agree | 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| on their corners, to rounding | 3 | 0 | 23 |
| on their corners, to half an ε | 212 | 181 | 222 |
| up to 0.9 ε off, to rounding | 2 | 0 | 15 |
| up to 0.9 ε off, to half an ε | 261 | 229 | 270 |

Each number counts the moves that one listing builds and the other refuses.
Going by the wall that crosses the edge most steeply made every one of them 0.
The narrower rule depends on the order as well (3 and 21 to rounding, at 1e-9
and the least ε), so this is not new with the wider one. Main builds none of
what is lost here on bodies stored on their corners.

**R2. m1 is cured for two solids, and not for one solid that meets itself at a
corner.** `replace_face::touching`. Executed. Confidence: sure of the
behaviour, unsure how often it is met.

`touching` parts a group by solid, so two corners of one solid on one point are
still solved on all their walls at once. I joined the cube and the prism of m1
by a bracket, so that the two are one solid, and moved the cube a little aside
of the prism. In 38 of 600 moves at 1e-9, and 30 of 600 at the least ε, the
head builds the body with a corner away from its own walls' place, by up to
17 µm on a 1 m prism. It passes tier 3. Main puts no corner out of
place there: it refuses, since one solid cannot part. The doc says "two solids touch at a point", and
neither the doc nor the PR body says that one solid can.

**R3. No row holds `touching` in the general door.**
`a_cube_on_the_ridge_does_not_carry_the_prisms_corner`. Executed. Confidence:
sure.

With `touching` switched off the row goes red, and by `offset_planes_together`
alone. Asked in the other order, the general door passes it. There the prism's
ridge stays, and the wider rule alone keeps the corner on it. The general door
needs `touching` where the prism's own walls move too: with it off, 70 of 1,000
random touching pairs at 1e-9 put a corner out of place, and with it on, none.

### NOTE

**R4. m2 is commoner than its new row says.**
`work/oneround/a-moves-end-that-shortens-a-bend-is-read-in-the-band-at-the-next-gate.md`.
On the seed where I had counted 1 in 20,353 moves of slightly bent pyramids, the
head now builds 14 in 20,469 that fail tier 3. Most of them are moves that the
first head refused, as an in-band `Transversality`. Likely PR 11951's change to
near-parallel lines lets them through; I did not bisect it. It is still a late
refusal and no wrong body: none of the 274,233 moves below fails tier 3. The
row also says that main refuses both of its moves by `VertexDisagreement`. One
was refused by `VertexAgreement` in the band, and most of the new ones by
`CornerGraze`. Confidence: sure of the counts.

**R5. Removing the held edge's gap read changes no body, and it does change
what some refusals say.** In 29,743 moves with the old read put back, the same
moves built, to the same points. 93 were refused by another name, 75 of them as
`Op … EndpointStart` where it was `VertexDisagreement`. That names the edge's
certificate and no longer the corner. The PR body's "not one move came out
otherwise" holds for what is built. Confidence: sure.

**R6. Style, in the new text.** `replace_face.rs:74-82`: the module doc's new
sentence was not rewrapped, and one line runs past the rest.
`Corners` has two `impl` blocks in a row. Confidence: sure.

**R7. A correction to my first report.** Its C1 row says that no corner moves
further off a wall than before, "to 5e-5 ε", on bodies stored on their corners.
That was the one-face door at 1e-9. At the least ε, 300 m from the origin, it is
up to 0.71 ε, which is rounding. In the general door it is up to 0.99 ε, which I
take to be main's transports and did not trace. Both are the same at this head.

## The author's three statements

1. **The held edge's gap read fires and changes nothing.** So for what is
   built: see R5.
2. **The wider rule.** It does not put a corner anywhere that matters that the
   narrower one would not: where both build, the two places were within 1.3 ε of
   each other in 800 pyramids. What differs is what gets built. On 546 moves of
   two to five walls, on bodies stored on their corners:

   | rule | 1e-9, to rounding | 1e-9, to half an ε | 1.37e-12, to rounding | 1.37e-12, to half an ε |
   |---|---|---|---|---|
   | main | 402 | 195 | 251 | 144 |
   | narrower | 496 | 418 | 492 | 423 |
   | wider, as it is | 496 | 427 | 499 | 431 |
   | wider, by the steepest wall | 496 | 495 | 506 | 506 |

   **I would keep the wider one, by the steepest wall.** As it is, it also loses
   48 and 53 moves, in the columns of half an ε, that the narrower one builds.
   By the steepest wall it lost none there. It also keeps a corner on its ridge
   in m1's case without `touching` (R3). The row at the end tells the two rules
   apart: it is green with the narrower one and red as the code stands.
3. **Walls 0.9 ε off, "by design".** True for
   `an_end_that_leans_moves_along_the_ridge`, and only outwards. At 0.9 ε the 16
   outward moves are refused, by `SurfaceResidual` in the band, at 1e-9 and the
   least ε. The 16 inward ones build, and the row could hold them. I did not
   test the second row, the arcs at the ridge, which is not this unit's.

## The draw again

The same seeds and families, 36 runs of 700 bodies, and 274,233 moves:

| ε | moves | built now | built at the first read | main builds, head refuses | the same, first read |
|---|---|---|---|---|---|
| 1e-9 | 92,786 | 64,910 | 62,442 | 13 | 1,216 |
| 1e-6 | 85,089 | 59,720 | 57,492 | 18 | 1,141 |
| 1.37e-12 | 96,358 | 67,288 | 64,544 | 10 | 1,157 |

- **Lost: 41, all with a wall at least 0.5 ε off its corners**, and none of the
  91,447 on bodies stored on their corners. 38 are `SurfaceResidual` in the
  band and 3 are an edge's end. I traced one of the 3, a gap of 1.09 ε, and no
  choice of the edge's line that I tried saves it. Gained over main: 14,122.
- **Wrong: none.** No built body fails tier 3, turns an edge round, or has
  another number of corners than main's. The worst volume is 0.54 of
  `ε·size² + 1e-13·size³` from my exact one on bodies stored on their corners.
- **Touching solids**, 1,000 pairs at each ε, by each of the two doors: none
  lost against main, every corner at its own solid's place, and every result at
  tier 3. The general door builds 2,318 of 3,000 (main 1,948). The planar one
  builds 2,978 (main 2,760, with a corner out of place in 463).
- **Two to five walls moved with one edge that stays**, 25,704 moves at the
  three ε, half of them agreeing only to half an ε: 21,399 build, where main
  builds 10,215. 22 that main builds are lost, all `SurfaceResidual` and all
  with a wall off its corners. 19 of the built moves stand between walls that
  disagree by a little more than ε where I solve them by the three that fix the
  corner best; each passes tier 3.
- **Boxes**: 100 `Interval` bodies at each ε, none lost against main, the same
  widths, and 11,097 member moves all built and inside their boxes. The member
  refusals of the first read are gone.

## The first read's findings

| | now | what shows it |
|---|---|---|
| M1 | **cured** | none lost on bodies stored on their corners, and 41 in place of 3,442 off them. `every_wall_moves_where_one_is_stored_off_its_corners` goes red with the old gate put back |
| m1 | **cured for two solids**, by both doors; not for one that meets itself | R2, and R3 for its row |
| m2 | not cured, and filed | R4 |
| m3 | cured | the doc and the PR body now say that the corner gains the edge's lean |
| m4 | cured | `a_moved_edge_keeps_its_planes_line_where_it_passes_the_corners` goes red. The held edge's gap read is gone |
| n1 | as it was; main refuses these too | |
| n2 | as it was: the doc of `caps_line_of` is unchanged | |
| n3 | cured | `planar` is truncated with the others |
| s1 | cured for the line that an edge keeps; the other places are left and listed | below |
| s2, s5, s6, s7 | cured | `corner_resolves` and `on_every_plane` are shared, and the moved walls are a list of their own |
| s3, s4, s8, s9 | cured | |

**The class: a gap read as `ε − gap`.** I searched `offset_together`,
`offset_axial`, `offset_derive`, `offset_general`, `draft`, `shell` and
`replace_face` for the two functions that read it so. There are nine places, all
in `replace_face.rs`, and the PR body accounts for each one. None was left
unnamed. By reading only, and a gap written out by hand in another form would
have escaped the pattern.

## The plants again

"bent" is `a_wall_bent_by_a_little_moves_with_its_solid`, 9 rows. "every" is
`every_wall_moves_where_one_is_off_its_corners`, 2 rows. Each ran at 1e-9 and
the least ε, with the same result at both.

| plant | caught by |
|---|---|
| **new: the edge's line dropped**, every edge run between its corners | every: `a_moved_edge_keeps_its_planes_line_…` |
| **new: touching solids solved at once** | bent: `a_cube_on_the_ridge_…`, by the planar door only (R3) |
| **new: the corner does not follow the edge that stays** | bent: `an_end_that_leans_…` |
| the line kept by `ε − gap` | every: `every_wall_moves_…` |
| corner solved absolutely | bent: `a_wall_of_the_bend_…`; every: `a_moved_edge_keeps_…` |
| fall-back never taken (a panic on a miss) | bent: `a_tip_of_four_planes_…` |
| fall-back always taken | 4 of bent, 2 of every |
| concurrence not asked | bent: `a_tip_of_four_planes_…`, which did not catch it before |
| `between_its_corners` never acts | bent: `a_wall_of_the_bend_…`; every: `every_wall_moves_…` |
| the wider rule made narrow | **none**; the row below tells them apart |
| plain cross at the caps' line | not run again. `caps_line_of` and its row are the same text as at the first read, where the row caught it |

## Not done

The unit rows of `topo` were not run at this head: their build ended in an
error, most likely for want of memory, on a machine with two other reviewers,
and I did not start it again. So `a_corner_goes_along_the_edge_that_stays` and
the kiss rows of `offset_a_corner_kiss.rs` are read only. A curved wall at the
corner is read only, as before. Clippy and the workspace's rows were not run,
and the PR body says that it has not run them on this head either.

Before the draws of R1's table I ran the two rules with the walls' agreement
drawn at random (to rounding, to 0.45 ε, to 1.5 ε). That run is what showed the
loss, and it is not in the table. To 1.5 ε, where the walls do not agree, the
wider rule by the steepest wall builds more than either (195 against 148 and 144
at 1e-9) and loses 17 that the narrower one builds.

## The row for R1

Red at the head, and on main. Green with the narrower rule, and with the wider
one by the steepest wall, at 1e-9, 1e-6 and 1.37e-12. It goes in
`crates/sweep/tests/`.

```rust
//! **Whether two walls move does not hang on which is listed first.** A
//! pyramid's tip goes along one of its four ridges, whose two walls stay. The
//! other two move by what takes the tip there, one of them 0.4 ε less, which is
//! within what the walls may disagree by. One of the two leans 0.026 off that
//! ridge and the other crosses it. Red where the tip goes as far as the first
//! wall listed says: read off the one that leans, 0.4 ε is 15 ε along the ridge.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3, WorkAllowance};
use topo::test_support::meeting::{Pose, posed_pyramid};

#[test]
fn two_walls_move_whichever_is_listed_first() {
    let tol = Tol::witness();
    // The second base corner is beside the first, whose ridge stays.
    let base = [
        [1.0, 0.0, 0.0],
        [0.998, 0.04, 0.0],
        [-1.0, 0.5, 0.0],
        [-0.5, -1.0, 0.0],
    ];
    let tip = [0.0, 0.0, 1.0];
    let pose = Pose::turn("square", [0.0, 0.0, 1.0], 0.0, [0.0; 3]);
    let body = posed_pyramid(&base, tip, &pose, tol);
    let at = |p: [f64; 3]| Point3::new(p[0], p[1], p[2]);
    // The ridge to the first base corner stays, and so do the walls beside it.
    let along = (at(base[0]) - at(tip)).normalize();
    let walls: Vec<(topo::FaceKey, Vec3<f64>)> = body
        .faces()
        .filter_map(|(f, _)| match body.face_surface(f) {
            Ok(geom::Surface::Plane { frame }) => Some((f, frame.axis())),
            _ => None,
        })
        .collect();
    let (stay, go): (Vec<_>, Vec<_>) =
        (walls.into_iter()).partition(|(_, n)| n.z.abs() > 0.999 || n.dot(along).abs() < 1e-9);
    assert_eq!((stay.len(), go.len()), (3, 2));
    let leans = usize::from(go[0].1.dot(along).abs() > go[1].1.dot(along).abs());
    let run = 0.1;
    let asked: Vec<(topo::FaceKey, f64)> = (go.iter().enumerate())
        .map(|(i, (f, n))| {
            let short = if i == leans { 0.4 * tol.eps() } else { 0.0 };
            (*f, n.dot(along) * run - short)
        })
        .collect();
    for first in [1 - leans, leans] {
        let moves: Vec<topo::ChartMove<f64>> = [asked[first], asked[1 - first]]
            .into_iter()
            .chain(stay.iter().map(|&(f, _)| (f, 0.0)))
            .map(|(f, distance)| topo::ChartMove {
                faces: vec![f],
                distance,
            })
            .collect();
        let mut one = topo::Body::clone(&body);
        let band = Band::linear(tol).unwrap();
        topo::offset_surfaces_together(&mut one, &moves, band, tol, WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("the leaning wall first {}: {e:?}", first == leans));
        topo::validate_geometric(&one, tol).unwrap();
    }
}
```
