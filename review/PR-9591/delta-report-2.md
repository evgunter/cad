# Second delta read of PR 9591 after fix pass 2

Frozen head `431f54d571dc768e6514ba258b2a2897ff8529e1`; merge base with
main `02e8b146d2f5cf0fe46d6f989d86173371433053`; the pass is the eight
commits `2703389f5f … c1d1ddfc25` on the first-parent line from
`f226cc42c4`, with two merges of main between them. Brief:
`conic-distance-walk-delta-2.md` at `oneround/briefs` `b0796aea00`.

Isolation: I have opened no other review of this PR, no review branch but
my own, and no PR comment. Glimpsed, as before: the fix list and the PR
body name the other review's branch and restate some of its findings and
its mutant names (its "D4" mutant, its 3,456-arc battery, the "3 per
end"). I read those only as the lane's claims.

## VERDICT

**APPROVE-WITH-FIXES.** No MAJOR.

Both MAJORs of the first delta read are fixed, and I could not make either
come back: the stop end reads as the start (D1), and an end in the band's
gap falls through to exactly main's reading (D2). On 182,160 end-rule arcs
the head gives no in-box answer that fails the standard where main's did
not, and the lane's five transition counts reproduce to the arc. What I
ask for before merge is disclosure and one row, not code (E1, E2); the
rest is recorded.

## Findings

### MINOR

**E1. The unit also refuses on the line door, through the pose; the body
and `cross.rs` say every other door reads as before.**
`pose.rs` l. 943, 1339, 1968 hand `reaches` the three-valued
`run_reading` on every arm, and `reaches` places the touch through
`place_by_runs` (l. 854). `cross`'s own door gate (`three_ways`,
`cross.rs` l. 1484) does not cover it, because the pose runs first. A
straight line touching a cylinder at a slope of 1e-3 to 3e-2 off its axis
(0.06° to 1.7°), with a span end standing within ε of the wall, is
answered on main and refused on the head with
`Pose(Meter { rung: Kappa, row: "curve_face_end_run_budget" })`.

- Measured (Appendix A): 6,048 line/wall spans about a touch, walls of
  r = 0.01, 1 and 100 m, ε 1e-9 and 1e-8, each end 1e-3 ε to 1e3 ε from
  the wall. Main answers 5,760 (both trees refuse the other 288 in band);
  the head refuses **1,226** of them. Slopes 5e-2, 0.1 and 0.7 lose none. Line/sphere (864), circle/wall
  and circle/sphere touches (3,456) are unchanged.
- Smallest body: wall r = 1, line through (1, 0, 0) along
  (0, 0.0175, 0.99985), ε 1e-9, span from 2.5 mm before the touch (the
  end 0.99 ε off the wall) to 81 mm past it. Main: `Tangent`, the touch
  `Inside`. Head: refused.
- Whose: 1,060 of the 1,226 refuse under fix pass 1's comparison (none
  joined against all joined, simulated on the head by mutant P4); 166,
  the spans with both ends within ε, are added by this pass's
  each-end-alone comparison.
- The refusals are sound under the ruling, and none replaces an answer
  that states what the end rule owes: in all 1,226 an end stands within ε
  with the run from the touch truly within ε, and main reads the touch
  `Inside` with no meeting at that end (978), or `Joined` to the one end
  whose run it certified (248). Judged as the body judges
  (`settled_meetings`, which asks nothing of an end), they would count as
  right → refused.
- What is wrong is the account. The body's "On every other door an
  uncertified run reads as not joined, as before" and "No other answer of
  main's is refused on any battery here" are true of `cross`'s gate and of
  batteries that hold no line; `cross.rs` l. 1481–1483 says the same in
  the code. The one row on this path
  (`pose_rows::a_higher_order_contact_escalates_on_kappa`) pins a slope
  main refused too. Ask: state the class with a count, pin one span main
  answered, and file the run certificate's failure on a hugging line
  (at slope 1e-3 it does not certify a run whose far end is 0.03 ε off).
- This is more natural geometry than the D3 class: a straight edge
  tangent to a cylinder at a draft angle, trimmed within millimetres of
  the tangency.

I named this path in the first delta read (D8 e) by reading and did not
probe it then. Confidence: **sure** of the measurements; **likely** that
MINOR is the right weight (it is a sound refusal of answers that were
short of the contract).

**E2. D2's regression is pinned only in the slow set.** Mutant P2 (an end
in the gap reads `Off` again, the defect of fix pass 1) turns one row red:
`end_gap_edge_rows::an_end_at_the_gaps_edge_inside_the_zero_keeps_mains_meeting`,
which `.config/nextest.toml` excludes from the default set (0.22 s). No
default-set row moves. `an_arc_ending_in_the_bands_gap_answers_as_main_does`
cannot see it: its ends are truly in the gap and owe no meeting either
way. A change to `run_within_reading` in a later PR reaches this row only
if that PR's slow-set selection picks it. Confidence: **sure**.

**E3. D4 is disclosed, not closed.** The body's item 6 now says plainly
that the doors answer past the box and that every such answer fails the
standard. `conic_distance.rs` still does not state the box as the walk's
precondition, no row pins what happens past it, and the door does not
refuse. The a = 9,000 m family is unchanged on my batteries: 2 whole-turn
rows, 2 sub-arcs, and now 3 end-rule arcs (was 7; main refuses all).
Confidence: **sure**.

### NOTE

**E4. `RunReading::Off` now also means "not decided".** Its variant doc
(`carrier_distance.rs` l. 189) says "a point of the run decided past the
band's zero"; `run_within_reading` returns it for an uncertified run with
an end in the gap, where nothing was decided. The function's doc says so;
the enum's does not, and a reader matching on `Off` takes a decision that
was not made. **sure**.

**E5. Two redundancies in `place_by_runs`, by mutant.** P5 (drop the
all-joined reading where two ends are uncertain) changes no row and looks
equivalent: wherever joining both changes the place, joining one does.
P1a (drop the re-sort at `place_past`) changes no row, the run being
sorted where it is built; P1 (drop both sorts) turns three rows red. The
ascending contract is held by a comment and two sorts where an ordered
pair type would hold it. **likely**.

**E6. `place_joining` joins by end, not by run.** A root read in two
regions has two runs to the same end on different turns of the carrier
(`span.rs`, `Copies::GAP`, `INSIDE_BACK`). If both are uncertified,
"joined or not" is tried for the pair together, never for one copy
alone. I built no pose that reaches it. **unsure**, by inspection.

**E7. The judge asks little of a meeting held at an end.**
`settled_meetings`: an `End`/`Joined` meeting passes if its end is within
ε and seventeen samples from its parameter to the end are; it need stand
for no true root, and the samples are not a certificate. Enough for the
rows that use it (each also counts meetings at the end), noted for
whoever lifts it elsewhere. **sure**.

**E8. The fuzz row of D10 drew a red again** in my mutant baseline on
this head (`each_window_reading_holds_on_a_dense_distance`; passed on
rerun). Filed by the lane as main's; it will redden hosted runs at
random until fixed. **sure**.

## What was asked

**1. My findings, in the code.**

| Finding | Now | Checked by |
|---|---|---|
| D1 stop-end refusal dropped (MAJOR) | **fixed** | my Appendix-A row of the first delta, unchanged, on the head: `78 met, 118 refused, 0 answered short a meeting` (was 59 short). Battery: flagged → refused 69; no in-box arc flagged on the head but D5's 20. P1 red in 3 rows. |
| D2 gap end read `Off` (MAJOR) | **fixed** | of the arcs both trees answer, 0 differ in which meetings they hold (was 285); 65 differ in a root's last bits only, 2 swap `End` for `Joined` at one end. P2, P3 each red in one row (E2). |
| D3 main's right answers refused | **disclosed and pinned**; count now 95 | below, ask 4 |
| D4 answers past the box | **fixed in part** (E3) | batteries |
| D5 first-harmonic arm | not fixed, main's; pose and bits added to the splice issue | 20 arcs flagged on both trees, the same 20 |
| D6 weak rows | **fixed** | both ends, `assert_eq!` on (39, 39) met and (59, 59) refused, and [50, 50] gap ends |
| D7 stale doc | **fixed** | read |
| D8 two-valued paths | (e) now measured: E1 | Appendix A |
| D9 N1b | accepted as equivalent (the body's argument holds: every closure answers `Some`) | read |
| D10 fuzz seed | filed (`work/oneround/the-window-oracle-fuzz-row-…`), E8 | read |
| F1 (first read) | **fixed** at both ends | as D1, D2 |
| F2–F14 | as the first delta read's table; nothing in this pass touches them (`conic_distance.rs`, `half_angle.rs` unchanged since `f226cc42c4`) | `git diff --stat` |

**2. Uncertified runs and gap ends.** `run_within_reading`
(`carrier_distance.rs` l. 489–535): an end decided `Positive`/`Negative`
returns `Off`; an end whose `decide` is `Err` sets a flag and the run is
read on its pieces; `Uncertified` becomes `Off` only under that flag. Main
has no end check and reads `on` iff the pieces certify. So with an end in
the gap the head is `On` exactly where main is, and not joined otherwise:
the fall-through is main's reading, and its window is the gap as `decide`
reads it at `f64`, no wider. Measured: 6,287 arcs with an end in the gap
answered on both trees, none refused by the head that main answered, none
with a different set of meetings. The paths that read an uncertified run
two-valued are those of D8 (a)–(d), unchanged and main's; the one path
that reads it three-valued outside the conic doors is the pose (E1).

**3. The zero-meeting answers and the a = 9,000 m three.**
- The "3 per end" are on the other battery; I did not run those arcs. On
  the lane's account (end 9.99999947e-13 m off at ε 1e-12, read
  1.0000004e-12 at `f64`) the code path is the one above: gap at `f64`,
  run uncertified, main's reading. By the letter of the standard that is
  an in-box answer short a meeting, identical on main; the margin, 5e-20
  m, is five orders below one ulp of the torus's radius, so no `f64`
  distance tells that end from one in the gap. Not a regression, and the
  ruling leaves it to the open issue. On my own battery the analogous
  ends (140 arcs, the end within ε exactly and in the gap at `f64`) all
  keep the end's meeting. **likely** (read, not run).
- The 3 refused → flagged: `Q[300@-150] W graze-circ s=-1e-7 a=9000`,
  ε 1e-12. One answers no meeting at a start 1.1e-12 rad past the
  crossing; two hold an inside meeting 1.03e-12 and 1.09e-12 m off. The
  door accepts the geometry; it is a 9 km circle, outside the session
  box. Wrong by the standard, out of the box.
- **Does any head answer fail the standard where main's did not?** Yes,
  seven, all that one pose, all outside the box (E3). Inside the box,
  none: 158,775 end-rule answers, 8,857 whole-turn and 7,317 sub-arc
  certified answers, the only flagged ones D5's 20, flagged on main alike.

**4. D3.** 95 arcs on my battery (80 / 11 / 4 at ε 1e-8 / 1e-9 / 1e-12),
the lane's count exactly; every one has an end on the surface and a
torus. The refusals are sound: the far root's run to the held end has a
middle the band reads in the gap, so joined-or-not is undecided, and the
refusal carries the end's meeting in `found`. None of the head's answers
in the class is wrong (the row's 37 are each judged). "Not natural" is a
fair reading of what was measured, with one caveat the body should carry:
the class is a conic within 1e-7 to 1e-5 m of a torus over a radian or
more without lying on it, which nobody draws but which is what a
Villarceau circle or a ring edge looks like after import from a kernel
working at 1e-6 or 1e-7. To meet it a user models a torus, a circle or
ellipse that hugs it at that stand-off and crosses it at least twice, and
trims the conic within ε of the surface near one crossing. E1's class is
the one a user meets first.

**5. Defects the pass introduced.** E1's 166 spans, E2, E4–E6; nothing
that answers wrongly. At `f64`: the pass's one new numerical read is the
end's `decide` on the bare distance, uncharged. Each way its rounding can
flip is harmless: within-ε read as gap falls to the pieces, which certify
(the 140-arc row); gap read as zero reads three ways and at worst refuses;
off against gap both end not joined, as on main. No bound is claimed that
rounding breaks. The restated rows are as strong as the contract they
state (exact counts at both ends, the settled judge on every answer),
subject to E7.

**6. Style**: below.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not: I read the
pass's diff in `cross.rs`, `carrier_distance.rs`, `conic_oracle.rs`,
`pose_rows.rs`, `slack_end_rows.rs` and the test body of
`end_gap_edge_rows.rs`, and `Span::place_root` whole, not the files whole.

- Q1. `PlaceShape` is `RootPlace` with its payload dropped, a second enum
  for one concept, kept in step by `PlaceShape::of`. **likely**.
  `conic_oracle::settled` and `settled_meetings` are two judges of one
  standard with different end clauses; the door rows use the first, the
  end-rule rows the second. **sure** they are parallel, **unsure** it
  matters.
- Q2. "Ascending by `Unjoined`'s contract; read so again here" (E5): a
  comment and a defensive sort doing a type's work. **likely**.
- Q3. Every new row can fail: P1–P4, P6, P7, N1, N4 each redden one to
  three (Appendix B). `end_gap_edge_rows` closes on `reads_in_the_gap ==
  140`, which is a property of this platform's `f64` distance, not of the
  kernel; a libm or codegen change could redden it with nothing wrong.
  **unsure**.
- Q4. `cross.rs` l. 1481–1483 and the body cite "every other door as
  before"; the pose invalidates it (E1). **sure**.
- Q5. `RunReading::Off` (E4). **sure**.
- Q6. Ruling (b) as built is an improvement on fix pass 1 (it returns
  main's 285 meetings). Putting the 140-arc row in the slow set is not
  (E2). **sure**.
- Q7. 140 arcs as 380 lines of frame bits in a source file: I would have
  generated them from the battery's generator with the row indices, which
  the comments already name. Taste. **unsure**.
- The fix-mints-its-defect check: the pass closes "a refusal dropped at
  one end" and "one combination of runs unread"; E6 is the one place I
  see where a combination is still not enumerated.

## Executed, and only read

Executed, on the head and on the merge base (own target dirs, one build
at a time):
- my stop-end row (first delta, Appendix A), unchanged;
- the end-rule battery, 182,160 arcs (19 lying-carrier rows set aside as
  before), judged against the exact oracle. Base → head: right → right
  135,053; refused → right 23,722; right → refused 95; flagged → refused
  69; refused → flagged 3; refused → refused 21,678; flagged → flagged 20;
- the whole-turn battery (18,774 rows) and sub-arc battery (14,082):
  class for class the counts of the first delta read (head 8,857 + 2
  certified, 3,546 refused; sub-arcs 7,317 + 2), as the body says;
- the touch probe of Appendix A (12,960 spans), and again on the head
  with P4 applied;
- ten mutants against 352 door and end-rule rows with the slow set
  (Appendix B).

Hosted run on the head, jobs read: `test (kernel)` 15,303 of 15,304 at
each ε, the one red `geom-core enclosure_mints::every_variant_of_held_is_a_named_mint`
(main's); `slow set` green; lint, app, python, tools, mesh, interval,
corrupt-input, step export green. `demos (tour walk at eps 1e-12)` is
**red**: wall 3's pinned refusal moved. It is red with the same message on
four other PRs' runs this morning (`sectcone/plane-cone-on-the-value`,
`origin/one-split-edge-walk`, `oneround/ev-definite-sign`,
`restfront/planar-loop-simple`), so I take it as main's; the body's
checks section does not mention it.

Only read: the lane's 3,456-arc and 864-arc tables; the "3 per end";
the workspace count 20,788 of 20,791 (the hosted kernel job is my check
of it); E6.

## Appendix A: the touch probe (E1)

`crates/geom-brep/src/curve_face/zz_line.rs`, wired as
`#[cfg(test)] mod zz_line;`, compiles on both trees. Run with
`REVIEW_LINE_OUT=<file>`; diff the files.

| slope | spans main answers and the head refuses (of 864) | of them `Joined` on main | end stand-offs refused (× ε) |
|---|---|---|---|
| 1e-3 | 320 (r = 1, 100) | 32 | 0.03 to 0.99 |
| 1e-2 | 378 | 72 | 0.3 to 0.99 |
| 1.75e-2 | 264 | 72 | 0.9, 0.99 |
| 3e-2 | 264 | 72 | 0.9, 0.99 |
| 5e-2, 0.1, 0.7 | 0 | | |

```rust
//! Reviewer's probe (PR 9591 delta 2): spans about a touch, whose ends
//! stand near the zero band's edge, read through `pose` and `cross`.
#![allow(clippy::unwrap_used, clippy::panic)]

use crate::curve_pair::Span;
use geom::Curve3;
use geom_core::{Band, Point3, Vec3};

fn head(s: &str) -> String {
    s.chars().take(110).collect::<String>().replace(['\n', '\t'], " ")
}

#[test]
fn zz_line_touch() {
    use std::io::Write;
    let Ok(out) = std::env::var("REVIEW_LINE_OUT") else { return };
    let mut f = std::fs::File::create(out).unwrap();
    let frame = || geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for eps in [1e-9_f64, 1e-8] {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        for r in [1.0_f64, 0.01, 100.0] {
            let wall = geom::Surface::Cylinder { frame: frame(), radius: geom::Radius::fixture(r, geom_core::Tol::witness()) };
            let ball = geom::Surface::Sphere { frame: frame(), radius: geom::Radius::fixture(r, geom_core::Tol::witness()) };
            let torus = geom::Surface::Torus { frame: frame(), ring: geom::RingTorus::fixture(2.0 * r, r, geom_core::Tol::witness()) };
            let mut cases: Vec<(String, Curve3<f64>, &geom::Surface<f64>, f64)> = Vec::new();
            for s in [1e-3_f64, 1e-2, 1.75e-2, 3e-2, 5e-2, 0.1, 0.7] {
                let c = Curve3::line(Point3::new(r, 0.0, 0.0), geom_core::UnitVec3::squared(Vec3::new(0.0, s, (1.0 - s * s).sqrt())));
                // delta = s^2 t^2 / (2 r)
                cases.push((format!("line/wall r={r} s={s}"), c, &wall, s * s / (2.0 * r)));
            }
            let c = Curve3::line(Point3::new(r, 0.0, 0.0), geom_core::UnitVec3::squared(Vec3::new(0.0, 0.6, 0.8)));
            cases.push((format!("line/sphere r={r}"), c.clone(), &ball, 1.0 / (2.0 * r)));
            let c = Curve3::line(Point3::new(3.0 * r, 0.0, 0.0), geom_core::UnitVec3::squared(Vec3::new(0.0, 1.0, 0.0)));
            cases.push((format!("line/torus-equator r={r}"), c, &torus, 1.0 / (2.0 * 3.0 * r)));
            for rho in [0.5 * r, 7.0 * r] {
                let c = Curve3::circle(Point3::new(r + rho, 0.0, 0.0), Vec3::unit_z(), geom_core::Size::fixture(rho), Vec3::unit_x());
                // parameter is an angle about the circle's centre; the touch at pi.
                let k = rho * rho * (1.0 / r + 1.0 / rho) / 2.0;
                cases.push((format!("circle/wall r={r} rho={rho}"), c.clone(), &wall, k));
                cases.push((format!("circle/sphere r={r} rho={rho}"), c, &ball, k));
                let c = Curve3::circle(Point3::new(3.0 * r + rho, 0.0, 0.0), Vec3::unit_z(), geom_core::Size::fixture(rho), Vec3::unit_x());
                cases.push((format!("circle/torus r={r} rho={rho}"), c, &torus, rho * rho * (1.0 / (3.0 * r) + 1.0 / rho) / 2.0));
            }
            for (label, c, surface, k) in &cases {
                let at = if matches!(c, Curve3::Line(_)) { 0.0 } else { core::f64::consts::PI };
                let fracs = [1e-3, 0.03, 0.3, 0.9, 0.99, 1.01, 1.5, 5.0, 9.9, 10.1, 30.0, 1e3];
                for d0 in fracs {
                    for d1 in fracs {
                        let (l0, l1) = ((d0 * eps / k).sqrt(), (d1 * eps / k).sqrt());
                        if !matches!(c, Curve3::Line(_)) && l0.max(l1) > 1.0 { continue; }
                        let span = Span::new(c, (at - l0, at + l1));
                        let pose = match super::pose::pose(&span, surface, band) {
                            Ok(p) => head(&format!("{p:?}")).split(['(', ' ', '{']).next().unwrap().to_string(),
                            Err(u) => head(&format!("REF {:?}", u.why)),
                        };
                        let cross = match super::cross(&span, surface, band) {
                            Ok(found) => format!("ANS {}", found.meetings.iter().map(|m| head(&format!("{:?}", m.on_span)).split(['(', ' ', '{']).next().unwrap().to_string()).collect::<Vec<_>>().join(",")),
                            Err(r) => format!("REF {}", r.windows.first().map_or(String::new(), |w| head(&format!("{:?}", w.why)))),
                        };
                        writeln!(f, "{label}\t{eps:e}\t{d0}\t{d1}\t{pose}\t{cross}").unwrap();
                    }
                }
            }
        }
    }
}
```

## Appendix B: mutants on the head

352 rows (the first delta's filter plus `end_gap_edge_rows`, with
`--ignore-default-filter`); baseline 351 of 352, the one red E8's fuzz
row at a drawn seed.

| Mutant | Red rows |
|---|---|
| P1 `Unjoined`'s run as handed (both sorts dropped) | 3: `a_far_roots_run_in_the_gap_beside_a_held_end_refuses`, `a_root_beside_an_end_meets_there_or_refuses`, `a_root_inside_with_both_runs_uncertified_is_refused` |
| P1a the window's re-sort dropped alone | 0 (redundant) |
| P2 a gap end reads `Off` | 1: `end_gap_edge_rows::…keeps_mains_meeting` (slow set only) |
| P3 a gap end's uncertified run stays uncertified | 1: `an_arc_ending_in_the_bands_gap_answers_as_main_does` |
| P4 no each-end-alone reading | 2: `pose_rows::a_higher_order_contact_escalates_on_kappa`, `a_root_inside_with_both_runs_uncertified_is_refused` |
| P5 no all-joined reading where two ends are uncertain | 0 (looks equivalent) |
| P6 the refusal covers the first run only | 1: `a_root_inside_with_both_runs_uncertified_is_refused` |
| P7 an end decided off is ignored | 3: `pose_rows::a_touchs_arc_holds_the_in_band_arc`, `a_far_roots_run_in_the_gap_beside_a_held_end_refuses`, `a_located_root_beside_an_end_meets_there_on_the_quadric_and_ellipse_doors` |
| N1 budget spent reads `Off` | 2 |
| N4 `cross` never three ways | 2 |

```python
import subprocess, sys, shutil, os, re
ROOT='/home/user/cad/crates/geom-brep/src/'
M = {
 'P1-unjoined-run-as-handed': [('curve_face/cross.rs', "                        let (r0, r1) = super::ascending(run);", "                        let (r0, r1) = run;"), ('curve_face/cross.rs', "        .map(|&(_, run, _)| super::ascending(run))", "        .map(|&(_, run, _)| run)")],
 'P1a-window-not-reascended': [('curve_face/cross.rs', "                        let (r0, r1) = super::ascending(run);", "                        let (r0, r1) = run;")],
 'P2-gap-end-reads-off': [('curve_face/carrier_distance.rs', "                Err(_) => an_end_in_the_gap = true,", "                Err(_) => return RunReading::Off,")],
 'P3-gap-end-stays-uncertified': [('curve_face/carrier_distance.rs', "        RunReading::Uncertified(_) if an_end_in_the_gap => RunReading::Off,", "        RunReading::Uncertified(_) if an_end_in_the_gap && false => RunReading::Off,")],
 'P4-no-each-alone': [('curve_face/cross.rs', "    if ends.len() > 1 {", "    if false {")],
 'P5-no-all-together': [('curve_face/cross.rs', "    let mut readings = vec![place_joining(&ends)];\n    if ends.len() > 1 {", "    let mut readings = vec![place_joining(&ends[..1])];\n    if ends.len() > 1 {")],
 'P6-refusal-over-first-run-only': [('curve_face/cross.rs', "        .reduce(|(a0, a1), (b0, b1)| (a0.min(b0), a1.max(b1)))", "        .reduce(|a, _| a)")],
 'P7-decided-off-end-ignored': [('curve_face/carrier_distance.rs', "                Ok(Sign::Positive | Sign::Negative) => return RunReading::Off,", "                Ok(Sign::Positive | Sign::Negative) => {}")],
 'N1-budget-spent-reads-off': [('curve_face/carrier_distance.rs', "        Err(_) => RunReading::Uncertified(None),", "        Err(_) => RunReading::Off,")],
 'N4-cross-never-three-ways': [('curve_face/cross.rs', "    let three_ways = matches!(door, Door::ConicTorus | Door::ConicQuadric);", "    let three_ways = matches!(door, Door::ConicTorus | Door::ConicQuadric) && false;")],
}
FILTER = "test(/conic_distance|curve_face::circle_torus|curve_face::ellipse_torus|curve_face::conic_quadric|curve_face::slack_end_rows|curve_face::end_gap_edge_rows|curve_face::window_rows|curve_face::store_rows|curve_face::rows|curve_face::wall_rows|curve_face::end_rule_rows|curve_face::bracket_rows|curve_face::pose_rows|curve_face::door_reach_rows|half_angle|curve_pair::pose|curve_pair::meet/) and not test(/zz_/)"
names = sys.argv[1:] or list(M)
for name in names:
    saved={}
    ok=True
    for f, old, new in M[name]:
        p = ROOT+f
        s = saved.get(p) or open(p).read()
        saved.setdefault(p, s)
        cur=open(p).read()
        if cur.count(old) != 1:
            print(name, 'ANCHOR COUNT', cur.count(old)); ok=False; break
        open(p,'w').write(cur.replace(old,new))
    try:
        if ok:
            env = dict(os.environ, CARGO_TARGET_DIR='/home/user/review-target')
            r = subprocess.run(['timeout','560','cargo','nextest','run','-p','geom-brep','--ignore-default-filter','--no-fail-fast','-E',FILTER], capture_output=True, text=True, env=env, cwd='/home/user/cad')
            out = r.stdout + r.stderr
            open(f'/home/user/review-scratch/d2/mut/{name}.log','w').write(out)
            fails = sorted(set(re.findall(r'^\s+FAIL \[[^\]]*\] \([^)]*\) geom-brep (\S+)', out, re.M)))
            summ = re.findall(r'Summary.*', out)
            err = 'COMPILE-ERROR' if 'could not compile' in out else ''
            print(name, err, summ[-1] if summ else 'no summary', len(fails), 'red')
            for t in fails[:12]: print('    ', t)
    finally:
        for p,s in saved.items(): open(p,'w').write(s)
    sys.stdout.flush()
```
