# Review of `oneround/torus-root-place` (PR 12435)

Head `abd7748c8f762621bbe252d4535eac07d92d1d5d`, base
`7be8f2974debb9b6bbbd0a2dbc543bec562418a2`.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. The place is right, at every scalar and every size tried, and the
certificate at an enclosure holds. What is to be mended is one search that can
run without end (behind the private door), a certificate that no row holds, one
row of `sweep` that is red at the least ε, and some text that the unit made
untrue.

Five MINOR, nine NOTE.

## Findings

### MINOR

**M1. The search can run for ever, and the argument that it ends is wrong there.**
`crates/geom-brep/src/curve_face/torus_place.rs`, `LineOnTorus::sought` and
`Told`. DEMONSTRATED through the private door, not reached through
`line_torus_roots`. Where the rate is exactly zero, or `off / rate` is not
finite, `Told::of` stores a step that is `NaN`, and the derived `PartialEq` then
makes the reading unlike itself. So `*end_told == here` is never true. With `lo`
and `hi` beside each other, the half is one of them for ever: "Where none is left
between them the half is an end itself, which reads as it did" is false at such a
place. Two of 400,000 windows drawn beside an exact tangency did it, each with a
line square to the axis, through it, one rounding under the tube's top. In
400,000 lines through the public door at each of three ε, drawn to hit that pose,
none ran on: at that pose the count reads a tangency first, so the search is not
entered. 74 readings was the most over one ray. DESIGN (`[failure]`, "Every search ends: never a
hang") is the rule, and today only the count's refusal, in another file, keeps it.
The row is below (`a_search_ends_where_the_rate_is_no_number`), red on this head.
Confidence: sure of the defect; likely that no caller reaches it.

**M2. No row holds the inclusion or the doubling, which are the certificate.**
`torus_place_rows.rs`, against `LineOnTorus::held`. DEMONSTRATED. With the
inclusion never asked (the answer given from the first `X`, or from the first `X`
after one doubling), and with `X` never doubled, all seven rows are green at all
three ε. The PR lists the faults that its rows catch and does not say that these
are caught by none. I tried to make such a row and could not: 71,472 members of
ordinary boxes and some 9,600 of boxes beside a tangency give no miss without the
inclusion, though the boxes answered rise from 773 to 1,199 of 1,363. Only about
6 boxes in 7,950 ever took a second `X`. So the inclusion refuses a third of the boxes near a
tangency, by an argument that is right, and nothing would show its loss. Say so
beside it, or find the row. Confidence: sure.

**M3. `a_body_releases_along_a_pull::rings_about_the_pull_interval` is red at the
least ε, and the PR says that no row's answer changes.**
`crates/sweep/tests/a_body_releases_along_a_pull.rs`, `rings_are_sharp`.
DEMONSTRATED (the author's finding, run again here): red at 1.37e-12, green there
with the quartic's root put back. The new answer is true (see "The releases row"
below). The row pins main's weakness through a threshold set by hand,
`eps() > 1e-11`, whose stated meaning, "whether where a line meets a torus is
enclosed to less than ε", is what this unit changes. The body's list of runs
leaves the slow set of `sweep` out, and its sentence "So no row's answer on a body
changes" is to be corrected. Confidence: sure.

**M4. A refusal that a narrower box would settle ends as a graze.**
`crates/topo/src/solid_contain.rs`, `torus_crossings`, and `RayFault::Graze` in
`ray_walk.rs`. BY-INSPECTION. `Unparted` and `Reach` now come out of
`line_torus_roots`, and the ray lane's last arm turns both into `Graze`, which is
documented as a reading that is the same at every member. Neither is: both are
about a box that is too wide. That is the open row
`a-ray-whose-quartic-did-not-settle-ends-unread-so-beside-a-sliver-its-escalation-reads-terminal`,
and this unit gives it two more ways in, and far commoner ones, without a word
there or in the PR. It costs certified mass and gives no false answer.
Confidence: likely.

**M5. Text that the unit made untrue.**
`crates/topo/src/solid_contain.rs:3547` still says that a torus's crossing is
charged "the moving back of the depressed quartic's root". No root is moved back
now. `line_quadric.rs:180` still says that a torus's roots "are its quartic
ladder's". `roots.rs`, `Unsettled::Reach`, lists what gives it and names no line
against a torus, though `held` gives it far oftener than it gives `Unparted`
(3,708 against 2,201 in one draw). And the PR names one new refusal, where its
callers meet two. Confidence: sure.

### NOTE

**N1. At a point scalar the place that is answered is never looked at.** `held`
returns the Newton step with no check that it is finite or in its window, so
"ascending" in `crossings`' doc rests on the count having kept tangencies away. In
windows drawn beside an exact tangency about 100 of 400,000 came back out of
order, and one root at 7e14. None did through the public door, in 125,000 poses
checked at the least ε. Confidence: sure.

**N2. `a_boxs_root_holds_every_members_crossing` can be made red, in another
shape.** It moves all fourteen numbers at once and draws members inside the box.
The widths then add up to far more than the bend between the place and a crossing,
and hide it. With the rate read at the place alone, none of 545 such boxes missed
a member, and 174 of 1,115 did where only the radii moved, 6 of 685 where only the
line did. The row below moves one thing at a time and stands at the corners: green
on this head, red under that fault at all three ε. Confidence: sure.

**N3. `X` is refused where it would leave its window, and is not cut to it.**
`held`'s argument needs only that the answer lies inside `X`, so an `X` cut at the
window's ends would do as well. Beside a tangency, where the window is as narrow
as the pair, main answered 9,556 wide boxes of one family and this head 3,647 of
them, the rest being refused in two ways. I know of no body that this costs, and
a narrower box settles each. Confidence: likely.

**N4. "Up to 18 ε at 300 m" is the author's draw and no bound.** The place along
the line is good to a rounding over the sine, as the doc comment says. At the
least ε, on rings up to 300 m, I found 271,000 ε along the line (4e-7 m), at a sine
of 1e-7. The point is on the tube to 0.5 ε all the same. Quote the rule and not the
number. Confidence: sure.

**N5. The two signs and the inclusion are read off the ends, in code generic in the
scalar, and nothing of them is on the record.** DESIGN's record asks that a sign be
decided by `Decide`, and the README's DL5 that a read which makes a certificate be
closed to a dual. Other places here read `structure_ends` the same way, and the PR
says plainly that nothing is recorded, so I read this as a question for the record's
owner and not as a break. What is lost is that `Unparted` and `Reach` carry no
margin, so no one can say how much narrower the box must be. Confidence: unsure.

**N6. The text in PR 11880 that links the row closed here.** That PR's
`solid_contain/torus_ray.rs` and `along.rs` carry *Not yet* marks that point at the
row, and a merge will not show them. The PR body names only the conflict in
`quartic.rs`. Confidence: sure (read at `28263d57a4a`).

**N7. Siblings disagree on what a count that failed is.** In `torus_crossings`,
`CountDisagrees` blocks the ray and `Unparted` grazes it. Both say "the quartic
counted and its roots do not bear it out". Over a box the difference is right; at
`f64` `Unparted` would be a wrong quartic, and a graze hides it. None was met at
`f64` in 1,470,000 lines. Confidence: unsure.

**N8. A body still reads wrong at the least ε, by the count and not by the place.**
DEMONSTRATED. A ring cavity of R 300 m, 12 to 60 ε under a flat face of its block,
turned a little, and points in the cavity at least 12 ε from its wall: at 1.37e-12,
`point_in_solid` says `In` for 148 of 9,000 at R/r 1e3, 3e3 and 1e4 (4, 56 and 88).
With the quartic's root put back it is 300. I asked the door at each: in all 148 the
first ray is refused as a tangency, and the second, along the ring's axis, is
certified a miss where it crosses the tube twice. The 152 others, which the place
caused, are all gone. None is wrong at 1e-9 or 1e-6, nor at R 1.5 m. So this unit is
half of the mend here, and the rest is the row that the PR names under "What stays".
That row says on main that the misses are in the band and are no wrong answers; the
author's later branch for the count already says otherwise, and this is a body for
it. Confidence: sure.

**N9. The unit's commits carry the co-author trailer.** The PR body says so. Nothing
to do. Confidence: sure.

## The releases row (asked for during the review)

**Is the refutation true? Yes.** The rings are (R 1, r 0.3) at height 0 and
(R 1.4, r 0.2) at height 0.8, pulled along their axis. Seen from above the first
covers the radii 0.7 to 1.3 and the second 1.2 to 1.6, with air between, so the
body does not release either way. The witness by hand: at x = 1.284911, z =
−0.00625 the radius is 1.284926, the first ring's top is at √(0.09 − 0.284926²) =
0.0939, which is what the witness says, and the second's underside at 0.8 −
√(0.04 − 0.115074²) = 0.6364, with air between. `release.rs` refutes only on a
witness whose every step is decided, and the row's `holds_up` reads it against the
material.

I moved the second ring's radius across the true limit, which is 1.5, at
`Interval`:

| second ring's R | truth | this head, 1.37e-12 | quartic's root, 1.37e-12 | this head, 1e-9 |
|---|---|---|---|---|
| 1.3, 1.35 | does not release | refuted, refuted | open, open | refuted, refuted |
| 1.4 (the row) | does not release | refuted, open | open, open | refuted, refuted |
| 1.45, 1.499 | does not release | open, open | open, open | refuted, refuted |
| 1.501, 1.7 | releases | proven, proven | proven, proven | proven, proven |

No answer is on the wrong side of the limit. `f64` gives the truth in every cell,
with either root.

**Does the mended row still go red on what it was written for?** On a false
answer, yes: "neither proves", with `holds_up` on any witness, is the guard, and it
stays. On a lost answer, yes at `f64` and above 1e-11, where `Refuted` is still
wanted both ways. Below 1e-11 at `Interval`, no: "refute or stay open" passes with
both open, which is main's answer, so the gain of this unit would have no row. Two
ways to hold it: want at least one of the two refuted there, or take the second
ring at R = 1.3, where both directions refute at the least ε with this head and
neither does with the quartic's root. The comment on `rings_are_sharp` has to go or
be restated either way.

## The claims

**C1, a place is on the tube: stands (executed).** 270,000 poses, 90,000 at each of
three ε, in nine families (generic, near and exactly square to the axis, near and
exactly parallel to it, in and near the ring's plane, grazing across the tube,
grazing along the ring), R 1e-3 to 900 m, R/r 1.01 to 1e6, lines up to 1.7 km out.
The oracle is mine, at 126 digits, and shares nothing with the author's. With `L` =
|q − c| + |t| + R and `u` a rounding:

| ε | roots | worst off the tube | worst along × sine | worst along, not grazing |
|---|---|---|---|---|
| 1.37e-12 | 134,824 | 2.32 uL, 0.49 ε | 2.32 uL | 3.6 ε (sine 0.022) |
| 1e-9 | 118,212 | 7e-4 ε | 2.43 uL | 5e-3 ε |
| 1e-6 | 121,590 | 5e-7 ε | 2.36 uL | 5e-6 ε |

With the quartic's root at 1e-9 the same draw is up to 122 ε off the tube.

**C2, each crossing once: stands (executed), with the count taken as given.** No
root twice, none that is no crossing, all ascending, at every ε. No window held
three. The count itself was short 53 times in 90,000 at the least ε and 2,282 in
35,257 of a draw made for it, always "none" where there are two, and never at 1e-9
or 1e-6. That is the row `line-torus-coefficients-lose-a-shallow-crossing-to-their-formation`.

**C3, the search ends: falsified as argued (M1); soon, stands (executed).** At most
74 readings over one ray at `f64` and 28 at `Interval` on real poses; 139 in windows
drawn beside exact tangencies that did end. The author says 50.

**C4, the enclosure holds the crossing at every member: stands (executed, and the
argument worked by hand).** By hand: for a member, φ(t) = c − g(c)/s(t) with s(t)
the mean rate from t to c is continuous on `X` and takes it into `found` ⊂ `X`, so it
has a fixed point, which is a crossing; the window's signs and the count make it the
only one in the window; a rate that straddles zero divides to nothing certified and
is refused; and the second reading met with the first, `over − g(over)/g′(over)`,
holds the crossing since g is zero there. So both hold one real number and their
meeting does. Executed: 118,556 enclosures against 1,069,656 members, half at the
box's corners, 0 misses. On boxes beside a tangency (the widest in width against the
pair's gap) some 31,000 more against 318,000, 0 misses.

**C5, the tangent is the crossing's own: stands (executed).** 30,000 poses at each ε
with a tangent on every number. `Dual64`: worst relative error 2e-3, at a sine of
7e-7, which is the pose's own condition; 5e-6 and 1.5e-8 at the coarser ε. Dual over
`Interval`: 146,484 tangents, 0 outside.

**C6, the record: read only.** N5.

**C7, `Unparted` is met only over a box and is a kernel limit: stands (executed) for
the first half.** At `f64` never, in 1,470,000 lines. Over boxes as wide as a point,
once. Over wide boxes, 28 in 40,000 of the plain draw and about a quarter beside a
tangency. It is classed `Refusal::Unsettled` and not a limit, which is right, since a
narrower box settles it. Callers (read): `solid_contain` grazes (M4); `line_method`
leaves the whole window unsettled; `spiric_plane` gives `MeetFault::Unsettled`;
`release.rs` takes it as showing nothing; `ring_path`'s arm is never met. No body was
found that main builds and this head refuses.

**C8, the callers: stands (executed), for the place.** I looked for two crossings taken
in the wrong order where a shallow one is off by more than the charge
`rounding_charge(|t|)`: 30 bodies of each of ten ring sizes, 100 points each, at three
ε, in a ring cavity whose flat neighbour is 12 to 60 ε past it. No wrong answer came
from the place or the order. 148 came from the count (N8). Read: the charge bounds
the place along the line only away from a shallow crossing, since the error there is
a rounding over the sine; but where a crossing is shallow its neighbour in space is
as much further along the line, which is why none was found. PR 11880 takes the
charges away and orders by the surfaces themselves, which asks that a root be on its
carrier to a rounding. C1 says that it now is.

**C9, the rows can go red: falsified for the certificate's heart (M2).** Each fault
was switched in at run time, all seven rows run at all three ε:

| fault | rows that went red |
|---|---|
| none | none |
| the quartic's root put back | `a_line_beside_a_tangency_is_answered_by_its_crossings`, `a_root_is_on_the_torus_and_its_enclosure_holds_the_crossing`, `a_box_wider_than_its_pair_stands_apart_is_refused` |
| the windows' signs unread | `roots_that_part_no_crossings_are_refused`, `a_box_wider_than_its_pair_stands_apart_is_refused` |
| the windows parted at the roots | all seven |
| `X` never doubled | **none** |
| the rate at the place alone | `a_root_holds_the_crossings_of_every_tube_radius` |
| the tangent lost | `a_roots_tangent_is_its_crossings` |
| the inclusion not asked | **none** |

## Against the row that the unit closes

`a-lines-root-on-a-thin-ring-is-placed-tens-of-epsilon-off-its-crossing` asked that
the place be read on the distance itself, that `q̂` be dropped nowhere from it, and
that the enclosure be shown to hold the crossing. All three are met. Deviations:
the count is still the quartic's (reported); two refusals and not one come out of the
door (SILENT, M5); an answer on a body changed (SILENT, M3).

## Rows worth keeping

Both go in `torus_place_rows.rs`. The first is red on this head (give it a limit when
it is tried: it runs on). The second is green, and red with the rate read at the
place alone.

```rust
/// **The search ends where the rate is no number.** The line is a rounding
/// under the tube's top, through the ring's axis: over the core circle the
/// distance's rate is exactly zero, so Newton's step there is no number and
/// the reading is unlike itself. Runs on for ever where the search waits for
/// a reading to come round again.
#[test]
fn a_search_ends_where_the_rate_is_no_number() {
    let on = super::torus_place::LineOnTorus::new(
        Line {
            origin: Point3::new(-45.08698929409595, 0.0, 6.79557510123774e-8),
            dir: UnitVec3::<f64>::exact_x(),
        },
        Line {
            origin: Point3::origin(),
            dir: UnitVec3::exact_z(),
        },
        (60.06495631729976, 6.795575101237741e-8),
    );
    let near = [105.15194554343995, -14.977967091159563, -14.977966955248057];
    let Some(Roots::<f64, 4>::Certified(near)) = Roots::of(&near) else {
        unreachable!("three places")
    };
    let _ = on.crossings(&near);
}

/// **A root over a box holds each member's crossing where one thing moves at a
/// time**, at the box's corners. Where every number has a width, their sum is
/// far more than the bend between the place and a crossing, and hides it. Red
/// where the rate is read at the place alone.
#[test]
fn a_boxs_root_holds_the_crossings_of_each_part_that_moves() {
    let mut rng = Rng::from_seed(31);
    let mut answered = [0; 3];
    for i in 0..240 {
        // The tube's radius, the ring's, or the line along one axis.
        let moves = i % 3;
        let pose = drawn(&mut rng, (1.5, 3.0), false);
        let wide = pose.radii.1 * rng.log_uniform(1e-3, 1e-1);
        let at = |x: f64, of: usize| {
            let wide = if of == moves { wide } else { 0.0 };
            Interval::from_bounds(x - wide, x + wide)
        };
        let (mut boxed, torus, _) = pose.boxed(0.0);
        let radii = (at(pose.radii.0, 1), at(pose.radii.1, 0));
        boxed.origin.x = at(pose.line.origin.x, 2);
        let Ok(held) = read(boxed, torus, radii) else {
            continue;
        };
        answered[moves] += 1;
        for _ in 0..4 {
            let mut member = pose;
            let by = if rng.unit() < 0.5 { -wide } else { wide };
            match moves {
                0 => member.radii.1 += by,
                1 => member.radii.0 += by,
                _ => member.line.origin.x += by,
            }
            for h in &held {
                let middle = 0.5 * (h.lo() + h.hi());
                let t = member.crossing(middle).unwrap().hi();
                assert!(h.lo() <= t && t <= h.hi(), "{moves} {member:?}: {t} off {h:?}");
            }
        }
    }
    assert!(answered.iter().all(|&n| n > 15), "{answered:?}");
}
```

For the count's row, in `sweep`'s `a_point_beside_a_thin_ring_reads_outside_it.rs`:
red at 1.37e-12 on this head by the count (56 of 3,000). Cut down here from the probe
that was run over ten ring sizes; the shape below was not compiled by itself.

```rust
/// **A point in a ring cavity reads outside the body**, where the cavity's wall is
/// a few tens of ε under a flat face, and a ray along the ring's axis crosses it twice.
#[test]
fn a_point_in_a_ring_cavity_by_a_face_reads_outside() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    let (major, minor) = (300.0, 0.1);
    let plain = ring((major, minor), tol);
    let mut rng = Rng::from_seed(77);
    for _ in 0..30 {
        let face = major + minor + eps * rng.range(12.0, 60.0);
        let mut body: Body<f64> = brick(
            (-2.0 * major, 2.0 * major),
            (-major, major),
            (-2.0 * major, face),
            tol,
        );
        let solids: Vec<_> = body.solids().map(|(key, _)| key).collect();
        topo::insert_voids(&mut body, &solids, plain.clone(), &void_evidence(&plain)).unwrap();
        let sign = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let by = sign * rng.log_uniform(1e-8, 1e-2);
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), by);
        let body = placed(&body, &turn, tol);
        for _ in 0..100 {
            let deep = (eps * rng.log_uniform(12.0, 1e9)).min(1.9 * minor);
            let round = rng.range(-1.0, 1.0) * 3.0 * ((2.0 * deep / major).sqrt() + by.abs());
            let far = major + minor - deep;
            let q = turn.transform_point(Point3::new(far * round.sin(), 0.0, far * round.cos()));
            let got = topo::point_in_solid(&body, q, band, tol).unwrap();
            assert_eq!(got, SolidContainment::Out, "{} ε deep", deep / eps);
        }
    }
}
```

## Style

Exercised: Q1, Q2, Q3, Q4, Q5 and Q7. Not Q6 beyond the deviations above, and not Q8.
The two that matter most are S1 and S2. The class is **a premise held in another
file**: the search's end, the order of the roots and the row's threshold each rest on
something that no line here says or checks.

- **S1** (Q5, sure). `torus_place.rs:163`, "It always ends." A flat sentence over a
  comparison of floats that can be `NaN`; M1 is what it hides. The three ways of
  stopping (`None`, a repeated reading, `next == at`) are each argued in prose and
  none is a bound in the code.
- **S2** (Q3, sure). `torus_place_rows.rs:218`. A row that its own author could not
  turn red stands beside the ones that can, under the name of the property that
  matters most. The PR says so, the row does not. N2 has a shape that can fail.
- **S3** (Q4, sure). `crates/sweep/tests/a_body_releases_along_a_pull.rs:50`. A
  threshold in a test that says how good the kernel is ages with each mend of the
  kernel, and `turns_are_sharp` above it is the same number for another reason.
- **S4** (Q1, likely). The distance to a tube, √((ρ − R)² + z²) − r, is now written
  generically in `topo`'s `torus_elevation` (`solid_contain.rs:1832`) and in
  `LineOnTorus::standing`, and in squared forms in `pcurve_cache/projected.rs:3427`.
  The one here adds the rate. Nothing says that they are one formula.
- **S5** (Q1, likely). PR 11880's `TorusRay` also parts a line by the torus's roots
  and reads sides between them. After both land there will be two readings of the
  same windows, in two crates.
- **S6** (Q2, likely). `torus_place.rs:150` to `:171` and `:216` to `:232`: the
  comments on `sought` and `held` are about as long as the code, and the one on
  `sought` explains each branch of a loop whose state is four mutable values.
  `outside` decides by `inside != outside`, which takes a moment to see is there for
  an interval with both false, and for a `NaN`.
- **S7** (Q7, unsure). `held` takes the same name as the `Vec` of its answers in
  `crossings`, and as the verb in the module's own text. `told`, `Told`, `at_lo` and
  `end_told` are near one another too. I read the loop three times.
- **S8** (Q7, unsure). `before.map(|side| !side)`, with `before` always `Some`: an
  `Option` is made so that one comparison may be written once.

## Rubric

- **Idiom and structure: 4.** One module, one door, a private type, and the search
  kept apart from what is claimed. Points off for a loop whose end is argued and not
  built.
- **Test quality: 3.** An oracle in double-double, and a fault named per row. But two
  faults at the heart of the certificate turn nothing red, and one row cannot fail.
- **Doc and comment honesty: 4.** The argument in `held` is right and is said in
  full, and the PR names its own weak row. "It always ends" is not so, and "no row's
  answer on a body changes" turned out wrong.

## What was executed, and what was read

Executed on this head, with my own switches and never committed: 270,000 and
1,200,000 lines at `f64` and the same 270,000 at `Interval`; 120,000 wide boxes of a
plain draw and 120,000 beside a tangency; 90,000 dual poses; 400,000 windows drawn
beside exact tangencies; the seven rows at three ε under no fault and eight; my two
rows at three ε; the releases row at the least ε with and without the quartic's root,
and the seven-pose table above at two ε; 30,000 points in ring cavities at each of
three ε, with and without the quartic's root (6,000 of those at 1e-6, in the thinnest
1.5 m rings, were refused with either).

Read only: C6, the callers in `line_method`, `spiric_plane`, `release.rs` and
`ring_path`, `RayFault`'s documentation, PR 11880 at `28263d57a4a`, and every row
outside those named. The author's slow sets were not run again.
