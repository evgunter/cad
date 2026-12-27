# Review: `oneround/carrier-touch-stop`, PR 11933

Frozen head `85db36427f5be12a05d0620eaa768af41ec637e0`, against its merge base
`3662f325736a405464bb2ae45d6c252956f4d7db`.

## VERDICT: APPROVE-WITH-FIXES

No answer changed in any window drawn here, at a point or over a box, and every
plant that changes an answer turned a fast row red. The fixes are to the
tracker, one argument in a doc comment, and one row's assertions. The branch
also has to be merged with main, which it conflicts with.

## Findings

No MAJOR.

**MINOR 1. The windows still cut to the floor have no open row, and the text
does not name them all.**
`work/oneround/a-window-over-a-wide-box-is-cut-to-the-floor.md`, "Not closed by
that", and the PR's "Not mended", name a middle outside the face or not placed.
The stop also needs the piece's ball clear of the face's boundary, so a window
whose middle is inside the face and near its edge is halved as before. In my
draws at `f64` (40,000 a tolerance, many aimed at the boundary) 6,293, 7,844
and 10,057 of about 27,400 held windows, at 1e-6, 1e-9 and 1.37e-12, take more
than one piece and never meet the stop. The probe does not split those by
cause. I found no body that costs seconds this way. The gap is written only in
a closed row, so nothing schedules it. Confidence: sure of the text and the
counts; likely that it wants a row of its own.

**MINOR 2. The argument for the stop leaves out the reading that has the last
word.** `Walk::meets_on_the_face` (`carrier_touch.rs`) argues that no half that
keeps the middle is clear of the carrier or off the face. Without the stop the
floor's pieces are not the answer: they run together into a cluster, which
`cluster_off_face` may read by the stretch reading and find off the face, by
`Side::End` or `Side::Out`, though each piece was kept. The conclusion stands,
for a reason that the comment does not give: the middle is farther than
`ℓ + escalate` from the boundary, so it is in no meeting's `within`, and its
run is placed `In` or not read. A later change to the ball's condition would
rest on a proof that does not mention it. Confidence: sure that it is missing;
likely that the reason above is whole.

**MINOR 3. The `sweep` row counts only undecided pieces, and its first
assertion hides the second.**
`a_window_a_box_cannot_settle_is_not_cut_to_the_floor`. With the stop the row
prints `0 pieces, 1 middles`, though one piece is read: its `PieceClear` is
decided `Negative`, and that verdict is not in what the row's bracket holds
after the union. So `pieces` is no count of pieces, and a walk whose pieces
were all decided would pass `pieces <= 100` at any length. Without the stop the
row fails at `middles > 0` ("no window was stopped at its middle") and never
reaches the count that its header gives as the reason it goes red. It does go
red. Confidence: sure.

**NOTE 1. The head conflicts with main**, in `.config/nextest.toml` alone
(`git merge-tree` against main at `76aaa41c3e4`), and the `merge ref` check
on the head has failed. Confidence: sure.

**NOTE 2. No fast row turns on `ItsCentre`'s two conditions.** Giving it for a
foot on the boundary (plant 5), or for a foot inside while the boundary reaches
the ball (plant 10), leaves all 70 rows green. Neither changed an answer in
120,000 windows at `f64`, so neither is a finding by the brief's rule. Plant 5
cannot be reached, since a ball of at least `escalate` clear of the boundary
has no foot on it. Plant 10 says that the second condition is caution, and it
is the one that leaves MINOR 1's windows to the floor. I did not try plant 10
over a box. Confidence: sure of the runs; unsure what plant 10 does over a box.

**NOTE 3. Two rows of the Boolean are red at this head, and neither is this
unit's.** `every_withdrawn_tolerance_stays_withdrawn` fails with the text that
the open row `main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency`
quotes, at the same 4.95e-10. `the_square_wall_arm_agrees_with_the_traced_section`
runs out of gap cells on a pipe along the core's tangent, as the open row
`main-red-the-square-wall-search-runs-out-of-gap-cells-on-a-pipe-along-the-cores-tangent`
says, at my seed `0x5c62c102de9d41c5`. I did not run them on the merge base.
Confidence: likely.

**NOTE 4. The slow set's 1.7 s was 10 s here** (opt 0, load 8 to 9 on 4 cores),
and 113 s without the stop. The comment in `nextest.toml` does not name its
build. Confidence: unsure that it matters, as the row is in the slow set at
either.

## Per claim

**C1. Stands.** Read: the four callers of `window_off_face` (`face_crossings`'
windows through `first_held`, a touch at an end and one inside the span, and
the stretches of `touch_inside` in `reduce.rs`) take `Ok(false)` as "the face
may hold it", which refuses, puts the touch on the face, or keeps the frontier.
Executed: with the stop answering "off the face", 12 rows go red. One
difference by reading only: a cluster whose foot's placement escalates could
answer `Err` where the stop now answers `Ok(false)`. No draw did.

**C2. Stands (executed at `f64`, and read).** 120,000 windows, 40,000 at each of
1e-6, 1e-9 and 1.37e-12, read with the stop and without: 0 differ. Pieces fell
from 1,165,075 to 392,080, from 2,040,383 to 693,503, and from 2,647,755 to
1,101,140. The faces: a unit wall, a wall of radius 0.02, a sphere cap about its
pole and rim, a ring torus (2, 0.5) and a fat one (0.6, 0.5) over the inner
side, and a plane. The curves: lines, circles curving either way (the carrier's
own radii among them) and quadratic splines. Heights: on the carrier, at both
edges of the band to a part in 1e12, in its gap, past it. Touches inside the
face, at its edges and corners, and within `√(K·ε)` of them; windows from 0.2 ε
long, many ending at the span's end. A cone and an elliptic cylinder have no
`reach`, so `off_face` answers `false` before it walks: the claim is empty
there, an apex included (read only). The pieces never read now were read for a
cluster that could not have been off the face, and an answer `false` stands
whatever the others read (read only).

**C3. Stands (executed).** With the stop and without, over boxes from a
rounding to several times the window:

| scalar | ε | windows | stopped | differ | pieces with | without | members read | box wrong |
|---|---|---|---|---|---|---|---|---|
| `Interval` | 1e-6 | 1,800 | 894 | 0 | 249,751 | 424,896 | 10,409 | 0 |
| `Interval` | 1e-9 | 2,100 | 982 | 0 | 494,782 | 895,496 | 12,862 | 0 |
| `Interval` | 1.37e-12 | 300 | 135 | 0 | 123,584 | 199,297 | 1,817 | 0 |
| `Sym<Interval>` | all three | 225 | 90 | 0 | | | 1,836 | 0 |

The symbolic draw is small and is not a fair sample. Two runs
of 400 were killed for memory and count nothing. Of 14 batches of 25, 9 ended,
4 ran out of a 5 GB limit and 1 was stopped by me, so what is counted is what
fitted. I did not find whether the walk or
the probe holds that memory. A larger `Interval` run at 1.37e-12 was stopped
unfinished and is not counted.

No box that answers with nothing left open has a member that answers
otherwise. I also looked for a losing box by reading. A half has to clear the
old middle, so its own middle must be read closer by more than the second-order
term of its bound, on both sides of the old one, while the slope in that bound
widens with the box to first order. I found no pose for it on `Interval`. That
is an argument and not a proof.

**C4. Stands (executed).** With the reading left off the record (plant 7),
41 of the 4,200 `Interval` boxes answer with nothing left open where a member
answers otherwise, and `a_held_window_records_what_every_member_records` goes red, so the row that the
reason names does draw it. The sentence given to `one_sided` is true. A reading
wholly in the band leaves nothing, and there every member stops as the box
does, so nothing calls a refusal terminal that a split could settle (read
only). The row's own count is as the PR says: 391 of 600 answered with nothing
open.

**C5. Stands.** The centre is the foot of the carrier at `(a + b)/2`, the
expression that `Walk::walk` reads its middle at, and `foot` is `distance` on
every carrier with a `reach` (read only). `ball_off_face` is `Nothing` exactly
where it answered `true` before. Plants 5 and 10 as in NOTE 2.

**C6. Stands.** With the stop asked before the end's meeting (plant 6),
`a_span_within_the_band_of_its_ends_is_their_meeting` goes red, and 418 to 428
of 40,000 draws change. A window that comes to the end without lying in its
band is halved into pieces of at least half the floor, which is far longer than
the band, so none of its pieces was ever the end's (read only); windows ending
at the span's end are in the draws of C2, with no difference.

**C7. Stands.** 70 rows of `carrier_touch`, `face_reading` and the stretch, at
1e-9:

| plant | red rows |
|---|---|
| 1 the stop left out | `a_window_on_the_face_is_held_at_its_first_piece`; the `sweep` row |
| 2 no question to the middle | `a_piece_is_cleared_of_the_carrier_past_the_band_and_only_there` |
| 3 the stop on `Unsaid` | 11, `a_span_leaving_the_rim_is_off_the_face_and_one_entering_is_not` among them |
| 4 the stop answers "off the face" | 12, `a_window_on_the_face_is_held_at_its_first_piece` among them |
| 5 `ItsCentre` for a foot on the boundary | none; no answer changes |
| 6 the stop before the end's meeting | `a_span_within_the_band_of_its_ends_is_their_meeting` |
| 7 the reading off the record | `a_held_window_records_what_every_member_records` |
| 8 the stop only on the band's zero | `a_window_on_the_face_is_held_at_its_first_piece` |
| 10 `ItsCentre` with the boundary in the ball | none; no answer changes |

Plants 2, 3, 4 and 6 change answers at `f64`. All four are caught. Plant 2 is
caught by one row, on one pose.

**C8. Three, by reading only.** I searched every user of `geom_core::bisect` and
every `Halve` step.

- `topo::pieced_arc::PiecedArc::pieces_contact` has the same shape. It asks
  whether the arc's point `b.on` is within the band of `q`, and an undecided
  answer halves the piece to the band's zero or `MAX_DEPTH`. Over a box wider
  than the piece, no half reads closer. It cannot take this stop as it is: at a
  point, a later piece may still answer `On`. Confidence: likely.
- `stretch_reading::RunWalk::visit` halves a free piece whose middle is in the
  band's gap, which no half can read clear or on. It stops at the first piece
  at the floor, so it costs a depth and not a tree. Confidence: sure.
- `carrier_distance::walk_pieces` goes on past a middle in the gap to its 64
  pieces; a later middle may still be read off. Capped. Confidence: sure.

`SplineArc::short_of_as` already stops on an end of a piece that is not decided
short, which is this unit's principle in another walk.

## Spec deviations, against `a-window-over-a-wide-box-is-cut-to-the-floor`

- Reported: a middle placed outside the face, or not placed, is still cut to
  the floor.
- SILENT: so is a middle inside the face whose ball the boundary reaches. The
  row's "What closed it" does give the condition (MINOR 1).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The first two matter most.

- **`crates/topo/src/boolean/face_reading.rs:1453`, `ball_off_face`.** One production caller is
  left, `cluster_off_face` (line 1430), which has just asked
  `ball_clear_of_boundary` and so has the whole boundary read a second time.
  The double read was there before. Beside the new three-way door the wrapper
  is a second spelling of one question. Q1, sure.
- **`crates/topo/src/boolean/carrier_touch.rs:409`, the measurement behind C3.** It rests on a
  harness that the PR calls scratch, and nothing takes it again. The row beside
  the site compares a box with its members, and not the walk with and without
  the stop. Q6, likely.
- `crates/topo/src/boolean/carrier_touch.rs:409`, `meets_on_the_face`. It asks nothing of the face:
  that the foot is inside is held by the match arm that calls it. The name says
  "meets" where its doc says "may be a meeting". Q7, likely.
- `crates/topo/src/boolean/carrier_touch.rs:400-417`. The reason is given twice in different words,
  in the doc comment and in the string given to `one_sided`. Q2, likely.
- `crates/sweep/tests/a_ring_beside_a_cone_over_a_wide_box_reads_its_window_once.rs:1`.
  The file's name says "once", and the row allows 100 pieces. Q5, sure.
- `crates/topo/src/boolean/window_question_rows.rs:134`. The new row sets the sheet's side by hand,
  since `wall()` does not. The older row in the file (line 58) uses `wall()` as
  it comes and speaks of a touch "in the wall or off it", which may then be the
  other way round. It was so before this diff. Q5, unsure.

## Rubric

- Idiom and structure: 4. One new enum and one small question on the walk that
  was there; the leftover wrapper costs the point.
- Test quality: 4. Every plant that changes an answer is caught, and the record
  has a drawn row; the `sweep` row's count is not what it says.
- Doc and comment honesty: 4. the comment says itself that over a box the
  stop is no proof, and the reason names a row that does go red; the stretch reading is left out.

## Executed, and only read

Executed, at opt 0 unless said:

- the 70 rows of the touch, the face reading, the stretch and the inside touch
  on the clean head at 1e-6 and 1.37e-12, all green, and at 1e-9 with the
  plants' switch off, all green;
- the same 70 at 1e-9 under each of nine plants;
- `topo`'s `boolean::` rows on the clean head at the default ε: 1,321 run,
  1,319 passed, 2 failed (NOTE 3), 5,612 rows of the binary skipped;
- the `sweep` row alone, as a test target of its own: green, and red without
  the stop (510 undecided pieces);
- the probes, in a release build: 120,000 windows at `f64`,
  4,200 over `Interval` and 225 over
  `Sym<Interval>`, with 26,924 members read.

Only read: the callers (C1), C5's identity of centre and middle, C8, the carriers
with no reach, and the terminal half of C4.

Not run: the plants at 1e-6 and 1.37e-12 as rows (the probes ran 2, 3, 4, 5, 6,
8 and 10 there at `f64`), the merge base, `topo`'s rows outside the Boolean,
`sweep`'s fast set, the seven pairs of round bodies, clippy and the gates.

## Kept

The switch in the walk (`CAD_PLANT`), as a diff on the frozen head, and the
probes, which go to `crates/topo/src/boolean/review_stop_rows.rs`. They are
three ignored rows, run with `N`, `SEED` and `CAD_TOLERANCE_EPS`; I ran them
from a small release example. The seed was 21 at `f64`, 31, 51 and 52 over `Interval`,
and 101 to 104 over `Sym<Interval>`.

````diff
diff --git a/crates/sweep/Cargo.toml b/crates/sweep/Cargo.toml
index 5a9cd73270b..26a3eb3ce3d 100644
--- a/crates/sweep/Cargo.toml
+++ b/crates/sweep/Cargo.toml
@@ -128,3 +128,7 @@ rayon = { workspace = true }
 [[test]]
 name = "all"
 path = "tests/all.rs"
+
+[[test]]
+name = "solo"
+path = "tests/a_ring_beside_a_cone_over_a_wide_box_reads_its_window_once.rs"
diff --git a/crates/topo/src/boolean/carrier_touch.rs b/crates/topo/src/boolean/carrier_touch.rs
index 1fe227d3bb5..98ac0431e02 100644
--- a/crates/topo/src/boolean/carrier_touch.rs
+++ b/crates/topo/src/boolean/carrier_touch.rs
@@ -242,11 +242,36 @@ fn parting<T: Decide>(rho: MedialDistance<T>, bend: T) -> T {
     }
 }
 
+/// REVIEW ONLY: which plant runs, by thread or by `CAD_PLANT`.
+pub(crate) mod plant {
+    use std::cell::Cell;
+    thread_local! {
+        static MODE: Cell<Option<u32>> = const { Cell::new(None) };
+        pub(crate) static PIECES: Cell<u64> = const { Cell::new(0) };
+        pub(crate) static STOPS: Cell<u64> = const { Cell::new(0) };
+    }
+    pub(crate) fn mode() -> u32 {
+        MODE.with(|m| {
+            m.get().unwrap_or_else(|| {
+                let v = std::env::var("CAD_PLANT").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
+                m.set(Some(v));
+                v
+            })
+        })
+    }
+    #[allow(dead_code)]
+    pub(crate) fn set(v: u32) {
+        MODE.with(|m| m.set(Some(v)));
+    }
+}
+
 /// Why the localization walk stopped before every piece settled.
 enum Stopped {
     /// No clusters to answer: more clusters than [`CLUSTER_BUDGET`], or a
     /// place on the face that none could clear ([`Walk::meets_on_the_face`]).
     Unlocalized,
+    /// Plant 4's.
+    Cleared,
     /// A fault a piece's ball read.
     Fault(BooleanError),
 }
@@ -339,6 +364,7 @@ impl<'a, T: geom_brep::ScalarLanes + Bounds> Walk<'a, T> {
         let (carrier, band) = (self.carrier, self.band);
         let half = T::from_f64(0.5);
         let walk = geom_core::bisect::bisect(roots, |(a, b)| {
+            plant::PIECES.with(|c| c.set(c.get() + 1));
             let mid = (a + b) * half;
             let ell = geom_core::bisect::reach(self.speed, (a, b));
             let Some((dist, _, normal)) = foot(self.surface, carrier.eval(mid)) else {
@@ -363,14 +389,20 @@ impl<'a, T: geom_brep::ScalarLanes + Bounds> Walk<'a, T> {
                 ell,
                 curl,
             );
-            let clear = matches!(
-                decide(
-                    CarrierTouchRead::PieceClear,
-                    Margin::of(range.0).zero_as_read(),
-                    band
-                ),
-                Ok(Sign::Positive)
+            let read = decide(
+                CarrierTouchRead::PieceClear,
+                Margin::of(range.0).zero_as_read(),
+                band,
             );
+            if std::env::var("CAD_TRACE").is_ok() {
+                eprintln!(
+                    "TRACE piece dist {:?} ell {:?} clear {:?}",
+                    dist.ends().map(|e| (e.lo(), e.hi())),
+                    ell.ends().map(|e| (e.lo(), e.hi())),
+                    read.as_ref().map_err(|e| format!("{e:?}").chars().take(260).collect::<String>())
+                );
+            }
+            let clear = matches!(read, Ok(Sign::Positive));
             // A piece whose reach does not certify is not halved either.
             let at_floor = !ell.ends().is_some_and(|x| x.hi() > self.floor);
             let piece = Piece {
@@ -407,16 +439,21 @@ impl<'a, T: geom_brep::ScalarLanes + Bounds> Walk<'a, T> {
     /// a window that the floor would clear. A reading that a member may show
     /// clear is then on the record, and no leaf rests on it.
     fn meets_on_the_face(&self, p: &Piece<T>) -> bool {
-        one_sided(
+        // plant 7: the reading left off the record. 8: only a middle in the
+        // band's zero stops. 9: any sign not negative counts as clear.
+        let read = one_sided(
             CarrierTouchRead::MiddleClear,
             Margin::of(p.dist.abs()).zero_as_read(),
             self.band,
             "no proof: a member that shows it goes on to halves that may clear the window the box \
              keeps, and the reading is on the box's record; \
              `a_held_window_records_what_every_member_records` draws it",
-        )
-        .answers(SizedPass::Positive)
-        .is_none()
+        );
+        match plant::mode() {
+            7 => read.prunes(SizedPass::Positive).is_none(),
+            8 => matches!(read.rests(), Ok(d) if d.sign == Sign::Zero),
+            _ => read.answers(SizedPass::Positive).is_none(),
+        }
     }
 
     /// The parameter runs of `(t0, t1)` that may meet the carrier on the
@@ -458,16 +495,36 @@ impl<'a, T: geom_brep::ScalarLanes + Bounds> Walk<'a, T> {
                     Ok(Sign::Zero)
                 )
             });
+            // plant 6: the stop asked before the end's meeting.
+            if plant::mode() == 6
+                && matches!(holds(p.span), Ok(BallHolds::ItsCentre))
+                && self.meets_on_the_face(p)
+            {
+                return Visit::Stop(Stopped::Unlocalized);
+            }
             if at_end {
                 broken = true;
                 return Visit::Settled;
             }
             match holds(p.span) {
+                // plant 1: no stop. 2: no question to the middle. 3: on Unsaid.
+                Ok(BallHolds::ItsCentre) if plant::mode() == 1 => {}
+                Ok(BallHolds::ItsCentre) if plant::mode() == 2 => {
+                    return Visit::Stop(Stopped::Unlocalized);
+                }
+                Ok(BallHolds::Unsaid) if plant::mode() == 3 && self.meets_on_the_face(p) => {
+                    return Visit::Stop(Stopped::Unlocalized);
+                }
                 Ok(BallHolds::Nothing) => {
                     broken = true;
                     return Visit::Settled;
                 }
                 Ok(BallHolds::ItsCentre) if self.meets_on_the_face(p) => {
+                    plant::STOPS.with(|c| c.set(c.get() + 1));
+                    if plant::mode() == 4 {
+                        // plant 4: the stop answers "off the face".
+                        return Visit::Stop(Stopped::Cleared);
+                    }
                     return Visit::Stop(Stopped::Unlocalized);
                 }
                 Ok(BallHolds::ItsCentre | BallHolds::Unsaid) => {}
@@ -491,6 +548,7 @@ impl<'a, T: geom_brep::ScalarLanes + Bounds> Walk<'a, T> {
         match walk {
             Ok(None) => Ok(Some(out)),
             Ok(Some(Stopped::Fault(e))) => Err(e),
+            Ok(Some(Stopped::Cleared)) => Ok(Some(Vec::new())),
             Ok(Some(Stopped::Unlocalized)) | Err(Unwalked) => Ok(None),
         }
     }
diff --git a/crates/topo/src/boolean/face_reading.rs b/crates/topo/src/boolean/face_reading.rs
index 0d9cb166712..2948689f844 100644
--- a/crates/topo/src/boolean/face_reading.rs
+++ b/crates/topo/src/boolean/face_reading.rs
@@ -1491,6 +1491,15 @@ pub(super) fn ball_against_face<T: geom_brep::ScalarLanes + Bounds>(
     band: Band,
 ) -> Result<BallHolds, BooleanError> {
     if !ball_clear_of_boundary(y, face, foot, radius, rho, band)? {
+        // plant 10: a foot inside counts though the boundary reaches the ball.
+        if super::carrier_touch::plant::mode() == 10 {
+            let held = crate::held::Held::constructed(foot, "plant");
+            if let Ok(CurvedPlacement::Trim(Some(FaceContainment::In))) =
+                crate::contain::placement_on_carrier(y, face, held, band).map(|(at, _, _)| at)
+            {
+                return Ok(BallHolds::ItsCentre);
+            }
+        }
         return Ok(BallHolds::Unsaid);
     }
     // OffCarrier → not clear (the foot is on the carrier by construction).
@@ -1498,6 +1507,10 @@ pub(super) fn ball_against_face<T: geom_brep::ScalarLanes + Bounds>(
     match crate::contain::placement_on_carrier(y, face, foot, band).map(|(at, _, _)| at) {
         Ok(CurvedPlacement::Trim(Some(FaceContainment::Out))) => Ok(BallHolds::Nothing),
         Ok(CurvedPlacement::Trim(Some(FaceContainment::In))) => Ok(BallHolds::ItsCentre),
+        // plant 5: a foot on the boundary counts as the centre held.
+        Ok(CurvedPlacement::Trim(Some(_))) if super::carrier_touch::plant::mode() == 5 => {
+            Ok(BallHolds::ItsCentre)
+        }
         Ok(_)
         | Err(
             ContainError::EmptyLoop(_)
diff --git a/crates/topo/src/boolean/mod.rs b/crates/topo/src/boolean/mod.rs
index fbfe0f1bf5a..17517053ebc 100644
--- a/crates/topo/src/boolean/mod.rs
+++ b/crates/topo/src/boolean/mod.rs
@@ -77,6 +77,9 @@ mod carrier_cross;
 #[cfg(test)]
 mod carrier_ladder_rows;
 mod carrier_touch;
+#[cfg(any(test, feature = "test-support"))]
+#[allow(missing_docs)]
+pub mod review_stop_rows;
 pub(crate) mod combine;
 mod face_reading;
 mod faces_first;
````

````rust
//! REVIEW ONLY: the walk with the stop and without it, over the same windows.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, unused)]
use super::carrier_touch::{plant, off_face};
use crate::Body;
use crate::entity::FaceKey;
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, prism_z, set_sheet_sense, sphere_cap_framed};
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::k_stats::Bracket;
use geom_core::test_support::fixture;
use geom_core::{Band, Bounds, Decide, Interval, Point3, Real, Sym, Tol, Vec3};
use std::collections::BTreeMap;
use std::sync::Arc;

fn torus_wall_in<T: Decide + crate::props::AtRestPolicy>(
    sense: bool,
    periods: f64,
    center: Point3<f64>,
    axis: Vec3<f64>,
    u_ref: Vec3<f64>,
    major: f64,
    minor: f64,
    (u0, u1): (f64, f64),
    (v0, v1): (f64, f64),
) -> (Body<T>, FaceKey) {
    let shift = core::f64::consts::TAU * periods;
    let v_ref = axis.cross(u_ref);
    let l = fixture::<T>;
    let lp = |p: Point3<f64>| p.map(l);
    let lv = |v: Vec3<f64>| v.map(l);
    let e = |u: f64| u_ref * u.cos() + v_ref * u.sin();
    let on =
        |u: f64, v: f64| center + e(u) * (major + minor * v.cos()) + axis * (minor * v.sin());
    let mut body = Body::<T>::new();
    // The seed FIRST: a surface added before it has a face is
    // orphan geometry, which `mvfs`'s tier-1 postcondition
    // rejects.
    let seed = body.mvfs(lp(on(u0, v0)), geom_brep::FaceSense::ALONG).unwrap();
    let frame = geom::Frame::new(lp(center), lv(axis), lv(u_ref));
    let torus = body.add_surface(Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(l(major), l(minor), geom_core::Tol::witness()),
        });
    // A PARALLEL at `v`: the torus cut by the plane ⊥ the axis
    // there. Ascending in `u` when `up`, descending otherwise.
    let parallel = |body: &mut Body<T>, v: f64, up: bool| {
        let c = center + axis * (minor * v.sin());
        let radius = major + minor * v.cos();
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(lp(c), lv(axis), lv(u_ref)),
        });
        let (carrier, t0, t1) = if up {
            (
                Curve3::circle(lp(c), lv(axis), geom_core::Size::fixture(l(radius)), lv(u_ref)),
                u0 - shift,
                u1 - shift,
            )
        } else {
            (
                Curve3::circle(lp(c), lv(-axis), geom_core::Size::fixture(l(radius)), lv(e(u1))),
                0.0,
                u1 - u0,
            )
        };
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(torus, plane),
                selector: geom_brep::CurveSelector::Witness(lp(on((u0 + u1) * 0.5, v))),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: l(t0),
            param_end: l(t1),
        }
    };
    // A MERIDIAN at `u`: the torus cut by the plane through the
    // axis at that azimuth. Ascending in `v` when `up`. The
    // descending one is the chord `mef` closes the wall with, whose
    // two faces are the seed and the wall: described as an image in
    // the torus's chart, which the wall wears, since no face wears
    // the cutting plane.
    let meridian = |body: &mut Body<T>, u: f64, up: bool| {
        let spine = center + e(u) * major;
        let description = if up {
            EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(
                    torus,
                    body.add_surface(Surface::Plane {
                        frame: geom::Frame::new(lp(center), lv(axis.cross(e(u))), lv(e(u))),
                    }),
                ),
                selector: geom_brep::CurveSelector::Witness(lp(on(u, (v0 + v1) * 0.5))),
            }
        } else {
            EdgeDescriptionSpec::chart(torus)
        };
        let (carrier, t0, t1) = if up {
            (
                Curve3::circle(
                    lp(spine),
                    lv(e(u).cross(axis)),
                    geom_core::Size::fixture(l(minor)),
                    lv(e(u)),
                ),
                v0,
                v1,
            )
        } else {
            (
                Curve3::circle(
                    lp(spine),
                    lv(axis.cross(e(u))),
                    geom_core::Size::fixture(l(minor)),
                    lv(e(u) * v1.cos() + axis * v1.sin()),
                ),
                0.0,
                v1 - v0,
            )
        };
        EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: l(t0),
            param_end: l(t1),
        }
    };
    let bottom = parallel(&mut body, v0, true);
    let e_b = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            lp(on(u1, v0)),
            bottom,
            Tol::witness(),
        )
        .unwrap();
    let right = meridian(&mut body, u1, true);
    let e_r = body
        .mev(
            MevSite::Fan {
                he1: e_b.he_minus,
                he2: e_b.he_minus,
            },
            lp(on(u1, v1)),
            right,
            Tol::witness(),
        )
        .unwrap();
    let top = parallel(&mut body, v1, false);
    let e_t = body
        .mev(
            MevSite::Fan {
                he1: e_r.he_minus,
                he2: e_r.he_minus,
            },
            lp(on(u0, v1)),
            top,
            Tol::witness(),
        )
        .unwrap();
    let he = body
        .find_half_edge(seed.face, e_t.vertex, e_r.vertex)
        .unwrap();
    let left = meridian(&mut body, u0, false);
    let face = body
        .mef(
            MefSite::Chords {
                he1: he,
                he2: e_b.he_plus,
            },
            left,
            FaceSurface::Shared {
                key: torus,
                sense: geom_brep::FaceSense::of_same_sense(sense),
            },
            Tol::witness(),
        )
        .unwrap()
        .face;
    crate::pcurves::mint_pcurves(&mut body, Tol::witness()).unwrap();
    (body, face)
}

/// xorshift.
struct R(std::cell::Cell<u64>);
impl R {
    fn w(&self) -> u64 {
        self.0.set(self.0.get().wrapping_add(0x9e37_79b9_7f4a_7c15));
        let mut z = self.0.get();
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn u(&self) -> f64 { (self.w() >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn lu(&self, a: f64, b: f64) -> f64 { (self.r(a.ln(), b.ln())).exp() }
    fn p<X: Copy>(&self, of: &[X]) -> X { of[(self.w() % of.len() as u64) as usize] }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind { Cyl, Thin, Cap, Torus, FatTorus, Plane }
const KINDS: [Kind; 6] = [Kind::Cyl, Kind::Thin, Kind::Cap, Kind::Torus, Kind::FatTorus, Kind::Plane];
impl Kind {
    fn dom(self) -> ((f64, f64), (f64, f64)) {
        match self {
            Kind::Cyl => ((0.0, 1.5), (0.0, 1.0)),
            Kind::Thin => ((0.0, 1.5), (0.0, 0.05)),
            Kind::Cap => ((0.0, TAU), (0.3f64.acos(), PI)),
            Kind::Torus | Kind::FatTorus => ((0.0, 1.5), (1.0, 5.0)),
            Kind::Plane => ((-1.0, 1.0), (-1.0, 1.0)),
        }
    }
    fn radius(self) -> f64 { match self { Kind::Thin => 0.02, _ => 1.0 } }
    fn ring(self) -> (f64, f64) { if self == Kind::Torus { (2.0, 0.5) } else { (0.6, 0.5) } }
    /// Point, normal and the two metric scales of the chart.
    fn at(self, u: f64, v: f64) -> (Point3<f64>, Vec3<f64>, (f64, f64), [f64; 2]) {
        let o = Point3::origin();
        match self {
            Kind::Cyl | Kind::Thin => {
                let r = self.radius();
                let n = Vec3::new(u.cos(), u.sin(), 0.0);
                (o + n * r + Vec3::unit_z() * v, n, (r, 1.0), [r, r])
            }
            Kind::Cap => {
                let n = Vec3::new(v.sin() * u.cos(), v.sin() * u.sin(), v.cos());
                (o + n, n, (v.sin().abs().max(1e-3), 1.0), [1.0, 1.0])
            }
            Kind::Torus | Kind::FatTorus => {
                let (a, r) = self.ring();
                let e = Vec3::new(u.cos(), u.sin(), 0.0);
                let n = e * v.cos() + Vec3::unit_z() * v.sin();
                (o + e * a + n * r, n, (a + r * v.cos(), r), [r, a + r * v.cos()])
            }
            Kind::Plane => (Point3::new(u, v, 0.0), Vec3::unit_z(), (1.0, 1.0), [1.0, 1.0]),
        }
    }
    fn body<T: Decide + AtRestPolicy>(self) -> (Body<T>, FaceKey) {
        let tol = Tol::witness();
        match self {
            Kind::Cyl | Kind::Thin => {
                let mut b = Body::<T>::new();
                let (us, vs) = self.dom();
                let f = cyl_wall_sheet(&mut b, CylFrame::canonical(self.radius()), us, vs, tol);
                set_sheet_sense(&mut b, f, geom_brep::FaceSense::ALONG, tol);
                (b, f)
            }
            Kind::Cap => sphere_cap_framed(0.3, geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()), tol),
            Kind::Torus | Kind::FatTorus => {
                let ((us, vs), (a, r)) = (self.dom(), self.ring());
                torus_wall_in::<T>(false, 0.0, Point3::origin(), Vec3::unit_z(), Vec3::unit_x(), a, r, us, vs)
            }
            Kind::Plane => {
                let p = prism_z::<T>(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)], -1.0, 0.0, tol);
                (p.body, p.top_face)
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Case {
    kind: Kind,
    at: (f64, f64),
    /// The tangent's angle, tilt off the tangent plane, height over the carrier.
    ang: f64, tilt: f64, high: f64,
    /// 0 a line, 1 a circle of `r` curving in, 2 out, 3 a quadratic spline.
    curve: u8, r: f64,
    /// The window and the span, in arc length about the touch.
    win: (f64, f64), span: (f64, f64),
    /// Which way the box moves it, along (normal, tangent, across), and a
    /// share for the window's ends.
    mv: [f64; 3], mw: f64,
}

fn draw(g: &R, eps: f64, k: f64) -> Case {
    let kind = g.p(&KINDS);
    let ((u0, u1), (v0, v1)) = kind.dom();
    let sq = (k * eps).sqrt();
    let near = |g: &R| -> f64 {
        let s = g.p(&[1.0, 1.0, -1.0]);
        s * match g.w() % 6 {
            0 => 0.0,
            1 => g.r(0.0, 2.0) * eps,
            2 => g.r(0.5, 2.0) * k * eps,
            3 => g.r(0.0, 3.0) * sq,
            _ => g.lu(eps, 0.3),
        }
    };
    let (mut u, mut v) = (g.r(u0, u1), g.r(v0, v1));
    let mode = g.w() % 6;
    let (_, _, m, _) = kind.at(u, v);
    if mode == 1 || mode == 3 { u = g.p(&[u0, u1]) + if u < 0.5 * (u0 + u1) { 1.0 } else { -1.0 } * near(g) / m.0; }
    if mode == 2 || mode == 3 { v = if kind == Kind::Cap || g.u() < 0.5 { v0 + near(g) / m.1 } else { v1 - near(g) / m.1 }; }
    if mode == 4 && kind == Kind::Cap { v = PI - g.lu(1e-9, 0.1); }
    if mode == 4 && matches!(kind, Kind::Torus | Kind::FatTorus) { v = PI + g.p(&[0.0, g_small(g)]); }
    let (_, _, _, curv) = kind.at(u, v);
    let high = g.p(&[1.0, -1.0]) * match g.w() % 10 {
        0 | 1 | 2 => 0.0,
        3 => g.r(0.0, 1.0) * eps,
        4 => eps * (1.0 + g.p(&[0.0, 1e-12, -1e-12, 1e-6, -1e-6])),
        5 => eps * g.r(1.0, k),
        6 => eps * k * (1.0 + g.p(&[0.0, 1e-12, -1e-12, 1e-6, -1e-6])),
        7 => eps * k * g.r(1.0, 3.0),
        _ => g.lu(eps, 0.05),
    };
    let half = g.p(&[g.lu(0.2 * eps, 10.0 * k * eps), g.lu(k * eps, 0.6), g.lu(1e-5, 0.6), g.lu(0.1, 3.0) * sq]);
    let mid = g.p(&[0.0, 0.0, g.r(-1.0, 1.0), 1.0, -1.0]) * half;
    let win = (mid - half, mid + half);
    let past = |g: &R| g.p(&[0.0, 0.0, eps * g.r(0.0, 3.0), k * eps * g.r(0.0, 2.0), g.lu(eps, 0.4)]);
    let span = (win.0 - past(g), win.1 + past(g));
    let mv = match g.w() % 5 {
        0 | 1 => [1.0, 0.0, 0.0],
        2 => [0.0, 1.0, 0.0],
        3 => [0.0, 0.0, 1.0],
        _ => [g.r(-1.0, 1.0), g.r(-1.0, 1.0), g.r(-1.0, 1.0)],
    };
    Case {
        kind, at: (u, v),
        ang: g.p(&[0.0, 0.5 * PI, PI, g.r(0.0, TAU), g.r(0.0, TAU)]),
        tilt: g.p(&[0.0, 0.0, g.r(-1e-3, 1e-3), g.r(-0.3, 0.3), g.p(&[1.0, -1.0]) * g.lu(1e-9, 1e-2)]),
        high, curve: g.p(&[0u8, 1, 1, 2, 3]),
        r: g.p(&[curv[0], curv[1], g.lu(0.01, 5.0), g.lu(0.3, 3.0)]),
        win, span, mv, mw: g.p(&[0.0, 0.0, 0.0, 1.0]),
    }
}
fn g_small(g: &R) -> f64 { g.r(-0.3, 0.3) }

#[derive(Clone, Debug, PartialEq)]
enum Ans { Off, Kept, Err(String) }

// bounds: review only
fn read<T: geom_brep::ScalarLanes + Bounds + AtRestPolicy>((b, f): &(Body<T>, FaceKey), c: &Case, p: T, band: Band) -> Ans {
    let l = |x: f64| fixture::<T>(x);
    let lv = |v: Vec3<f64>| v.map(l);
    let (q, n, m, _) = c.kind.at(c.at.0, c.at.1);
    // The two chart directions, square to the normal.
    let (tu, tv) = {
        let h = 1e-4;
        let (qu, ..) = c.kind.at(c.at.0 + h, c.at.1);
        let (tu, tv) = if (qu - q).norm() > 1e-9 {
            let a = qu - q; let a = (a - n * a.dot(n)).normalize(); (a, n.cross(a))
        } else { n.orthonormal_basis() };
        (tu, tv)
    };
    let along = (tu * c.ang.cos() + tv * c.ang.sin()).normalize();
    let across = n.cross(along);
    let dir = (along + n * c.tilt).normalize();
    let up = (n - dir * n.dot(dir)).normalize();
    let slide = lv(n * c.mv[0] + along * c.mv[1] + across * c.mv[2]) * p;
    let touch = (q + n * c.high).map(l) + slide;
    let (curve, meter): (Curve3<T>, f64) = match c.curve {
        0 => (Curve3::line(touch, geom_core::UnitVec3::along(lv(dir))), 1.0),
        1 | 2 => {
            let s = if c.curve == 1 { -1.0 } else { 1.0 };
            let cen = touch + lv(up * (s * c.r));
            (Curve3::circle(cen, lv((up * -s).cross(dir)), geom_core::Size::fixture(l(c.r)), lv(up * -s)), 1.0 / c.r)
        }
        _ => {
            use geom_core::spline::{KnotVector, Knots};
            // Runs over arc length [-1.5, 1.5], dipping onto the touch.
            let k = KnotVector::clamped(vec![-1.5, -1.5, -1.5, 1.5, 1.5, 1.5], 2).unwrap();
            let h = 1.5 * 1.5 / (2.0 * c.r) * if c.r > 1.0 { -1.0 } else { 0.2 };
            let pts = vec![touch + lv(dir * -1.5 + up * h), touch + lv(up * -h), touch + lv(dir * 1.5 + up * h)];
            (Curve3::Nurbs(Arc::new(geom::NurbsCurve3::new(Knots::from(k).fixture_at(l), pts, vec![l(1.0); 3]).unwrap())), 1.0)
        }
    };
    let clip = |x: f64| if c.curve == 3 { x.clamp(-1.5, 1.5) } else { (x * meter).clamp(-3.1, 3.1) };
    let w = |x: f64, s: f64| l(clip(x)) + p * l(s * c.mw);
    let (win, span) = if c.curve == 3 {
        ((l(clip(c.win.0)), l(clip(c.win.1))), (l(clip(c.span.0)), l(clip(c.span.1))))
    } else {
        ((w(c.win.0, 1.0), w(c.win.1, 1.0)), (w(c.span.0, 1.0), w(c.span.1, 1.0)))
    };
    let surface = b.proven_face(*f).expect_described().clone();
    let span = geom_brep::curve_pair::Span::new(&curve, span);
    match off_face(b, *f, &surface, &span, win, band) {
        Ok(true) => Ans::Off,
        Ok(false) => Ans::Kept,
        Err(e) => Ans::Err(format!("{e:?}").chars().take(60).collect()),
    }
}

fn with<R>(mode: u32, f: impl FnOnce() -> R) -> (R, u64, u64) {
    plant::set(mode);
    plant::PIECES.with(|c| c.set(0));
    plant::STOPS.with(|c| c.set(0));
    let r = f();
    plant::set(0);
    (r, plant::PIECES.with(|c| c.get()), plant::STOPS.with(|c| c.get()))
}
fn env(k: &str, d: u64) -> u64 { std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d) }

#[cfg_attr(test, test)]
#[cfg_attr(test, ignore = "review probe")]
pub fn at_a_point() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (eps, k) = (band.zero(), band.escalate() / band.zero());
    let g = R(std::cell::Cell::new(env("SEED", 1)));
    let bodies: BTreeMap<Kind, _> = KINDS.iter().map(|&k| (k, k.body::<f64>())).collect();
    let (mut tally, mut pieces, mut differ) = (BTreeMap::new(), [0u64; 2], Vec::new());
    let mut plants: BTreeMap<(u32, &str), u64> = BTreeMap::new();
    let n = env("N", 20000);
    for i in 0..n {
        let c = draw(&g, eps, k);
        let b = &bodies[&c.kind];
        let (with_it, p0, s) = with(0, || read(b, &c, 0.0, band));
        let (without, p1, _) = with(1, || read(b, &c, 0.0, band));
        pieces[0] += p0; pieces[1] += p1;
        let name = |a: &Ans| match a { Ans::Off => "off", Ans::Kept => "kept", Ans::Err(_) => "err" };
        *tally.entry((c.kind, name(&with_it), s > 0, p1 > 1)).or_insert(0u64) += 1;
        if with_it != without { differ.push(format!("#{i} {c:?}: with {with_it:?} ({p0}) without {without:?} ({p1})")); }
        for m in if env("PLANTS", 1) == 1 { vec![2, 3, 4, 5, 6, 8, 10] } else { vec![] } {
            let (a, ..) = with(m, || read(b, &c, 0.0, band));
            if a != with_it {
                let way = if a == Ans::Off { "clears" } else { "keeps" };
                *plants.entry((m, way)).or_insert(0) += 1;
            }
        }
    }
    println!("eps {eps:e} K {k}: {n} windows at f64, differ {}; pieces with {} without {}", differ.len(), pieces[0], pieces[1]);
    for d in differ.iter().take(8) { println!("  DIFFER {d}"); }
    for (t, n) in &tally { println!("  {t:?}: {n}"); }
    println!("  plants that change an answer: {plants:?}");
}

struct Boxes { n: u64, differ: Vec<String>, off_new: u64, kept_new: u64, err: u64, pieces: [u64; 2], certified: [u64; 3], wrong: Vec<String>, wrong7: Vec<String>, wrong1: u64, stops: u64, member: u64 }

// bounds: review only
fn boxes<T: geom_brep::ScalarLanes + Bounds + AtRestPolicy>(
    g: &R, band: Band, n: u64, over: &[(Kind, (Body<T>, FaceKey))], points: &BTreeMap<Kind, (Body<f64>, FaceKey)>,
    param: impl Fn(f64) -> T, t: &mut Boxes,
) {
    let (eps, k) = (band.zero(), band.escalate() / band.zero());
    for _ in 0..n {
        let c = draw(g, eps, k);
        let w = 0.5 * (c.win.1 - c.win.0);
        let half = g.p(&[0.0, 1e-16, 0.1 * eps, 0.7 * eps, 3.0 * eps, k * eps, 0.01 * w, 0.3 * w, w, 5.0 * w, 1e-5, 1e-3]);
        let b = &over.iter().find(|(k, _)| *k == c.kind).unwrap().1;
        let run = |mode| {
            let f = Bracket::open();
            let r = with(mode, || read(b, &c, param(half), band));
            let log = f.finish();
            (r, log.escalations.is_empty())
        };
        let ((a0, p0, s0), sure0) = run(0);
        let ((a1, p1, _), sure1) = run(1);
        let ((a7, ..), sure7) = run(7);
        t.n += 1;
        t.stops += u64::from(s0 > 0);
        t.pieces[0] += p0; t.pieces[1] += p1;
        t.certified[0] += u64::from(sure0); t.certified[1] += u64::from(sure1); t.certified[2] += u64::from(sure7);
        if a0 != a1 {
            match (&a0, &a1) {
                (Ans::Off, _) => t.off_new += 1,
                (Ans::Kept, Ans::Off) => t.kept_new += 1,
                _ => t.err += 1,
            }
            t.differ.push(format!("{c:?} ±{half:e}: with {a0:?} ({p0}, sure {sure0}) without {a1:?} ({p1}, sure {sure1})"));
        }
        if sure0 || sure7 || sure1 {
            let pb = &points[&c.kind];
            let mut ps: Vec<f64> = (-4..=4).map(|j| half * f64::from(j) / 4.0).collect();
            for _ in 0..4 { ps.push(g.r(-half, half)); }
            for e in [eps, k * eps] { for s in [1.0, -1.0] { for h in [0.0, c.high, -c.high] { for by in [0.999, 1.001] {
                let q = s * e * by - h; if q.abs() <= half { ps.push(q); } } } } }
            for q in ps {
                t.member += 1;
                let (m, ..) = with(0, || read(pb, &c, q, band));
                if sure0 && m != a0 { t.wrong.push(format!("{c:?} ±{half:e} box {a0:?} at {q:e}: {m:?}")); break; }
                if sure1 && m != a1 { t.wrong1 += 1; break; }
                if sure7 && m != a7 { t.wrong7.push(format!("{c:?} ±{half:e} box {a7:?} at {q:e}: {m:?}")); break; }
            }
        }
    }
}
fn say(name: &str, band: Band, t: &Boxes) {
    println!("{name} eps {:e}: {} windows ({} stopped), differ {} (newly off {}, newly kept {}, an error {}); pieces with {} without {}; no escalation with {} without {} unrecorded {}; {} members; box wrong with {} without {} unrecorded {}",
        band.zero(), t.n, t.stops, t.differ.len(), t.off_new, t.kept_new, t.err, t.pieces[0], t.pieces[1], t.certified[0], t.certified[1], t.certified[2], t.member, t.wrong.len(), t.wrong1, t.wrong7.len());
    for d in t.differ.iter().take(6) { println!("  DIFFER {d}"); }
    for d in t.wrong.iter().take(6) { println!("  WRONG {d}"); }
    for d in t.wrong7.iter().take(3) { println!("  WRONG-UNRECORDED {d}"); }
}
fn fresh() -> Boxes { Boxes { n: 0, differ: vec![], off_new: 0, kept_new: 0, err: 0, pieces: [0; 2], certified: [0; 3], wrong: vec![], wrong7: vec![], wrong1: 0, stops: 0, member: 0 } }

#[cfg_attr(test, test)]
#[cfg_attr(test, ignore = "review probe")]
pub fn over_a_box() {
    let band = Band::linear(Tol::witness()).unwrap();
    let g = R(std::cell::Cell::new(env("SEED", 2)));
    let points: BTreeMap<Kind, _> = KINDS.iter().map(|&k| (k, k.body::<f64>())).collect();
    let over: Vec<_> = KINDS.iter().map(|&k| (k, k.body::<Interval>())).collect();
    let mut t = fresh();
    boxes::<Interval>(&g, band, env("N", 10000), &over, &points, |h| Interval::from_bounds(-h, h), &mut t);
    say("Interval", band, &t);
}

#[cfg_attr(test, test)]
#[cfg_attr(test, ignore = "review probe")]
pub fn over_a_symbolic_box() {
    use geom_core::{ParamSymbol, SymBudget, sym};
    let band = Band::linear(Tol::witness()).unwrap();
    let g = R(std::cell::Cell::new(env("SEED", 3)));
    let points: BTreeMap<Kind, _> = KINDS.iter().map(|&k| (k, k.body::<f64>())).collect();
    let mut t = fresh();
    for _ in 0..env("N", 1000).div_ceil(25) {
        let budget = SymBudget { max_degree: 24, max_terms: 4096 };
        sym::with_session(budget, || {
            let over: Vec<_> = KINDS.iter().map(|&k| (k, k.body::<Sym<Interval>>())).collect();
            boxes::<Sym<Interval>>(&g, band, 25, &over, &points, |h| Sym::param_over(ParamSymbol::new(7), Interval::from_bounds(-h, h), -h, h), &mut t);
        });
    }
    say("Sym<Interval>", band, &t);
}
````
