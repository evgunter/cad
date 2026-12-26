# Review of PR 11709: a STEP import reads two crossing rods of nearly one radius back

Head `3276e7102a8`, against its merge base `7cdf33be92d`. Single full review.

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: the new path can import a wrong
body and say nothing. A one-sided check is the cause, and a cure of a few
lines stops it and keeps every body that reads. Everything else is MINOR or below, and
the repair does what it is for: of 64 bodies written and read back, main reads
4 and this PR reads 55, and none that main reads is lost or changed.

"Shown" below means that I ran it. "Read" means that I read the code only.

## MAJOR

### M1. An edge can be built the other way round its loop, and the body ships

`crates/step-import/src/build.rs:2362` (`read_back`), `:1638` (`own_piece`'s
doc), `:2205` (`running_within`). Shown, sure.

The third step of the proof asks that the built trim lie inside the printed
curve's tube. It does not ask the converse. The doc of `own_piece` says that
this step shows that the built trim runs beside the *whole* of the printed one
"and not round the rest of a loop". That holds only where the rest of the loop
is longer than the tube is wide. Where an edge is nearly a whole loop, the
short arc that it leaves out lies within the tube's radius of the edge's two
ends, so it passes.

Which way round is built rests on one reading: the printed curve's tangent at
its middle parameter. A curve that runs back on itself there gives the wrong
sense. The tube proof admits such a curve, because every point of it is on both
walls. On main the same wrong arc is caught by the band (10 ε_in). Here the
band is replaced by the tube's radius, which is four orders wider in the case below.

**End to end:**

1. A rod of radius 0.5 is united with one of 0.4 across it, 0.1001 off its
   axis, so the walls meet in one loop. A plug of radius 3 mm is cut out at the
   loop's lowest point. What is left of the loop is one edge 5.776 m long, with
   its ends 6 mm apart. The body is written to STEP.
2. In the file, that edge's spline is refitted to the same curve. It runs back
   on itself for 20 µm at its middle, and is slid by 6e-8 m along the walls
   where they cross at a small angle. ε_in is declared as 2e-8 m.
3. The file is read at ε 1e-9:

| file | main | PR 11709 |
|---|---|---|
| as exported | not run | volume 3.42124748 (the native body's) |
| slid, no fold | not run | volume 3.42124748 |
| slid and folded | refuses, `EdgeOnDescription` | **imports, volume 3.86415885** |

The at-rest gate passes the wrong body, although its two walls run through
each other. It reports `moved_by` 2.8e-3 m, while part of the printed edge
stands 1.06 m or more from the edge that was built.

The tube's radius there is 4.8 mm. With the plug at 6.5 mm the PR refuses the
same file, so the hole is as wide as the tube. At the level of the functions
alone (radii 0.5 and 0.49), gaps of 1e-4 to 3e-2 rad with a fold of 1e-5 or
1e-4 rad build an arc of 0.05 to 19 mm for a printed edge of 3.5 m in 14 of the
15 cases that ran, and `read_back` accepts each. On its old band it refuses all
14.

I made this file by hand. No exporter that I know of prints a 20 µm fold, and
I found no wrong body without one. I grade it MAJOR because main refuses it,
the PR's text says that the case is excluded, and nothing downstream sees it.

**The cure is to ask both ways**: the built trim near the printed one, as now,
and the printed trim near the *cut* built one. It is worked out, attacked and
measured in "The cure for M1" below, and a test for it is at the end of this
report.

## The cure for M1

In `read_back`, where the edge comes by `own_piece`, and before the reading
that is there now:

```rust
let a = max_bound(off, file.band().zero());
let on = stand_off((&spec.carrier, (spec.t0, spec.t1)), built.0, Some(built.1), a);
// refuse if on.proved > a       (a proved miss)
// refuse if on.sup > 1.25 * a   (a distance that is not settled)
```

The window has to be the trim after it is cut. `off` itself is read against
the whole turn, which holds both arcs, and so cannot tell them apart.

**Why it should hold** (an argument, not a proof). The printed trim runs from
one vertex to the other on one closed loop, so it covers one of the two arcs
whole. If the other arc was built, every point of the covered arc must lie
within 1.25a of the built one. The tube lets no second piece of the loop come
that near, so only points about that close to a vertex can do so, and an arc
longer than a few `a` refuses.

**How it was attacked.** A unit probe draws printed curves as walks round a loop
of radii 0.5 and 0.49 and takes each through the PR's own functions, at ε_in
1e-6. There are 268 walks: two starting points; edges of nearly the whole loop
(gaps of 1e-2, 1e-3 and 1e-4 rad), of half of it, of half more or less 1e-3 rad,
and of 0.1 and 0.01 rad; folds of 1e-6 to 1e-3 rad at the middle, past the end,
before the start and just inside the end; and curves that go round and back.
(Shown.)

| what the PR's code built | walks | the cure |
|---|---|---|
| the wrong arc, and accepted it | 23 | refuses all 23 |
| an arc for a curve that names none (a lap and more, the long way out and back, a step back and then the long way) | 12 | refuses all 12 |
| the right arc | 212 | accepts 122, refuses 90 |
| nothing: refused before the cure is reached | 21 | not asked |

- Every wrong arc is a nearly whole loop with a fold at its *middle*. A fold
  anywhere else, or on an edge of about half the loop, never built a wrong
  one. A short edge with a fold at its middle builds the right arc or is refused
  by the check that is there now.
- **What it costs.** The 90 are all the curves that run past a vertex by 1e-5 rad
  or more (about 5e-6 m, five times ε_in) and come back. Those of 1e-6 rad are
  accepted. The curve does stand off the built edge there by more than the file
  says it may, so I think that the refusal is right. It would be a cost if an
  exporter prints such ends. I know of none, and did not look at real files
  for it.
- **What it does not cost.** I read all 64 bodies of the table below that are
  at 1e-9 and 1e-6 again with the cure on. The same 55 read, the same 9 refuse,
  and every line is the same to the last digit.
- The wrong file of M1 refuses, 1.06 m off, and the one without a fold reads.
- Not tried: the walks at another ε_in or other radii, and a loop so small that
  its whole length is a few `a`.

## MINOR

### m1. Some of the rods the title names still do not read back

`build.rs:1660`. Shown, sure.

Radii 0.5 and 0.4999 at ε 1e-6, with the thin rod turned about its own axis by
45° or 135° (which only moves its seam), refuse with `EdgeOnDescription`. The
PR's table says "back" for that pair. Of 15 seam positions at 0.4999 that I
read at 1e-6 (axes at 90°), 13 come back. All eight at 0.4995 and all ten at
0.499 do.

The cause is the second tube, the one round the whole *built* turn. It
escalates (transversality margin 1.93e-6 in the band 1e-6 to 1e-5), though the
printed curve's own tube is proved at 7.3e-3 m. With that call switched off,
both files import with the native volume. Either the second proof goes (see
"A simpler form") or this needs a row.

### m2. The section-point check has no test

`build.rs:1672`, `:4026`. Shown, sure.

The PR body says that each new row goes red when the check it is about is taken
out. With `section_point_within` replaced by `true`,
`a_printed_curve_names_the_piece_it_runs_beside` still passes. Its neighbour
loop is about 0.2 m away at the nearest and the tube 0.03 m wide, so `off <= beside`
refuses it first. No row holds `read_back`'s tube check against the other way
round a loop either (read, likely), which is how M1 got through.

### m3. `moved_by`'s public doc is no longer true

`crates/step-import/src/lib.rs:679-681`. Shown, sure.

It says that the bound is loose by no more than the file band's zero, "which
any bound here is within". A file read at ε_in 5e-9 m now reports 1.14e-7 m.
The rods report 9 to 15 ε. A reader who takes the field to be at most ε_in is
now wrong.

The same premise is stale in `build.rs`'s module doc (step 2, "a printed
carrier the file band reads off the built one refuses as the file's") and at
the top of `on_built.rs`.

### m4. The suggested ε_in can be many times what the file needs, with no row

`build.rs`, `agrees_at`. Shown, sure.

The author is right that it can be larger, and it does matter to a person. I
slid the 0.4999 rods' curves by 1e-7 m near the closest approach. The file
refuses at 1e-9 and says to import with ε_in ≥ 1.2e-7 m. It reads at 5e-9 m,
24 times less. A person who follows the advice reads the *whole* file that much
more coarsely. On a similar file (pushed 3e-8 m out of the walls), a declared
ε_in of 2e-7 m refused on another question, "import with a much smaller ε_in".
CLAUDE.md asks for a file under `work/`, and `reviewer-style-lane.md` Q6 asks
that a disclosed gap be scheduled.

## NOTE

- **n1. How far a built edge may stand from the printed one.** From the printed
  curve to the built one, `moved_by` is a certified upper bound. From the built
  one to the printed, what is reported is `back.proved` (`build.rs:2395`), a
  *lower* bound. On main that hid at most 10 ε_in. Here the only certified
  limit is the tube's radius, which is millimetres. In every sound file I read
  the two agreed. Taking `back.sup` on this path would make the report true by
  construction. (Read, likely.)
- **n2. A refusal can change to one about another edge.** Four files that both
  trees refuse at 1e-6 now get past the first edge and stop at a later one. Two
  of them lose the ε_in offer: a 0.52-to-0.48 cone with a rod of 0.499 now says
  "where an edge's surfaces meet … is undecided", and 0.4 in 0.5, 0.0999 off at
  70°, says that an edge's section lies in the band. Neither imported before,
  and the new sentence names the real obstacle, so I do not call it worse.
  (Shown, sure.)
- **n3. Near-tangent cones do not gain.** Three cone-and-rod files at 1e-9
  refuse in the same words on both trees. The PR does not claim them.
- **n4. The at-rest gate passed a body whose walls cross** (M1). That is not
  this PR's, but the edge proof must not lean on the gate.
- **n5. The gate has not run**: the PR is a draft. The runs that its body
  reports are local ones, and the table is from an earlier head, as it says.

## The questions that were asked

1. **Can it accept a wrong edge?** Yes, by M1. The other attacks failed or are
   excluded by the proof:
   - *The neighbouring branch*: excluded, for each tube holds one arc and the
     point is in both.
   - *A tube so wide that another edge fits*: this is M1, and I found no other
     form of it.
   - *The ball in both tubes*: sound. The printed middle is within `off` of the
     built turn, so the ball of radius `round_built - off` about it is in the
     built tube, and `-add_up(-round_built, off)` rounds that down.
   - *The cube against the ball*: sound. √3·(1/2 + 1/16) = 0.974 < 1, and the
     root found lies on the cube's boundary.
   - *`off` read twice*: sound. Both readings are upper bounds and the lesser
     is kept.
   - *Near a node*: a tube with a node end answers no radius, so the edge
     refuses. (Read.)
   - *A curve that leaves the wall between samples*: limb 2 bounds the whole
     curve. A refit 9.5e-9 m off its wall was refused by it. (Shown.)
   - *Past its vertices*: the vertices are still held to the file's band.
     (Read.)
2. **`analytic_rung3` for other callers**: unchanged. The same checks run in
   the same order with the same errors. Only a clone became a move. (Read,
   sure.)
3. **Files that import on main**: the table below. Every line that main reads
   is identical on the PR, volume, pad and `moved_by` alike.
4. **How far, and is it said truly?** n1, m3, and M1 for the false case.
5. **Simpler form, public functions, tests**: next section and m2.
6. **The suggested ε_in**: m4.

### What was drawn

Bodies made natively, exported, and read on both trees: radii 0.4 to 0.4999
against 0.5; angles 90, 75, 70, 60 and 30°; offsets; seams turned; cones
against rods; union, cut and common.

| ε | files | main reads | PR reads |
|---|---|---|---|
| 1e-9 | 23 | 4 | 20 |
| 1e-6 | 41 | 0 | 35 |
| 1.37e-12 | 1 | 1 | 1, the same |

Each body that came back has the native edge and vertex counts, and its volume
is the native one within the two pads. A second file at 1.37e-12 did not finish
in 55 s on either tree. I made no body of nearer radii at that ε. Both senses
of the loop were read through the two loops of each body, and through M1's
file.

### A simpler form

- `off <= beside` already excludes any other piece that stands farther off than
  the tube is wide, which is why m2's test cannot fail.
- The carried component already holds a certificate of its own tube, at the
  run's ε (`CarriedComponent::certificate`, `geom-brep/src/pair_section.rs`).
  Reading that radius would save the second proof and cure m1. I did not check
  that the radius can be read from outside the crate. (Unsure.)
- `analytic_tube_radius` is owed. `section_point_within` is owed only if the
  "same piece" step stays in its present form.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 and Q8 only in passing.

- **Q4, the one that matters most.** The widened band was a premise of
  `read_back`: its own doc argues from "never by that". The change swaps the
  number and keeps the argument. (`build.rs:2347`, sure)
- **Q2.** `own_piece`'s doc hands a claim to `read_back`, and `read_back`'s
  hands it to "the ends the vertices fix". Neither function states what it
  proves alone, so the gap falls between them. (`build.rs:1638`, `:2347`, sure)
- **Q7.** `off` and `beside` travel as two loose `Option<f64>` through `Chosen`,
  `build` and `read_back`, though `beside` is never set without `off`. The
  comment on `beside` says which case it is. (`build.rs:192`, `:2351`, likely)
- **Q7.** `read_back` may run `stand_off` twice, the second time at the tube's
  radius, where "settled" means to within an eighth of millimetres.
  (`build.rs:2378`, likely)
- **Q1.** `running_with` and `running_within` differ by a band, as
  `spline_param` and `foot_within` do by a counter. It is a small family of
  pairs named by suffix. (`build.rs:2160`, unsure)
- **Q3.** The two rod tests cost 430 s and 212 s unoptimised, and stand on one
  seam position each. The 1e-6 pair at a turned seam takes seconds optimised
  and would have found m1.
  (`tests/rods_of_nearly_one_radius_read_back.rs`, likely)

## Not done

- I did not compile or run the PR's own integration tests or `geom-brep`'s. I
  ran one unit test of the PR's, with a fault planted.
- I did not check the claims about 168 moved-wall files, nor `wild.rs`.
- No interval or probe scalar run.

## Running the probes again

`git apply review/PR-11709/probes.patch` on the head adds a test target
`review_11709`, two unit probes in `build.rs`, and switches read from the
environment: `OWN` prints each step, `NOTB` drops the second tube, `NOPT` the
section point, `NOBACK` the tube check, `FIX` adds the cure. The walks take
about 8 minutes optimised (`review_walks_about_a_loop`).

- `scripts/make.sh` writes a body and `scripts/rd.sh` reads one, on the built
  test binary, copied beside them as `pr.bin`, `base.bin` or `dbg.bin`.
  `scripts/cases` and `scripts/g6` are the bodies drawn.
- M1: run the `plugged` test with `OUT=plug.step FOLD=1e-5 OFF=.1001 HALF=.002
  PLUG=.003 CAD_TOLERANCE_EPS=1e-9`, then
  `python3 -I scripts/slide.py plug.step.fold slid.step 6e-8 2.E-8`, and read
  `slid.step` at 1e-9.
- m4: `scripts/pushy.py` on the exported 0.4999 rods, with 1e-7.

## A test for M1

A whole test file, with the STEP text built in code and nothing to commit
beside it. As it stands here it was built optimised and run at ε 1e-9:

- on the PR's code it is **red** in 40 s: "the folded edge built the other way:
  3.8641588540798537 is 3.421247483107377";
- with the cure it is **green** in 41 s.

It returns at once at an ε outside 1e-10 to 1e-7, because the file's own sizes
are set for 1e-9, so **it holds nothing in a run at 1e-6**. I did not time it
unoptimised, nor run clippy on it. A cheaper row beside it is the unit probe's
"long 1e-3 fold mid" walk (`review_walks_about_a_loop` in the patch), which
needs no body.

```rust
//! A printed edge that runs back on itself at its middle.

use geom::Curve3;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, Body, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}
fn at_rest(b: &Body<f64>) -> AtRestBody<f64> {
    topo::test_support::finished("probe", b.clone(), tol())
}
fn solid(r0: f64, r1: f64, half: f64) -> AtRestBody<f64> {
    let outline = [(0.0, -half), (r0, -half), (r1, half), (0.0, half)];
    let corners = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    at_rest(&ts::revolved_about_y(corners, Revolution::Full, tol()))
}
fn moved(b: &AtRestBody<f64>, axis: Vec3<f64>, deg: f64) -> AtRestBody<f64> {
    if deg == 0.0 {
        return b.clone();
    }
    let t = Affine3::rotation_about_axis(Point3::origin(), axis, deg.to_radians());
    let t = geom_core::test_support::rigid(&t, tol());
    at_rest(&topo::transform_rigid(b, &t).unwrap())
}
fn shifted(b: &AtRestBody<f64>, z: f64) -> AtRestBody<f64> {
    if z == 0.0 {
        return b.clone();
    }
    let t = Affine3::translation(Vec3::new(0.0, 0.0, z));
    let t = geom_core::test_support::rigid(&t, tol());
    at_rest(&topo::transform_rigid(b, &t).unwrap())
}
fn vol(b: &Body<f64>) -> (f64, f64) {
    let r = topo::test_support::pinned_volume("probe", &at_rest(b), tol());
    (r.volume, r.volume_pad)
}

/// **A printed edge that runs back on itself is not built the other way
/// round its loop.** A rod of 0.4 across one of 0.5, 0.1001 off its axis,
/// meets it in one loop; a plug cut out at the loop's lowest point leaves the
/// loop as one long edge whose ends are 6 mm apart. The file prints that edge
/// on the same curve, slid 6e-8 m along the walls where they cross at a small
/// angle, and run back on itself for `fold` metres at its middle. Red where the
/// built edge is asked only to lie near the printed one: it is then the 6 mm
/// arc that the edge leaves out, and the body's volume is 3.864.
#[test]
fn a_printed_edge_that_folds_back_is_not_built_the_other_way_round() {
    if !(1e-10..1e-7).contains(&tol().get().eps) {
        return;
    }
    let (wide, thin, up) = (0.5, 0.4, 0.1001);
    let (y, z) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    // The wide rod's seam crosses the loop beside its lowest point.
    let low = up - f64::sqrt(thin * thin - 0.002 * 0.002);
    let out = f64::sqrt(wide * wide - low * low);
    let a = moved(
        &solid(wide, wide, 1.5),
        y,
        f64::asin(-low / wide).to_degrees(),
    );
    let b = shifted(
        &moved(&moved(&solid(thin, thin, 1.5), y, -90.0), z, 90.0),
        up,
    );
    let BooleanResult::Body(both) = topo::union(&a, &b, tol()).unwrap() else {
        panic!("one body")
    };
    let to = Affine3::translation(Vec3::new(out, 0.0, low));
    let to = geom_core::test_support::rigid(&to, tol());
    let plug = at_rest(&topo::transform_rigid(&solid(0.003, 0.003, 0.003), &to).unwrap());
    let BooleanResult::Body(cut) = topo::subtract(&at_rest(&both.body), &plug, tol()).unwrap()
    else {
        panic!("one body")
    };
    let native = (*cut.body).clone();
    let text = step_export::step_string(
        &at_rest(&native),
        &step_export::StepOptions::default(),
        tol(),
    )
    .unwrap();
    // The long edge: of the marched edges, the one of most controls.
    let (n, (lo, hi)) = native
        .edges()
        .filter_map(|(_, e)| match native.get_curve_geom(e.curve) {
            Some(topo::CurveGeom::Certified(c)) => match c.carrier() {
                Curve3::Nurbs(n) => Some((n.clone(), c.params())),
                _ => None,
            },
            _ => None,
        })
        .max_by_key(|(n, _)| n.control().len())
        .unwrap();
    // `p` put on both walls.
    let onto = |mut p: Point3<f64>| {
        for _ in 0..6 {
            let g = [
                Vec3::new(2.0 * p.x, 0.0, 2.0 * p.z),
                Vec3::new(0.0, 2.0 * p.y, 2.0 * (p.z - up)),
            ];
            let f = [
                p.x * p.x + p.z * p.z - wide * wide,
                p.y * p.y + (p.z - up).powi(2) - thin * thin,
            ];
            let (m, k, q) = (g[0].dot(g[0]), g[0].dot(g[1]), g[1].dot(g[1]));
            let det = m * q - k * k;
            p = p - (g[0] * ((f[0] * q - f[1] * k) / det) + g[1] * ((m * f[1] - k * f[0]) / det));
        }
        p
    };
    let printed = |fold: f64| {
        let mut us: Vec<f64> = n
            .knot_values()
            .breakpoints()
            .filter(|&k| lo < k && k < hi)
            .collect();
        us.insert(0, lo);
        us.push(hi);
        let mut us: Vec<f64> = us
            .windows(2)
            .flat_map(|w| {
                (0..3)
                    .map(|k| w[0] + (w[1] - w[0]) * f64::from(k) / 3.0)
                    .collect::<Vec<_>>()
            })
            .collect();
        us.push(hi);
        // The middle by length, which an interpolant's parameter runs by.
        let mut run = vec![0.0];
        for w in us.windows(2) {
            run.push(run[run.len() - 1] + n.eval(w[0]).distance(n.eval(w[1])));
        }
        let half = run[run.len() - 1] / 2.0;
        let i = run.iter().position(|&r| r > half).unwrap();
        let (h, l) = (us[i] - us[i - 1], run[i] - run[i - 1]);
        let mid = us[i - 1] + h * (half - run[i - 1]) / l;
        let f = fold * h / l;
        let near: Vec<f64> = core::iter::successors(Some(h), |x| Some(0.6 * x))
            .take_while(|&x| x > 4.0 * f.max(0.05 * h) || (f > 0.0 && x > 4.0 * f))
            .collect();
        let mut ts: Vec<f64> = us.iter().copied().filter(|&u| u < mid - 1.2 * h).collect();
        ts.extend(near.iter().map(|x| mid - x));
        if f > 0.0 {
            ts.extend([mid + f, mid - f]);
        } else {
            ts.push(mid);
        }
        ts.extend(near.iter().rev().map(|x| mid + x));
        ts.extend(us.iter().copied().filter(|&u| u > mid + 1.2 * h));
        let last = ts.len() - 1;
        let points: Vec<_> = ts
            .iter()
            .enumerate()
            .map(|(k, &t)| {
                if k == 0 || k == last {
                    n.eval(t)
                } else {
                    onto(n.eval(t))
                }
            })
            .collect();
        let c = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
        // Its spline record, in the place of the one of as many controls as `n`.
        let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
        let at = lines
            .iter()
            .position(|l| {
                l.contains("B_SPLINE_CURVE_WITH_KNOTS") && {
                    let from = l.find("(#").unwrap();
                    l[from..from + l[from..].find(')').unwrap()]
                        .matches('#')
                        .count()
                        == n.control().len()
                }
            })
            .unwrap();
        let id = lines[at].split(" = ").next().unwrap().to_owned();
        let points: Vec<String> = c
            .control()
            .iter()
            .enumerate()
            .map(|(j, p)| {
                // Slid along the walls where they pass nearest a tangency.
                let y = if p.z > 0.4999 {
                    p.y + 6e-8 * p.y.signum()
                } else {
                    p.y
                };
                format!(
                    "#{} = CARTESIAN_POINT('', ({:?}, {y:?}, {:?}));",
                    900_000 + j,
                    p.x,
                    p.z
                )
            })
            .collect();
        let ids: Vec<String> = (0..points.len())
            .map(|j| format!("#{}", 900_000 + j))
            .collect();
        let knots = c.knots_f64_interim();
        let runs: Vec<&[f64]> = knots.knots().chunk_by(|a, b| a == b).collect();
        let counts: Vec<String> = runs.iter().map(|r| r.len().to_string()).collect();
        let values: Vec<String> = runs.iter().map(|r| format!("{:?}", r[0])).collect();
        lines[at] = format!(
            "{id} = B_SPLINE_CURVE_WITH_KNOTS('', 3, ({}), .UNSPECIFIED., .U., .U., ({}), ({}), .UNSPECIFIED.);",
            ids.join(", "),
            counts.join(", "),
            values.join(", ")
        );
        lines.splice(at..at, points);
        lines.join("\n") + "\n"
    };
    let options = ImportOptions {
        eps_in: Some(2e-8),
        ..ImportOptions::default()
    };
    let (out, pad) = vol(&native);
    let read = |fold: f64| match import_step(&printed(fold), &options, tol()) {
        Ok(StepImport::Solid { body, .. }) => Ok(vol(&body.into_body())),
        Ok(other) => panic!("one solid: {other:?}"),
        Err(e) => Err(e.render()),
    };
    let (home, home_pad) = read(0.0).expect("the edge printed without a fold reads back");
    assert!((home - out).abs() <= pad + home_pad, "{home} is {out}");
    match read(1e-5) {
        Ok((v, p)) => assert!(
            (v - out).abs() <= pad + p,
            "the folded edge built the other way: {v} is {out}"
        ),
        Err(e) => assert!(e.contains("EdgeOnDescription"), "{e}"),
    }
}
```
