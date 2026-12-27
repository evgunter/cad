# PR 11709, the second look

Head `a22c01f3050`, against `3276e7102a8` (the first review's) and main at
`d5627c47558`. `911c7427304`, pushed while I read, adds a closed form for two
lines and two conics. I read that commit too, and ran the seam files, the
corpus and the times on it.

**Verdict: NOT-MERGEABLE-AS-IS**, for one MAJOR, which is new: the check
refuses sound files that main reads. A cure that I tried brings them all back.
The first review's M1 is closed: I found no wrong body and no wrong arc.

"Shown" means that I ran it. "Read" means that I read the code only.

## MAJOR

### S1. An arc that crosses the start of its closed printed curve is refused

`crates/step-import/src/build.rs:2356` (`between_vertices`, its last arm
`_ => trim` at `:2374`), read by `cover_each_other` (`:2405`). Shown, sure.

A rim is an arc between two vertices, and the file prints the *whole* closed
spline of its circle or ellipse. Where that spline starts inside the arc, the
feet of the two vertices come in the order end, start. `between_vertices` then
answers the whole trim, so a full turn is read against an arc and refused: "The
printed curve runs past one of the edge's two vertices, or the other way round
between them." The file does neither, and the recourse asks for a re-export.

| file | ε | main | `a22c01f30` | `911c74273` |
|---|---|---|---|---|
| bar with a flat, spline starts outside the arc | 1e-9 | reads | reads | not run |
| the same, starts inside it | 1e-9 | reads, native volume | **refuses**, 0.546 m | **refuses** |
| the bar cut by a slant plane, its ellipse arc, inside | 1e-9 | reads | **refuses**, 0.586 m | **refuses** |
| the same | 1e-6 | reads | **refuses**, 0.581 m | **refuses** |

At 1e-6 the circle's spline is recognised as a circle first, so it reads. An
ellipse is never recognised.

I grade it MAJOR because main reads these files right. A closed curve that is
split into arcs is an ordinary thing for a program to write, though I did not
trace it to a named exporter, and none of the 152 files of the repo has it.

**A cure that I tried** (`across_the_seam` in `probes-2.patch`, switch
`SEAM`): where the print is closed and the feet come end first, cut the built
trim where the print closes, and read each stretch against its own part of the
print. It needs nothing new. All six refused files then read at the native
volume, and a folded ellipse and an overshooting circle still refuse. The test
at the end of this report is red on both heads at 1e-9 and green on main.

## MINOR

### S2. A circle cost 7 to 17 ms (closed by `911c74273`)

`build.rs:2452`. Shown, sure. The PR body's 1.5 ms an edge is an average over
lines (0.02 to 0.04 ms) and circles (7 ms on the bracket, 17 ms on a die). The
worst file is not the bracket:

| file, ε 1e-9 | main | `a22c01f30` | `911c74273` |
|---|---|---|---|
| `composed_die.step` (108 circles) | 0.38 s | 1.8 s | 0.38 s |
| `die_pips.step` | 24 ms | 670 ms | 24 ms |
| `b123d_nema17_bracket.step` | 43 ms | 216 ms | 40 ms |

I had written the same closed form apart from the author's, pairing the two
trims from start to end by one map, and it took the same time off. The
author's bound is sound as I read it: `c + cos u·A + sin u·B` from each trim's
own start is exact for an ellipse too, and the part that one runs on past the
other is added. Since the pairing goes from start to end, it also proves the
*direction*, which the search does not (S3).

What stays slow is a rim printed as a spline: the bar's two went from 113 to
417 ms at 1e-9. The body's figures should be drawn again.

### S3. A closed edge can still be built running backwards

`build.rs:2405`. Shown, sure; no wrong body found.

The cover compares two sets of points. The two directions round a closed rim
are one set, so it accepts either, and `cover_each_other`'s doc does not say
that it leaves this open. A closed rim printed to step back at its middle was
built reversed, passed the cover, and was refused only by the final body check,
in words that blame the file ("the file is damaged"). That is the state that
the PR's body calls a hole for the open rim.

I tried to get past the body check with bodies whose faces both turn into their
complement when the rim is reversed: two balls' lens, union and cut, in seven
placings, with seams, without, and with rims alone. It refused every one. Main
refuses the four of them that I ran there in the same way. So a line in the doc is enough here, or the direction read from
three places, as `running_beside` does.

## NOTE

- **S4. Prints that main reads and this refuses, past ten times the band.** A
  line, a circle and an ellipse printed 1e-5 m or 1e-5 rad past a vertex and
  back, or as much short of one, at 1e-9: main reads all, the PR none. It is
  the PR's stated rule, and I think it is right. The refusal offers no ε_in,
  though the overshooting ones read at 1e-6. (Shown, sure.)
- **S5. The hosted gate is red on both heads for something else**: a time bar
  on `editor-core` and `geom-brep` tests that this PR does not touch. On
  `911c74273` every row of its passes is green (5,225 and 5,125). On
  `a22c01f30` the lint job and the closure tests failed too, the lint on an
  unused import (`MeetRead`) in code that this PR does not touch. I did not
  trace either. The lint of `911c74273` was still running. (Read from the
  logs.)

## The questions

1. **Can the wrong piece still be built?** I found none.
   - *Function level*: 282 walks round a marched loop at ε_in 1e-6: the first
     review's, and folds of 1e-6 to 0.4 rad at a third, a half and two thirds.
     No wrong arc is accepted. The 12 curves that name no arc (a lap and more,
     round and back) are all refused.
   - *Files, at 1e-9*: circle, ellipse, line and a torus's plane section. A
     fold at a third reads right on all four, and one at the middle refuses on
     all four. Run three times over, the first three refuse. I did not run the
     section three times, nor past an end or short of one.
   - *Many folded circles never reach the check*: the recognition of a spline
     as a circle proves the direction by itself.
   - *Closed edges*: S3.
   - *The rows at 1e-6*: yes, the unit rows make up for the file that stands
     down. They set their own band of 1e-6 and passed at both run tolerances,
     and the rim row reads a whole file at 1e-6. What no row holds at 1e-6 is
     the wiring in `served_pair` from `own_piece` to the cover. My walks run
     those functions in that order at 1e-6.
2. **Can the cut hide the evidence?** Not that I can see. It only ever takes
   away what lies outside the two vertices' feet, and what is left must still
   cover the built edge and be covered by it. To pass a wrong arc it would have
   to leave that arc, and then the file does print it between the vertices. The
   cut's fault is the opposite one, S1.
3. **Ten times the band, and the sentence**: right. A vertex may itself stand
   that far off. The wrong arc could pass only on a loop about twenty bands
   long in all. The sentence is true of every case but S1.
4. **Three places**: enough. Only their order is used. A curve must run back by
   a third of its parameter range to upset it, and an open edge is then refused
   by the cover. On a closed edge nothing would catch it. (Read, likely.)
5. **The first findings:**
   - M1: closed.
   - m1: answered. The carried certificate replaced the second tube. Both
     refused files now read, and of my 64 bodies 57 read, from 55. None is
     lost.
   - m2: answered, and the reason is good. The second curve's section is known
     only to be in the second's own tube, which may be the wider one, so the
     first tube holding the second *curve* does not say it. `one_piece` has a
     row of its own that can fail.
   - m3: answered in `lib.rs`, `on_built.rs` and the module doc.
   - m4: filed, with the right numbers.
   - n1: answered. On the new path the upper bound of both directions is told.
   - Style, the two loose options: answered (`Stands`).
6. **Time**: S2.
7. **Files that main reads and this refuses**: the 152 STEP files of the repo,
   at 1e-9 and 1e-6, have the same verdict and volume on main and on both
   heads (118 and 117 read). In my own draw: S1, and the prints of S4.

## Not done

- I did not run the PR's integration rows myself. The hosted slow set passed on
  both heads.
- The walks and my 64 bodies were run on `a22c01f30` and not again on
  `911c74273`, whose closed form is not used on the new path.
- S1's cure was tried on `a22c01f30`, against files. The test below was not run
  with it.
- No interval or probe scalar run.

## Running it again

`probes-2.patch` applies to `a22c01f30`. Its switches: `SEAM` is S1's cure,
`PAIR` my closed form, `COVER` prints each edge's time. `bodies` in
`review_11709` writes the bodies to `OUTDIR`; `scripts/refit.py` prints an edge
of one again as a spline along any walk, and `scripts/rimonly.py` takes the
seams out of the loops. S1's files are
`STEP=.012 refit.py bar.step out.step circle "0.4;0.4+6.283185307179586"`. The
walks are `review_walks_about_a_loop`, in four parts by `PART`.

## A test for S1

Red on both heads at 1e-9 ("started at 0.4 of the arc … at least 0.514 m"),
green on main, in about a second optimised. **At 1e-6 it holds nothing**, for
the reason given above; an ellipse would. I did not run clippy on it.

```rust
//! An arc of a rim, printed as the whole closed spline of its circle.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::test_support as ts;
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}
fn at_rest(b: &Body<f64>) -> AtRestBody<f64> {
    topo::test_support::finished("probe", b.clone(), tol())
}

/// **An edge may cross the place where its closed printed curve starts.** A
/// round bar with a flat, 300 degrees of its turn left: each rim is an arc,
/// printed as the whole turn of its circle, a closed spline that starts at
/// `from` of the arc. Red where the print is read whole because its vertices'
/// feet come end first.
#[test]
fn an_arc_may_cross_the_start_of_its_closed_printed_curve() {
    let turn = 5.0 * core::f64::consts::FRAC_PI_3;
    let at = |angle: f64| {
        let (y, x) = angle.sin_cos();
        Point2::new(x, y)
    };
    let corners = vec![(at(0.0), f64::tan(turn / 4.0)), (at(turn), 0.0)];
    let native = ts::prism(corners, 1.0, tol());
    let options = step_export::StepOptions::default();
    let text = step_export::step_string(&at_rest(&native), &options, tol()).unwrap();
    let list = |of: Vec<String>| of.join(", ");
    let printed = |from: f64| {
        let mut out: Vec<String> = Vec::new();
        let (mut next, mut rims) = (900_000, 0);
        let arguments = |id: &str| {
            let found = text.lines().find(|l| l.starts_with(&format!("{id} = ")));
            found.unwrap().split_once("'', ").unwrap().1.to_owned()
        };
        for l in text.lines() {
            let Some((id, _)) = l.split_once(" = CIRCLE") else {
                out.push(l.to_owned());
                continue;
            };
            let placement = arguments(id);
            let centre = arguments(placement.split_once(',').unwrap().0);
            let centre = arguments(centre.split_once(',').unwrap().0);
            let z = centre.rsplit_once(", ").unwrap().1;
            let z: f64 = z.trim_end_matches([')', ';']).parse().unwrap();
            let points: Vec<_> = (0..=480)
                .map(|k| at(turn * from + core::f64::consts::TAU * f64::from(k % 480) / 480.0))
                .map(|p| Point3::new(p.x, p.y, z))
                .collect();
            let c = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
            let first = next;
            for p in c.control() {
                out.push(format!(
                    "#{next} = CARTESIAN_POINT('', ({:?}, {:?}, {:?}));",
                    p.x, p.y, p.z
                ));
                next += 1;
            }
            let knots = c.knots_f64_interim();
            let runs: Vec<&[f64]> = knots.knots().chunk_by(|a, b| a == b).collect();
            out.push(format!(
                "{id} = B_SPLINE_CURVE_WITH_KNOTS('', 3, ({}), .UNSPECIFIED., .T., .U., ({}), \
                 ({}), .UNSPECIFIED.);",
                list((first..next).map(|j| format!("#{j}")).collect()),
                list(runs.iter().map(|r| r.len().to_string()).collect()),
                list(runs.iter().map(|r| format!("{:?}", r[0])).collect()),
            ));
            rims += 1;
        }
        assert_eq!(rims, 2, "two rims");
        out.join("\n") + "\n"
    };
    let volume = |b: &Body<f64>| {
        let read = topo::test_support::pinned_volume("a bar", &at_rest(b), tol());
        (read.volume, read.volume_pad)
    };
    let (out, pad) = volume(&native);
    // From the lost part of the circle, and from two places inside the arc.
    for from in [1.1, 0.4, 0.75] {
        match import_step(&printed(from), &ImportOptions::default(), tol()) {
            Ok(StepImport::Solid { body, .. }) => {
                let (home, home_pad) = volume(&body.into_body());
                assert!(
                    (home - out).abs() <= pad + home_pad,
                    "{from}: {home} is {out}"
                );
            }
            Ok(other) => panic!("one solid: {other:?}"),
            Err(e) => panic!("started at {from} of the arc: {}", e.render()),
        }
    }
}
```
