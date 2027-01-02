# Review of `oneround/torus-root-count` (draft PR 12486)

Head `d39961d1ba0c2fb9a00157f0206b87aee3edc531` against base
`d3c6d7da3858283a6bad39f02db6e511d9103fc6`. One full review.

## VERDICT: APPROVE-WITH-FIXES

Finding 1 is to be fixed before the merge. The count, which is what the unit
is for, held everywhere it was tried: 7.4 million lines and 3.7 million
members of boxes against an exact count, and none wrong. What fails is a
crossing's *place*, at a point scalar, in a rare pose that main refuses.

## Findings

### 1. MAJOR: a crossing at `f64` can be placed far off the torus. DEMONSTRATED

`crates/geom-brep/src/curve_face/torus_place.rs`, `LineOnTorus::held`.

Where the line goes through the tube near a place where `D′` and `D″` are both
about zero (an end of the concave stretch, with the tube's surface there), `g′`
at the crossing is a rounding. The search ends well, within 5e-6 m of the
crossing. Then `held` takes one more Newton step, `c - here.off / here.rate`,
and divides a rounding by a rounding. At a point scalar the step is returned if
it is in the window, and nothing reads whether it is nearer. The worst answer
found is 0.167 m along the line from the crossing, and 3.4 mm off a tube of
0.75 m on a ring of 1 m. **Main refuses it** (`Unsettled(Tangency)`), so the
silent wrong place is new here. The door's contract says each place is on the
line and the torus to a rounding.

- It is rare. Of 2,702,737 lines answered, all of them drawn at this pose, 17
  are more than 1e-10 m off the tube at ε = 1.37e-12. The same 17 come back at
  the same bits at 1e-9 and 1e-6, and main refuses all 17 at all three. In the
  family of lines drawn at the pose by a second generator the worst at 1e-9 is
  5.3e-8 m off, 53 ε.
- The count, the order and the way through the tube stay right. An enclosure is
  not touched: there the inclusion is shown or refused.
- I have no wrong body to show for it. The place is read by an edge against a
  torus, by the spiric against a plane, by the release check, and by a ray,
  which asks the face's region at it.

Command and output (a bin over the door, its oracle an exact Sturm count with
halving):

```
$ CAD_TOLERANCE_EPS=1.37e-12 worst 3000000 7
off -3.424526259054539e-3 (2499654204 eps), R 1; search ends at -1.8128876734095571
where g = 1.1102230246251565e-16, g' = -6.638984460543895e-16;
answered t = -1.6456598343894004 ; the crossing is at -1.8128823037537176
```

The row `a_crossing_where_the_rate_is_a_rounding_is_on_the_tube` below holds
the pose by its bits. It is red on this head at 1e-9, 1.37e-12 and 1e-6.

A fix was tried: keep `c` where `|g|` at the step is larger than at `c`. It is
green on the row, and on 900,873 more answered lines it leaves none off the
tube, against 6 without it. But it drops a dual's tangent, by my reading, and
`a_roots_tangent_is_its_crossings` goes red, so the fix has to keep the tangent
of the step or refuse. Confidence: sure.

### 2. MINOR: no row holds `Mark::clear`, the condition that the box's count stands on

`torus_turns.rs`, `Mark::clear`; `torus_turns_rows.rs`. With `clear` made to
say yes wherever `D′` has one sign at both places, all 14 rows of the two files
and the door's stay green at 1e-9 and 1.37e-12. So they do with its falling
half or its rising half alone made so. The PR body says that *the bend's part*
has no row; in fact no part has. I also found no box that is *answered* wrong
without it, as the author did not, so this is about the proof and not about a
known wrong answer. But the claim the module makes, that every member's turns
are in the stretches, is false without it, and can be tested there:
`every_members_turns_are_in_the_stretches` below goes red without `clear` and
without its rising half. Confidence: sure.

### 3. MINOR: `ends_clear` has a row, and the PR says that it has none

`torus_turns.rs`, `LineOnTorus::ends_clear`. The body says that no box was
found that goes wrong without it. One is easy to write: a line beside the ring,
its origin free to move *along* it by more than the clear range. Without
`ends_clear` the door answers a miss, and the member at the end of the box
crosses twice. With it the box is refused. The row is
`a_box_that_carries_the_tube_past_its_ends_is_no_miss` below: green on the
head, red without the condition, at each ε. Confidence: sure.

### 4. MINOR: an argument elsewhere still rests on the quartic's wide band

`crates/geom-brep/src/curve_face/spiric_plane.rs:45`, the module's argument
that no oval inside the band is answered. It says that a graze "has a
near-double root the ladder reads in its own band
(`depressed_quartic_roots`, as wide as `√(K·ε·lever)` in root separation), so
the ladder has refused before". There is no ladder behind that door now, and
the band is ε across the tube. By my reading the conclusion still holds, since
an oval within ε of the line is a turn within ε of the tube, and that is now
refused directly. But the reason given is no longer true, and the measurement
beside it ("across 1726 leans") was of the old door. Confidence: sure of the
text, likely of the conclusion.

### 5. MINOR: a post that clears a ring's hole by 1 to 9 ε built on main, and is refused now

`line_torus_crossings`, through the edge against a torus. The PR's table says
"all refused" of lines within 9 ε, and names no body. On the ordinary ring of 2
by 0.5 m main answered 5,342 of 8,000 such lines at 1e-9, every one rightly, and
the head answers none. In bodies: a square post in the hole of a ring, its
corners 1, 3, 5 or 9 ε clear, was built by main in a union and in a cut, and
now refuses with `TorusRoots` (`CurvedPierceEscalated`). A person draws the
exact fit, which both refuse, or a real clearance, which both build, so I do
not expect one to meet it. It is what the band asks for. The PR body should say
it. Confidence: sure.

### 6. NOTE: a refusal up to 10.04 ε on a 300 m ring at 1.37e-12

16 of 8.7 million lines were refused just past the band, all at 10.02 to
10.04 ε, all on rings of about 300 m: the distance there rounds by 5e-14 m.
It is a refusal, and inside the admission rule's allowance. Confidence: sure.

### 7. NOTE: a closed row's text says P1 and its front matter P0

`work/oneround/line-torus-coefficients-lose-a-shallow-crossing-to-their-formation.md`
says "raised to P1" in its body and `priority: P0` at its head, and the PR body
says P0. Confidence: sure.

## The claims

| claim | result |
|---|---|
| C1, the argument | stands (read only) |
| C2, the count at a point scalar | stands (executed) |
| C3, every member's turns are in the stretches | stands (executed) |
| C4, one crossing in each window, and the search ends with it | **falsified at a point scalar in its last words** (finding 1), stands at an enclosure (executed) |
| C5, the readers | stands (executed on grooved and ridged rings, the rest read) |
| C6, what is refused now | stands, with findings 5 and 6 |
| C7, the rows that moved | stands (read only) |
| C8, the rows can go red | in part (findings 2 and 3) |
| C9, the eleven rows closed | stands (read only), with finding 7 |

**C1.** Derived again by hand: `D″ = 1 − RV²/ρ³`, one concave stretch at most,
three turns at most, each within `R` of the centre's nearest point, one
crossing at most between two. The corner at the axis (`V = 0`, the concave
stretch a point, the greatest there, and outside since `R > r`), the line
parallel to the axis, the line in the ring's plane and `V² = R²A³` (convex
throughout) all come out as the module says.

**C2.** An oracle of my own: a Sturm chain on the quartic, in exact integers of
the `f64` inputs. Twelve families of lines, 250,000 each at each of the three ε
(anyhow, near a touch, at an inflection, the concave stretch about to close,
nearly closed rings past the axis, parallel, in the plane, starting on the tube
and on the axis, nearly parallel, starting far away, touching along the ring):
7,359,364 answered, 0 wrong counts, 0 windows with another number of crossings
than one. 1,309,964 refused, 16 of them past 10 ε (finding 6). A second draw at
inflections, 2 million at each ε: 1,764,048 answered, 0 wrong.

**C3.** Read: the count stands on `clear`, `gap`, `leans_one_way`,
`ends_clear`, `off_over` and `bends_up` alone. What `Shape` and `seeds` say of
the middle member is a guess, and a seed that is lost leaves a wider stretch or
no gap. `clear`'s two cases cover the members that have no concave stretch and
the ones through the axis. Run: 210,923 boxes in ten families at the three ε,
each at up to six widths, with the member that is worst for the claim looked
for by climbing. 1,136,489 sets of stretches, 0 members with a turn outside
them. 622,206 boxes answered, 3,733,236 members counted exactly, 0 wrong, 0
crossings outside their enclosure. The probe can see a fault: with `clear`
always true, or either half of it, it finds turns outside, and with the seed at
a still end dropped it finds wrong counts. A dual: I read that its value is its
base's, and ran only the rows.

**C4.** The search ends by what it loops on, and the sweeps saw no window with
two crossings or none. At an enclosure the inclusion is a proof, and none
failed. At a point scalar see finding 1.

**C5.** One reader takes a place in the list, `ray_crossings` in
`solid_contain.rs` (`Cross::Root(k)`, `ordinal`). Two faces of one torus read
the same whole line by the same inputs, so they agree however the door counts.
Run: rings of 1 by 0.3, 30 by 0.3 and 1 by 0.99 m, each with a narrow groove
turned round the outside, or a narrow ridge left between two wide cuts (6 and
10 faces; the small feature 0.02 to 0.0004 of the tube's radius), and points
whose schedule ray passes within 12 ε of an edge of the small face: 44,022
points at the three ε, 0 wrong and 0 refused, on the head and on main alike.
A caller that took a refusal before and takes an answer now walks it as any
other; I saw none that read the refusal as a fact.

**C6.** The author's 20 refusals were not rebuilt one by one. In my draws every
refusal past 10.04 ε had its *other* turn, or the axis corner, in the band,
which is the author's explanation. Lines that pass by 1 to 9 ε are in finding 5.
Built with a brick and a ring (198 unions and cuts at each of 1e-9 and 1e-6,
head against main): a square post standing in the ring's hole with its corners
1, 3, 5 or 9 ε clear of it builds on main and is refused now, in all 24 such
cases at each ε. An edge exactly at the tube is refused on both, as is one under
the ring or beside its outside in the band. On the thin ring (1.5 by 0.05) a
post 12 ε *into* the tube was refused and builds now.

**C7.** `a_torus_section_read_square_…` at `h = 0` took only a refusal. It now
takes a build too, where its faces, loops, names, holdings and volume are the
square cut's. It still goes red for a wrong or misnamed body, and no longer for
a build in itself. That a face read square *refuses* is still held off the
centre, at `h = 0.2`. The pin that left `section_cert_touch_doors_rows` was of
the silent miss, which is cured. `torus_predicate_rows.rs` lost its rows of the
quartic's own numbers, which went with it, and the lane's coefficients moved to
`quartic.rs`. Two of its rows got stricter, from "two or no count" to "two".
I found no check that went and that nothing else makes.

**C8.** Planted in a copy, the 14 rows of `torus_turns_rows`,
`torus_place_rows` and the door run at 1e-9 and 1.37e-12, the same result at
both:

| plant | caught by |
|---|---|
| the sign at the second of two near turns flipped | `a_line_past_the_band_from_a_touch_is_counted_exactly`, `a_boxs_count_is_every_members` |
| the side read in `D`, not metres | `a_box_as_wide_as_its_line_is_deep_is_refused`, `a_line_past_the_band_…`, `a_touch_is_no_count` |
| a still end of the concave stretch left out | `a_line_that_a_member_leans_into_…`, `a_pair_of_turns_that_some_members_have_…`, `a_boxs_count_is_every_members` |
| `near`'s side exchanged, or `near` left out | none |
| a stretch's end used for its start, and its start for its end | none |
| `concave`'s half 1% short | none |
| `clear` always true, or a half of it, or its bend | none (finding 2) |
| `ends_clear` left out | none (finding 3) |

The three in the middle only move a guess or widen a window that still holds
one crossing. Over 1,400 poses of boxes each they gave no wrong answer, and
between 17 fewer and 6 more boxes answered, of 4,184. So no row is owed for them.

**C9.** Each row's closing note and its diff read. What each asks for is gone
with the quartic, or is answered by the count. Two notes are candid about what
was not run again: the lily's wall was not recorded anew, and the spiric arc's
fuzz still sets 4 of 44 rays aside at that seed, under its ceiling.

## Spec deviations

Against the eleven rows that the unit closes:

- The unit replaces the quartic where the rows asked for a better band or a
  better formation of it. Reported, and in my view the better cure.
- `Unsettled::Unparted`, `RayTorusTurn`, `RootCountDisagrees` and the six
  `LINE_TORUS` rows are gone. Reported.
- The guard in `glue.rs` is not lifted. Reported.
- The restated row in `section_end_poses` cures a red of main's that none of
  the eleven rows names. Reported.
- The place at a point scalar where `g′` is a rounding (finding 1): SILENT. The
  door's doc states the opposite.
- That `clear` has no row beyond its bend: SILENT (finding 2).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 is in the deviations above. Q8: I
had the context for `geom-brep` and the ray lane, and not for the census.
S1, S2 and S3 matter most.

**S1 (Q4, sure; class: prose left behind by a mechanism that went).** The
quartic is gone from the line's door, and text in files that the unit did not
touch still describes it. `crates/topo/src/boolean/refusal_routes.rs:184`
("the certified count of the line × torus quartic's real roots"),
`crates/topo/src/boolean/reduce.rs:693` and `:4378` ("a torus root count the
quartic cannot certify"), `crates/topo/src/solid_contain.rs:418` and `:1046`,
`crates/topo/src/release.rs:2151` ("its quartic is there neither even nor clear
of it"), `crates/geom-brep/src/half_angle.rs:463` (a contrast with "the line ×
torus door's, where the quartic's coefficients are the residual's own"),
`crates/geom-brep/src/curve_face/circle_torus.rs:2`, and
`crates/geom-brep/src/curve_face/spiric_plane.rs:13`, `:45`, `:868`. The last
file's is an argument and is finding 4.

**S2 (Q4, Q3, sure of the text, likely of the effect; class: a threshold that
outlived its reason).** `crates/topo/src/spiric_arc/fuzz.rs:201` says that the
line's door refuses over a band that grows as `√(ε·R)`, and by that it holds
its ceiling on rays set aside only to the cases whose thinnest feature is over
`10·√(ε·R)`. The new band is ε across the tube, so the row now looks away from
the very cases the unit cured, and the rates written beside it were measured on
the old door.

**S3 (Q4, Q5, sure of the text, unsure of the effect; class: a reason that the
change made false).** `crates/topo/src/boolean/refusal_routes.rs:2816` says why
the refusal of an edge against a torus gives no distance: its margins "are the
resolvent's signs metered over the lever, no size the user chose", a recorded
debt (#214). The margin is now the line's distance off the tube, in metres. So
the reason is untrue, and the debt may be payable.

**S4 (Q1, sure; class: a copied test fixture).** `Pose`, its `boxed` and its
`near` are written out in `torus_place_rows.rs:21` and again in
`torus_turns_rows.rs:20`, the `near` word for word. The two files then hold two
oracles of different make over the same struct, which is good, and is no reason
for two structs.

**S5 (Q7, likely; class: one word for several things).** In `torus_turns.rs`
`clear` is a method of `Mark` (no member turns between), a method of `Shape`
(the two outer places) and a field of `Shape` (a length), with `ends_clear`
beside them. `near` is a method there, a local in both rows files and a method
of `Pose`. I had to go back to the definition each time.

**S6 (Q7, unsure; class: a scalar asked what it is by a side effect).**
`stretches` learns that it runs at a point scalar by building
`T::between(lo, hi)` and seeing its ends equal (`torus_turns.rs:264`), and
`held` learns it by `lo == hi` of the step (`torus_place.rs:177`). Both are
right today. An enclosure whose step came out as one number would take the
unproved branch in `held`.

**S7 (Q2, unsure; class: a comment that carries the proof).** `torus_turns.rs`
spends 37 lines at its head and 9 on `Mark::clear` on an argument that no row
holds (finding 2). The argument is good and I would keep it.

**S8 (Q5, likely; class: a name that lags).**
`bool3_torus_doors::the_four_root_ray_through_the_hole_…` keeps "root" where
its text now says crossings, and `line_torus_roots` returns
`QuarticRoots` of a door that forms no quartic.

**S9 (Q1, likely; class: boilerplate in the tracker).** One closing paragraph is
repeated nearly whole in ten of the closed rows, where a link would do.

## Rubric

- **Idiom and structure: 4.** One door, one count, the quartic's path out, and the
  ray lane's second count gone with its refusal; the copied fixture and the
  three `clear`s keep it from 5.
- **Test quality: 3.** An exact oracle and rows that go red for the count's own
  faults, but the condition that the box's proof turns on can be removed with
  every row green.
- **Doc and comment honesty: 4.** The PR's table gives its refusals and its
  remaining 20 plainly; the door's promise on a place at `f64` is untrue at an
  inflection, and about ten lines elsewhere still speak of the quartic.

## What was run, and what was only read

Executed, all in a clone of my own:

- the point sweeps of C2, 8.7 million lines and 6 million more at inflections;
- the place sweep of finding 1, 9 million draws and 2,702,737 answered, and its
  17 poses on main's door at three ε;
- the band's edge on four rings, 32,000 lines at each of four depths and three
  ε, on the head and on main;
- the boxes of C3, and the same with seven conditions taken out one at a time;
- 15 plants by 2 ε on the 14 rows of the turns, the places and the door;
- the three rows below, at 3 ε and with 8 plants;
- bodies: 44,022 points in grooved and ridged rings, and 396 unions and cuts of a
  ring and a brick at 1e-9 and 1e-6, each on the head and on main (the same run
  at 1.37e-12 was cut off by its time limit after four lines, and says nothing)

Read only: C1, C7, C9, the dual's tangent, the release check and the census, and
the docs and tracker diffs. Not run, because the author runs them: the fast and
slow sets of `geom-brep`, `topo` and `sweep`, and clippy.

## Rows worth keeping

For `crates/geom-brep/src/curve_face/torus_turns_rows.rs`. Each was built there
and run at 1e-9, 1.37e-12 and 1e-6. On the head the first two are green and the
third is red (finding 1). The first needs `shape`, `stretches`, `ends_clear`
and the fields of `Stretch` visible to the rows file.

```rust
/// **The turns of every member lie in the stretches**, whether or not the box
/// is answered: outside them the rate of the distance keeps one sign.
///
/// Red where `Mark::clear` always holds, where its rising half does, and where
/// a still end of the concave stretch is left out.
#[test]
fn every_members_turns_are_in_the_stretches() {
    use crate::curve_face::torus_place::LineOnTorus;
    let mut rng = Rng::from_seed(0x7e8);
    let mut read = 0;
    for i in 0..6_000 {
        let stand = [Stand::Any, Stand::Pair, Stand::Three, Stand::Across][i % 4];
        let (small, wide) = (rng.log_uniform(0.02, 0.9), rng.log_uniform(1e-3, 0.3));
        let pose = standing(&mut rng, stand, small);
        // The line's origin alone moves, along one direction of space.
        let by = [0, 1, 2].map(|k| if k == i % 3 { wide } else { 0.0 });
        let x = |x: f64, by: f64| Interval::from_bounds(x - by, x + by);
        let o = pose.line.origin;
        let line = Line {
            origin: Point3::new(x(o.x, by[0]), x(o.y, by[1]), x(o.z, by[2])),
            dir: UnitVec3::along(pose.line.dir.get().map(|d| x(d, 0.0))),
        };
        let torus = Line {
            origin: pose.torus.origin.map(|o| x(o, 0.0)),
            dir: UnitVec3::along(pose.torus.dir.get().map(|d| x(d, 0.0))),
        };
        let on = LineOnTorus::new(line, torus, (x(1.0, 0.0), x(pose.radii.1, 0.0)));
        let Some(shape) = on.shape() else { continue };
        let (lo, hi) = shape.clear();
        if !on.ends_clear((lo, hi)) {
            continue;
        }
        read += 1;
        let stretches = on.stretches(&shape);
        let mut from = lo;
        let mut gaps = Vec::new();
        for s in &stretches {
            gaps.push((from, s.ends.0));
            from = s.ends.1;
        }
        gaps.push((from, hi));
        for part in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let at = o + Vec3::new(by[0], by[1], by[2]) * part;
            let (d, k) = (pose.line.dir.get(), pose.torus.dir.get());
            let rate = |t: f64| {
                let p = at + d * t - pose.torus.origin;
                let across = p - k * p.dot(k);
                p.dot(d) - across.dot(d) / across.norm()
            };
            for &(a, b) in &gaps {
                let (mut up, mut down) = (false, false);
                for n in 0..=400 {
                    let rate = rate(a + (b - a) * f64::from(n) / 400.0);
                    (up, down) = (up || rate > 1e-9, down || rate < -1e-9);
                }
                assert!(
                    !(up && down),
                    "{stand:?} {part}: a turn in {a}..{b}, {pose:?}"
                );
            }
        }
    }
    assert!(read > 3_000, "{read}");
}

/// **A box whose member crosses past the numbers' own clear range is no
/// miss**: the line runs beside the ring, its origin moves along it, and what
/// is past the range at one member is in the tube at another.
///
/// Red where `ends_clear` is left out: none is said, of two.
#[test]
fn a_box_that_carries_the_tube_past_its_ends_is_no_miss() {
    for s in [5.0, 6.0, 8.0] {
        let x = Interval::from_f64;
        let dir = Vec3::new(0.995, 0.1, 0.0);
        let found = line_torus_roots(
            Line {
                origin: Point3::new(
                    Interval::from_bounds(-0.195 - s, -0.195 + s),
                    x(1.95),
                    x(0.0),
                ),
                dir: UnitVec3::along(dir.map(x)),
            },
            Line {
                origin: Point3::origin(),
                dir: UnitVec3::along(Vec3::new(x(0.0), x(0.0), x(1.0))),
            },
            x(1.0),
            x(0.5),
            band(),
        );
        let member = Pose {
            line: Line {
                origin: Point3::new(-0.195 + s, 1.95, 0.0),
                dir: UnitVec3::along(dir),
            },
            torus: Line {
                origin: Point3::origin(),
                dir: UnitVec3::along(Vec3::new(0.0, 0.0, 1.0)),
            },
            radii: (1.0, 0.5),
        };
        assert_eq!(member.crossings(), Some(2), "{s}");
        assert!(!matches!(found, Ok(Roots::Miss)), "{s}: {found:?}");
    }
}

/// **Each crossing of a line at the numbers is on the tube**, where the
/// distance has next to no rate at it too: the tube is through the place where
/// the concave stretch ends and the turn is there.
///
/// Red where the last step of `held` is taken though it divides a rounding by
/// that rate: its crossing is then 3.4 mm off a tube of 0.75 m.
#[test]
fn a_crossing_where_the_rate_is_a_rounding_is_on_the_tube() {
    let at = f64::from_bits;
    let pose = Pose {
        line: Line {
            origin: Point3::new(
                at(0xbfd2_01db_2983_8afb),
                at(0xbff0_600d_06a2_f0e1),
                at(0x3ff0_e841_6713_078f),
            ),
            dir: UnitVec3::along(Vec3::new(
                at(0xbf80_ba33_1477_fc3f),
                at(0xbfe5_0326_11fe_cb05),
                at(0x3fe8_221e_4bc7_324b),
            )),
        },
        torus: Line {
            origin: Point3::origin(),
            dir: UnitVec3::along(Vec3::new(0.0, 0.0, 1.0)),
        },
        radii: (1.0, at(0x3fe8_14af_e302_6a37)),
    };
    let (major, minor) = pose.radii;
    let Ok(found) = line_torus_roots(pose.line, pose.torus, major, minor, band()) else {
        return;
    };
    let Roots::Certified(found) = found else {
        panic!("it crosses")
    };
    for &t in found.roots() {
        let p = pose.line.origin + pose.line.dir.get() * t;
        let off = (p.x.hypot(p.y) - major).hypot(p.z) - minor;
        assert!(off.abs() < 1e-12, "at {t}: {off:e} m off the tube");
    }
}
```
