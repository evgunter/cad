# Delta read of PR 9767 (face-pair door), fix pass, frozen head `88cccd8c0f`

Brief: `briefs/face-pair-delta-1.md` (`oneround/briefs` @ `454b32715f`), with the fix list
`briefs/face-pair-fix-list.md`. The unit is `git diff 767422686f...88cccd8c0f` (65 files),
and I read the lane's first-parent commits from `b72f9938aa`. I read the PR body (it is
current) and its thread. The thread has no issue comments and no review comments, so I
glimpsed no other review. The other reviewer's report was not looked for.

## Verdict

**MERGEABLE AFTER SMALL FIXES. Nothing found that goes to Ev.**

- The fix pass closes both of my MAJORs. On every input I tried, the door's answers (One,
  Two, in band, unread, `InsideDisagrees`) stand on points of the faces read.
- No valid body I built refuses `InsideDisagrees`: 35 faces of curved and planar fixtures,
  besides the lane's meter.
- `read` did not panic at any ε step, scalar or span I tried, curved faces included.
- A8's re-read adds no finding to the good bodies I built. The beam and corner rows'
  new assertions are at least as strong as the ones they replace.
- C3's bound is right for cylinders and cones. One sentence of its proof states the
  cylinders' inequality backwards (NOTE-1).

What is left is two MINORs (a fence false red, and three cited pin sites the row does not
cover) and NOTEs on words and coverage. **No hosted CI ran on this head**: the PR is a draft,
and every job of run 51268304365 skipped. Green rests on the lane's local runs and mine.

## Findings

### MINOR

**MINOR-1. The known-point fence refuses a correct turbofish call: it reports the owner as
unreadable instead of reading it.** DEMONSTRATED.
`scripts/gates/known_point_fence.py` (the call matcher); doc at `known-point-fence.sh:22`;
the body's deviation 13 and Gate changes.
- Both say a call is read through a turbofish (`Reach::<T>::of_span(`).
- It is not. In a scratch worktree of head I changed `face_reach.rs:348` to
  `Reach::<T>::of_face_region(` and kept its correct `reason = "known-point: …"`. The gate
  then reds: `UNREAD crates/topo/src/face_reach.rs:348: a call of a known-point
  constructor's name whose owner the fence cannot read`.
- The turbofish on the method (`<seg>::<name>::<…>(`) is read. The one on the type
  (`<seg>::<…>::<name>(`) is not.
- It fails in the safe direction: A7's regression is closed. A turbofish call with a wrong
  reason also fires (`UNREAD`), as do an alias (`UNREASONED`) and an aliased
  `InsidePoint::placed` (`UNREASONED`).
- But the doc and the body describe a reading the script does not do. A future correct
  call gets a red that blames the owner.
- The selftest's turbofish case (`plant_turbofish_call`) plants no reason, so it cannot
  tell "read and unreasoned" from "unread".
- Fix: read the type's turbofish, or say in the doc and the body that a type turbofish is
  reported unread. Either way, add a selftest case with a correct reason.

**MINOR-2. Three of census.rs's raised engine-leaves sites are cited to a row whose move
does not retire them.** BY-INSPECTION.
`crates/topo/src/census.rs:27030`, `:27032`, `:27142`, all in the new `in_band_readers`
test module.
- They name `ContactRecords` and `crate::Contact::of`, the contact records of
  `boolean/records.rs`, and `crate::boolean::contact_verify::PAIR_INSIDE_UNREAD`.
- Each carries `// engine-leaves: row work/onecopy/the-face-pair-doors-reading-is-declared-in-the-boolean-engine-while-the-merge-takes-its-verdict`.
  That row moves the face-pair reading (`SameCarrier`, `PairVerdict`,
  `carrier_pair_decided`, `PairUnread`, and by extension `FacesParted`, `UnpartedReading`,
  `InsideGap`), and none of these three.
- The other 15 census sites and the 3 merge_faces.rs sites are that reading, and the row
  covers them (claim 7).
- The count is 184 → 202 with 19 markers. Fix: re-cite these three to a row that moves
  them, or spell them so they name no engine door.

### NOTE

**NOTE-1. C3's proof states the cylinders' first inequality backwards; the bound holds.**
BY-INSPECTION. `crates/geom-brep/src/claim.rs`, `Tilt`'s doc.
- It says "`q` stands off the second axis by at most its distance from the first plus the
  first axis's distance from `site + t·a₂`", i.e. `d₂(q) ≤ d₁(q) + d(p₂, L₁)` with `p₂`
  `q`'s foot on `L₂`.
- That is false: take `q` on `L₁` at `R` from the site, with the axes crossing at angle θ.
  Then `d₂ = R sin θ`, while the right-hand side is `R sin θ cos θ`.
- What the triangle inequality gives through `p₂` is the other direction:
  `d₁(q) ≤ d₂(q) + d(p₂, L₁)`. With `|(site − foot) + t(a₂ − σa₁)| ≤ width + rate·|t|` and
  `|t| ≤ |q − site|`, it is sound.
- The "other way round" half is the missing direction, through `p₁ = foot + s·a₁`:
  `d₂(q) ≤ d₁(q) + d(p₁, L₂)`, with `|s| ≤ |q − site|` because the foot is the site's
  projection. It is right.
- So both directions are proved and the far distance from the site alone suffices. Only
  the first sentence's direction is wrong.
- The cones' half is right: the line distance `|(apex₁ − apex₂) × r̂| ≤ width`; the
  angular slack `ψ ≤ θ + |Δα|` by the triangle inequality on directions (the double cone's
  mirror nappe included); `sin(φ+ψ) ≤ sin φ + sin ψ`; and the chord `2 sin(θ/2) ≥ sin θ`.
- The proof needs the site on the second axis. `Reach::foot_on` puts it there (`axis.at`
  of the window's middle), to rounding.
- The lane's 400-pair sampling row is red under both tilt mutants I planted (below).

**NOTE-2. A4's row covers planes only, and planes never reach the tilt or `met`.**
DEMONSTRATED (probe), BY-INSPECTION (row).
- `two_parallel_faces_at_the_escalation_edge_are_answered_or_refused_never_a_panic`
  (`verdict_rows.rs:620`) steps two bricks' faces. Planes have no `Tilt`, so `met`'s
  `Disjoint` (which still panics on an in-band gap as well as a past one) is not exercised.
- I added the curved case: two coaxial half-turn-or-narrower cylinder walls, the first's
  carrier swapped to radius `1 − δ`, so its boundary stands `δ` off its own carrier.
  Spans 1e-4 to 1, `δ/ε` ∈ {0, 0.5, 0.99, 1.01, 1.5, 3, 9, 9.99, 10.01, 11, 20}, at
  `f64` and `Interval`.
- No panic. At δ ≤ 0.99ε: One. At 1.01–9.99ε: `InsideDisagrees` (NOTE-3). At ≥ 10.01ε:
  Two, at face b's own vertices.
- `met` never misses here, because the face's cover is met with its carrier shell: its
  stand-off range is `[−δ, 0]`, which holds the tilt's `[−δ, −δ]`.
- Worth lifting as a row beside the planes'.

**NOTE-3. `InsideDisagrees` is also reached by a face whose boundary stands between ε and
Kε off its own carrier.** DEMONSTRATED.
- On the walls above at δ = 1.01ε to 9.99ε, the placement door mints points like
  `(0.981, 0.194, 0)` on a wall spanning `|u| ≤ 0.05`, 0.145 m off the cover. Their pcurves
  do not mint past ε. A1 refuses, which is right: without it a false `Two` would stand on
  an off-face point.
- The body is invalid (an edge more than ε off its face). But the refusal's words offer
  only "a face whose sense and loops disagree" as the example. They say "one such body",
  so nothing is wrong. A second named cause would help whoever meets it mid-operation.

**NOTE-4. The beam row now finds no escalation at all.** DEMONSTRATED.
- `contact5_gate_and_beam::a_beam_tilted_in_band_reads_thin_on_its_supports` on head gives
  10 findings and 0 `CensusEscalated`. They are two `ThinInBand` face pairs, two edge-face
  overlaps and four edge-edge crosses at the pivot edge, and two solid pairs "touch,
  overlap undecided".
- The raised edge's in-band question, which the old row asserted escalated, is absorbed by
  the thin pair.
- The new assertions are no weaker: exact `thin == 2`, both solid refusals by their words,
  crosses > 0, and the gate refusing the body.
- The row doc says what it read before, but not that no escalation remains. One clause.

**NOTE-5. Class F does not say which way it moved.**
- "A low ridge … changed class": my 13ε strip folded at 1° (ridge 0.23ε) went from base
  `Distinct` (two carriers) to head `SameOpposite` (one carrier), and the union then built.
- For a user that is "newly one face / newly built", and it belongs in D's words, not
  only "changed class". Sound by the claims (every point within 0.23ε).

**NOTE-6. No hosted CI on the frozen head.** The PR is a draft: run 51268304365 (`CI`,
pull_request) is green only because every job skipped, and `b2a988f01e` has one failed
"merge ref" run and nothing else. Every green in the body is local. I did not re-run the
tour walk at 1e-12 (2335 s by the body, at `b2a988f01e`).

## Per claim

1. **A1, no `Two`/`One` on a point outside the face beyond the documented uncaught case;
   no valid body newly refuses `InsideDisagrees`: HOLDS.**
   - My MAJOR-1 walls (the second's sense flipped by the bit alone) now refuse
     `InsideDisagrees` at k = 5, 8, 10, 12, 15, 19. At k = 20 and 25 they read `Two`
     at `(1, 0, 0.5)`, a point of the wall.
   - `face_region_inside` over every face of 13 curved and planar fixtures (35 faces:
     sphere caps at five heights, three cone caps, two cone bands, the seamless drum, the
     bicylinder, the ringed box) refuses nowhere.
   - The 4 calls the lane counts are on the inside-out bicylinder
     (`node_probe_rows.rs:153`, `bicylinder(false)`), which `finish` refuses with
     `CurvedSenseInverted`. So 4 calls in one row holds.
   - `One` rests only on the claims over boundary-built regions. The inside regions feed
     only the Some door (`read`, after `inside_pass`).
   - A1's rule is as ruled. `with_inside` asks `check_unlogged(INSIDE_ON_COVER, …)`: it
     refuses `Positive` (past the band) and a gap with an invalid margin, and hulls every
     other gap. A gap already held is asked nothing.
   - The NaN arm refuses (`Err(diag) if diag.margin.is_invalid()`), and a non-finite
     point refuses `NotAPoint`.
2. **A2/A3, an inside point known only on its own face's region; the record true for each
   kind: HOLDS** (by inspection plus rows).
   - The token is minted in `face_reach::inside_point` and consumed by `with_inside`
     inside `face_region_inside`, which takes one face and that face's region and returns
     `Inside { region, known }`. No token leaves.
   - `inside_pass` calls it per face, zipping `side.faces` with that face's held reach.
     My M5 shape (one face's points into every face) can no longer be written in `read`.
   - The pass comes from the placement itself: `face_placement_passed` returns
     `PlacementPass::Plane(margin)` with the on-plane decision's margin under
     `carrier_pair_inside_point`, or `CurvedInterior`.
   - The curved boundary pass is never minted, so `Placed::CurvedBoundary` is gone, as
     A3 asked.
   - `face_placement_charted` is now that function's projection. It is equivalent to the
     old `placement_unheld` path: plane → `contfp_decided`; curved → boundary, then
     interior.
   - My membership rows, ported, still pass: L, U, comb, holed top, lunes (all
     `CurvedInterior`), and sided walls across the seam.
3. **A4, no panic on a finite body at a knife edge, at any ε or scalar: HOLDS against
   every attempt** (NOTE-2).
   - The cover-against-points knife edge now refuses in band (`first_in_band`), quoting
     the point. The same applies in `faces_parted`'s `Nonzero` arm.
   - `Disjoint` stays a panic as ruled, and its message and `# Panics` name both causes.
   - I could not reach it from a finite body: radius-shifted coaxial walls, in band and
     past, at both scalars.
4. **A8, no good body gains a finding, and nothing base's gate refused is now accepted:
   HOLDS on what I built.**
   - A unit cube flush beside a 20-wide slab whose top tilts 0.9ε and 2ε per unit (with
     the walls' rest recorded). The tops read `Two`, and `faces_parted` puts them in the
     planar arm's unread list. The whole census reports 0 findings at both tilts, and at
     k = 0. At 0.5ε (far edge 10ε, the escalate edge) and at 0.9ε on a 5-wide slab, the
     pair is in band at the door itself and gives 3 findings, which is not A8's path.
   - The beam row: NOTE-4.
   - The corner row's `f64` member now asserts a decided `InstanceInterference` and two
     `EdgeFacePierce`s in place of `MayOverlap`/`Sunk`. That is stronger, and the gate
     refuses it on both sides.
   - The wide-plate rest is measured and filed
     (`work/lever/a-recorded-rest-on-a-plate-much-wider-…`): main and branch refuse it
     alike.
5. **C3's equivalence: RIGHT** for cylinders and cones (NOTE-1 for the one sentence).
   - M4 (width dropped) is red in geom-brep's own rows: the torus row, the sphere row and
     the sampling row.
   - A new mutant, the cones' rate without the axes' tilt, is red in the sampling row.
6. **B1, the census readers on a pair tilted in band and on an unread one: RIGHT.**
   - `one_carrier`: in band and unread read by their decided orientation. A reading
     spanning past the band is unread; that check is now applied to `Unread` too, which
     tightens the first head.
   - The crossing backing (`census.rs:6759`) and `pair_contact` are its two readers, as
     the body says.
   - `confirm_face_pair`: in band escalates quoting `carrier_pair_every_point`; unread is
     `NotCertifiable { PAIR_INSIDE_UNREAD }`, with no escalation; `InsideDisagrees` is
     `CensusUnsupported`.
   - The planar arm re-reads a `Two` through `faces_parted`.
   - Each has its row (`in_band_readers`, and the planar arm's rows).
7. **F58 off the log; the two raised counts covered by the cited row: F58 HOLDS; counts
   MOSTLY** (MINOR-2).
   - `check_unlogged` hands an escalation only to an enclosing `read_in_turn` frame. The
     two `read_in_turn` sites (`census.rs:8606` opposed sink, `geom-brep contact.rs:695`)
     do not reach the face-pair door.
   - The ledger row and its `#[expect]` are in place, and `system-libm-scopes.counts`
     moves by the two `#[expect]`s.
8. **My findings, fixed as the list says, no new instance: HOLDS**, with MINOR-1 on how
   A7 is fixed.
   - MAJOR-1: refused (claim 1); the body's class C says why it was an artifact.
   - MAJOR-2(a): the radii row and every `claim::` row pass at 1e-12, 1e-6 and 1e-9 (21
     rows). The ulp allowance is stated (deviation 16).
   - MAJOR-2(b): the body reports the tour at 1e-12 green locally (not re-run).
   - MINOR-1 (lint): ruff is clean on `analysis/oneround/face-pair-door/`.
   - MINOR-2 (fence): every regression is caught (MINOR-1 above for how).
   - MINOR-3 (M5): structurally closed (claim 2).
   - MINOR-4 (class B): reworded to "wide, of any length".
   - MINOR-5 (silent reader): named, with rows.
   - MINOR-6 (M10): proven equivalent, and the code now reads the site alone.
   - MINOR-7: the torus claim row is added and red under M4.
   - NOTE-1: both causes named. NOTE-2: an unsigned `Two` now quotes no decision. NOTE-4:
     filed (`work/lever/the-face-pair-doors-orientation-and-two-readers-still-lever-at-a-ball.md`).
     NOTE-5: fixed. NOTE-3: left, as listed.
9. **The classes A–F say what moves for a user, none missing: HOLDS, apart from NOTE-5's
   words.**
   - The only newly refusing classes of valid bodies are B (faces a few band-widths wide)
     and C (pairs tilted in band, cylinders k = 10–19). Both were already before Ev's
     adjudication and are stated.
   - A1's refusal is reached only by invalid bodies: the mis-sided face, and NOTE-3's
     off-carrier face. A8 moved no gate verdict I could find.
   - I found no further class.

## What I executed

All runs were on a clean worktree of `88cccd8c0f` with its own target dir (`Compiling topo` /
`Compiling geom-brep` confirmed), in the foreground. Probes were appended to existing test
files and not committed; the patch is below.

- `cargo test -p topo -p geom-brep --no-run` (built).
- `cargo test -p topo --lib -- review_d1_`, five times as probes were added.
  - `review_d1_off_carrier_walls_at_the_band`: 88 readings × 2 scalars, no panic.
  - `review_d1_mis_sided_walls`, `review_d1_sided_walls`,
    `review_d1_inside_points_lie_in_their_faces`, `review_d1_gap_print`,
    `review_d1_claims_print`, `review_d1_curved_fixtures_inside_agree`.
- `cargo test -p topo --lib -- review_d1_aligned_tops`: the A8 probe in
  `opposed_box_review_rows.rs`, with the walls' rest recorded.
- `cargo test -p topo --test all -- a_beam_tilted_in_band`, with a print of the
  findings.
- `CAD_TOLERANCE_EPS={1e-12,1e-6,1e-9} cargo test -p geom-brep --lib -- claim::`: 21/21
  each.
- Mutants in `claim.rs`, each restored after its run:
  - M4 (`half = rate·far`): 3 red (the site-alone sampling row, the torus row, the
    spheres row).
  - The cone rate without `line_tilt`: 1 red (the sampling row).
- Fence plants in a scratch worktree of head, each restored after its run:
  - the turbofish with a wrong reason, and with a correct one: `UNREAD` both;
  - the alias: `UNREASONED`;
  - `InsidePoint::<T>::placed`: `UNREAD`;
  - `use … InsidePoint as IP`: `UNREASONED`;
  - `type IP<T> = …`: passes, as the doc says it cannot see.
- `ruff check analysis/oneround/face-pair-door/`: clean.
- `gh api` (REST): PR 9767's body, its issue and review comments (none), and the check
  runs and workflow runs on `88cccd8c0f` and `b2a988f01e`.
- `scripts/gates/engine-leaves.sh`, run with `LINES_FOR`: OK. It printed no per-line list
  without a base, so MINOR-2 is by reading the markers.

Not run: the tour walk at 1e-12; the slow set; the three-ε suites (out of scope).

## Probe code

The patch applies to `88cccd8c0f`. It appends rows to
`crates/topo/src/boolean/node_probe_rows.rs` (the `review_d1_*` rows, which use the file's
`bicylinder`) and to `crates/topo/src/census/opposed_box_review_rows.rs` (which uses its
`cube_and`/`unread_of`), and adds a print to `crates/topo/tests/contact5_gate_and_beam.rs`.

```diff
diff --git a/crates/topo/src/boolean/node_probe_rows.rs b/crates/topo/src/boolean/node_probe_rows.rs
index 2ba10b3d9b..8803f4d413 100644
--- a/crates/topo/src/boolean/node_probe_rows.rs
+++ b/crates/topo/src/boolean/node_probe_rows.rs
@@ -470,3 +470,312 @@ fn points_inside_a_wall_across_the_seam_lie_in_it() {
         }
     }
 }
+
+// ---- DELTA REVIEW PROBE (PR 9767 @ 88cccd8c0f) ----
+
+fn review_band() -> geom_core::Band {
+    geom_core::Band::linear(Tol::witness()).unwrap()
+}
+
+fn review_word<T: geom_brep::ScalarLanes>(
+    read: &Result<
+        Result<crate::boolean::PairVerdict<T>, geom_brep::CarrierEqError>,
+        crate::boolean::PairUnread,
+    >,
+) -> String {
+    match read {
+        Ok(Ok(crate::boolean::PairVerdict::Two(_))) => "Two".into(),
+        Ok(Ok(crate::boolean::PairVerdict::One(_))) => "One".into(),
+        Ok(Ok(crate::boolean::PairVerdict::TwoKinds)) => "TwoKinds".into(),
+        Ok(Err(geom_brep::CarrierEqError::Undecided { coincidence, .. })) => match coincidence {
+            geom_brep::CoincidenceMeasure::Unread(_) => "Unread".into(),
+            geom_brep::CoincidenceMeasure::Undecided(_) => "InBand".into(),
+            other => format!("Undecided({other:?})").chars().take(40).collect(),
+        },
+        Ok(Err(e)) => format!("Err({e:?})").chars().take(60).collect(),
+        Err(crate::boolean::PairUnread::InsideDisagrees { gap, .. }) => format!("InsideDisagrees[{gap:?}]").chars().take(400).collect(),
+        Err(e) => format!("Unread({e:?})").chars().take(60).collect(),
+    }
+}
+
+/// Two coaxial cylinder walls of radius 1 over `|u| ≤ span/2`, `|z| ≤ 0.5`,
+/// each sided by its loop; the first wall's carrier then swapped to radius
+/// `1 − delta`, so its boundary stands `delta` off its own carrier.
+fn review_off_carrier_walls<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
+    delta: f64,
+    span: f64,
+) -> (Body<T>, crate::entity::FaceKey, Body<T>, crate::entity::FaceKey) {
+    use crate::construction::Construct;
+    use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed, set_sheet_sense};
+    let tol = Tol::witness();
+    let us = (-span / 2.0, span / 2.0);
+    let mut a = Body::<T>::new();
+    let (fa, _) = cyl_wall_sheet_keyed(&mut a, CylFrame::canonical(1.0), CylKey::Bare, us, (-0.5, 0.5), tol);
+    let sense = a.get_face(fa).unwrap().sense;
+    if delta != 0.0 {
+        a.set_face_surface_unvouched_for_tests(
+            fa,
+            FaceSurface::New { surface: CylFrame::canonical(1.0 - delta).surface(tol), sense },
+        )
+        .unwrap();
+    }
+    let _ = crate::pcurves::mint_pcurves(&mut a, tol);
+    set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
+    let mut b = Body::<T>::new();
+    let (fb, _) = cyl_wall_sheet_keyed(&mut b, CylFrame::canonical(1.0), CylKey::Bare, us, (-0.5, 0.5), tol);
+    let _ = crate::pcurves::mint_pcurves(&mut b, tol);
+    set_sheet_sense(&mut b, fb, !geom_brep::FaceSense::ALONG, tol);
+    (a, fa, b, fb)
+}
+
+fn review_off_carrier_at<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
+    delta: f64,
+    span: f64,
+) -> String {
+    let built = std::panic::catch_unwind(|| review_off_carrier_walls::<T>(delta, span));
+    let Ok((a, fa, b, fb)) = built else {
+        return "build panicked".into();
+    };
+    let band = review_band();
+    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
+        review_word(&crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band))
+    }));
+    match read {
+        Ok(w) => w,
+        Err(p) => {
+            let msg = p
+                .downcast_ref::<String>()
+                .cloned()
+                .or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_string()))
+                .unwrap_or_default();
+            format!("PANIC: {}", msg.chars().take(110).collect::<String>())
+        }
+    }
+}
+
+/// A4 probe: a curved face standing off its own carrier by delta in and
+/// around the band, against a coaxial wall: an answer or a refusal, or a
+/// panic (the claims pass's `Disjoint`).
+#[test]
+fn review_d1_off_carrier_walls_at_the_band() {
+    let band = review_band();
+    let eps = band.zero();
+    let mut panics = Vec::new();
+    for span in [1e-4, 1e-3, 0.1, 1.0] {
+        for k in [0.0, 0.5, 0.99, 1.01, 1.5, 3.0, 9.0, 9.99, 10.01, 11.0, 20.0] {
+            let f = review_off_carrier_at::<f64>(k * eps, span);
+            let i = review_off_carrier_at::<geom_core::interval::Interval>(k * eps, span);
+            eprintln!("ROFF span={span:e} delta/eps={k}: f64={f} | Interval={i}");
+            if (f.starts_with("PANIC") || i.starts_with("PANIC")) && k < 10.0 {
+                panics.push((span, k));
+            }
+        }
+    }
+    assert!(panics.is_empty(), "panicked in band: {panics:?}");
+}
+
+/// MAJOR-1 re-run: the mis-sided walls (the second's sense flipped by the
+/// bit alone), the second's axis tilted kε.
+#[test]
+fn review_d1_mis_sided_walls() {
+    use crate::construction::Construct;
+    let tol = Tol::witness();
+    let band = review_band();
+    let half = core::f64::consts::FRAC_PI_2;
+    let mut bad = Vec::new();
+    for k in [5.0, 8.0, 10.0, 12.0, 15.0, 19.0, 20.0, 25.0] {
+        let theta = k * band.zero();
+        let mut a = crate::Body::<f64>::new();
+        let fa = crate::test_support_fixtures::cyl_wall_sheet(
+            &mut a, crate::test_support_fixtures::CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
+        let mut b = crate::Body::<f64>::new();
+        let fb = crate::test_support_fixtures::cyl_wall_sheet(
+            &mut b, crate::test_support_fixtures::CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
+        let sense = a.get_face(fa).unwrap().sense;
+        b.set_face_sense(fb, !sense).unwrap();
+        let read = crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band);
+        let w = review_word(&read);
+        if let Ok(Ok(crate::boolean::PairVerdict::Two(two))) = &read {
+            let q = two.point().point();
+            let on_wall = q.z.abs() <= 0.5 + 1e-9 && q.x >= -1e-9;
+            eprintln!("RMIS k={k} Two at {q:?} on_a_wall={on_wall}");
+            if !on_wall {
+                bad.push((k, q));
+            }
+        } else {
+            eprintln!("RMIS k={k} {w}");
+        }
+    }
+    assert!(bad.is_empty(), "Two at a point of neither wall: {bad:?}");
+}
+
+/// Sided walls, tilted kε: the classes row's cylinders, with the Two's point checked.
+#[test]
+fn review_d1_sided_walls() {
+    use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed, set_sheet_sense};
+    let tol = Tol::witness();
+    let band = review_band();
+    let half = core::f64::consts::FRAC_PI_2;
+    for k in [1.0, 2.0, 9.0, 10.0, 15.0, 19.0, 20.0, 21.0, 25.0] {
+        let theta = k * band.zero();
+        let mut a = Body::<f64>::new();
+        let (fa, _) = cyl_wall_sheet_keyed(&mut a, CylFrame::canonical(1.0), CylKey::Bare, (-half, half), (-0.5, 0.5), tol);
+        let _ = crate::pcurves::mint_pcurves(&mut a, tol);
+        set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
+        let mut b = Body::<f64>::new();
+        let (fb, _) = cyl_wall_sheet_keyed(&mut b, CylFrame::tilted(1.0, theta), CylKey::Bare, (-half, half), (-0.5, 0.5), tol);
+        let _ = crate::pcurves::mint_pcurves(&mut b, tol);
+        set_sheet_sense(&mut b, fb, !geom_brep::FaceSense::ALONG, tol);
+        let read = crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band);
+        let w = review_word(&read);
+        let at = match &read {
+            Ok(Ok(crate::boolean::PairVerdict::Two(two))) => format!("{:?}", two.point().point()),
+            _ => String::new(),
+        };
+        let ins: Vec<_> = crate::face_reach::inside_points_of(&a, fa, band).iter().map(|p| p.0).collect();
+        eprintln!("RSIDED k={k} {w} {at} insideA={ins:?}");
+    }
+}
+
+/// Inside points of non-convex plane faces, holed tops, lunes and seam walls
+/// lie in their faces (the probe's own membership tests).
+fn review_in_polygon(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
+    let mut inside = false;
+    let n = poly.len();
+    for i in 0..n {
+        let (x1, y1) = poly[i];
+        let (x2, y2) = poly[(i + 1) % n];
+        if (y1 > y) != (y2 > y) && x < (x2 - x1) * (y - y1) / (y2 - y1) + x1 {
+            inside = !inside;
+        }
+    }
+    inside
+}
+
+#[test]
+fn review_d1_inside_points_lie_in_their_faces() {
+    let tol = Tol::witness();
+    let band = review_band();
+    for profile in [
+        vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)],
+        vec![(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (2.0, 3.0), (2.0, 1.0), (1.0, 1.0), (1.0, 3.0), (0.0, 3.0)],
+        vec![(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (3.0, 2.0), (3.0, 0.05), (2.95, 0.05), (2.95, 2.0), (0.0, 2.0)],
+    ] {
+        let body = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol).body;
+        let body = crate::test_support::finished("prism", body, tol);
+        let top = crate::test_support_fixtures::face_facing(&body, 1.0);
+        let pts = crate::face_reach::inside_points_of(&body, top, band);
+        eprintln!("RIN prism n={} {:?}", pts.len(), pts.iter().map(|p| p.1).collect::<Vec<_>>());
+        for (q, _) in &pts {
+            assert!((q.z - 1.0).abs() < 1e-12 && review_in_polygon(&profile, q.x, q.y), "{q:?}");
+        }
+    }
+    let body = crate::test_support_fixtures::holed_block::<f64>(3.0, &[1.5], tol);
+    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
+    let pts = crate::face_reach::inside_points_of(&body, top, band);
+    eprintln!("RIN holed n={}", pts.len());
+    for (q, _) in &pts {
+        assert!(!((1.0..=2.0).contains(&q.x) && (0.5..=1.5).contains(&q.y)), "in the hole: {q:?}");
+    }
+    let done = crate::test_support::finished("the bicylinder", bicylinder(true), tol);
+    for (f, _) in done.faces() {
+        let pts = crate::face_reach::inside_points_of(&done, f, band);
+        eprintln!("RIN lune n={}", pts.len());
+        for (q, how) in &pts {
+            let (ra, rb) = (q.x.hypot(q.y), q.x.hypot(q.z));
+            assert!(ra <= 1.0 + 1e-9 && rb <= 1.0 + 1e-9, "{q:?}");
+            assert_eq!(*how, geom_brep::Placed::CurvedInterior);
+        }
+    }
+    for (u0, u1) in [(-0.3, 0.3), (0.2, 6.0), (-3.0, 3.0)] {
+        use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed, set_sheet_sense};
+        let mut a = Body::<f64>::new();
+        let (fa, _) = cyl_wall_sheet_keyed(&mut a, CylFrame::canonical(1.0), CylKey::Bare, (u0, u1), (-0.5, 0.5), tol);
+        let _ = crate::pcurves::mint_pcurves(&mut a, tol);
+        set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
+        let pts = crate::face_reach::inside_points_of(&a, fa, band);
+        eprintln!("RIN sided wall u=({u0},{u1}) n={}", pts.len());
+        for (q, _) in &pts {
+            let mut u = q.y.atan2(q.x);
+            if u < u0 - 1e-12 {
+                u += core::f64::consts::TAU;
+            }
+            assert!((-0.5..=0.5).contains(&q.z) && u >= u0 - 1e-12 && u <= u1 + 1e-12, "off the wall: {q:?}");
+        }
+    }
+}
+
+#[test]
+fn review_d1_gap_print() {
+    let band = review_band();
+    let eps = band.zero();
+    for k in [0.99, 1.01, 3.0, 9.99] {
+        let (a, fa, _b, _fb) = review_off_carrier_walls::<f64>(k * eps, 0.1);
+        let region = crate::face_reach::face_region(&a, fa, band).unwrap();
+        let read = crate::face_reach::face_region_inside(&a, fa, &region, band);
+        let cover = region.region().unwrap().held();
+        let pts = crate::face_reach::inside_points_of(&a, fa, band);
+        for (q, _) in &pts {
+            let (gap, far) = cover.distance_range(&geom::cover::Site::Point(*q));
+            eprintln!("RGAP k={k} q.r-1={:e} gap/eps={} far={far}", q.x.hypot(q.y) - 1.0, gap / eps);
+        }
+        eprintln!("RGAP k={k} read={}", format!("{:?}", read.map(|r| r.known)).chars().take(500).collect::<String>());
+    }
+}
+
+#[test]
+fn review_d1_claims_print() {
+    let band = review_band();
+    let eps = band.zero();
+    for k in [0.99, 1.01, 3.0, 9.99, 12.0] {
+        let (a, fa, b, fb) = review_off_carrier_walls::<f64>(k * eps, 0.1);
+        let sa = a.get_surface(a.get_face(fa).unwrap().surface).unwrap().clone();
+        let sb = b.get_surface(b.get_face(fb).unwrap().surface).unwrap().clone();
+        let region = crate::face_reach::face_region(&a, fa, band).unwrap();
+        let cover = region.region().unwrap().held();
+        let own = cover.stand_off_range(&sb);
+        let aabb = cover.aabb(0.0);
+        let read = geom_brep::claim::all_points_between(&region, &sa, &sb, ["rx_far", "rx_floor"], band);
+        eprintln!("RCLAIM k={k} own={own:?} aabb={aabb:?} all={}", format!("{read:?}").chars().take(200).collect::<String>());
+    }
+}
+
+/// Every face of some curved fixtures: does `face_region_inside` refuse
+/// (an inside point past the band off its own cover)?
+#[test]
+fn review_d1_curved_fixtures_inside_agree() {
+    let tol = Tol::witness();
+    let band = review_band();
+    let mut bodies: Vec<(String, Body<f64>)> = Vec::new();
+    for z in [-0.9, -0.3, 0.0, 0.5, 0.95] {
+        bodies.push((format!("sphere_cap {z}"), crate::test_support_fixtures::sphere_cap(z, tol).0));
+    }
+    for (a, z) in [(0.3, 1.0), (0.8, 0.5), (1.2, 2.0)] {
+        bodies.push((format!("cone_cap {a} {z}"), crate::test_support_fixtures::cone_cap(a, z, tol).0));
+    }
+    for (z0, z1) in [(0.2, 1.0), (0.5, 3.0)] {
+        bodies.push((format!("cone_band {z0} {z1}"), crate::test_support_fixtures::seamless_cone_band(z0, z1, tol).0));
+    }
+    bodies.push(("seamless_drum".into(), crate::test_support_fixtures::seamless_drum::<f64>(1.0, 2.0, tol)));
+    bodies.push(("bicylinder".into(), bicylinder(true)));
+    bodies.push(("ring box".into(), crate::test_support_fixtures::box_with_a_lone_ring(tol).0));
+    let mut bad = Vec::new();
+    for (name, body) in &bodies {
+        for (f, _) in body.faces() {
+            let Ok(region) = crate::face_reach::face_region(body, f, band) else {
+                eprintln!("RFIX {name} {f:?} no region");
+                continue;
+            };
+            let read = crate::face_reach::face_region_inside(body, f, &region, band);
+            let n = crate::face_reach::inside_points_of(body, f, band).len();
+            match read {
+                Ok(r) => eprintln!("RFIX {name} {f:?} known={} n={n}", r.known),
+                Err(e) => {
+                    eprintln!("RFIX {name} {f:?} REFUSED {e:?}");
+                    bad.push(name.clone());
+                }
+            }
+        }
+    }
+    assert!(bad.is_empty(), "{bad:?}");
+}
diff --git a/crates/topo/src/census/opposed_box_review_rows.rs b/crates/topo/src/census/opposed_box_review_rows.rs
index 6bce241808..453d2c271b 100644
--- a/crates/topo/src/census/opposed_box_review_rows.rs
+++ b/crates/topo/src/census/opposed_box_review_rows.rs
@@ -557,3 +557,51 @@ fn good_bodies_whose_two_carriers_are_each_parted_gain_no_finding() {
         assert!(unread.is_empty(), "{name}: no unread pair: {unread:?}");
     }
 }
+
+/// DELTA REVIEW PROBE: a unit cube beside a wide slab whose top tilts
+/// `k·ε` per unit away from the shared edge: the cube's top lies within
+/// the zero band of the slab's plane, the slab's far edge past the band
+/// off the cube's plane. What does the planar arm say of the tops?
+#[test]
+fn review_d1_aligned_tops_beside_a_wide_tilted_slab() {
+    let z = band().zero();
+    for (k, w) in [(0.0, 20.0), (0.5, 20.0), (0.9, 20.0), (0.9, 5.0), (2.0, 20.0)] {
+        let theta = k * z;
+        let body = cube_and(
+            &[(0.0, 0.0), (w, 0.0), (w, 1.0), (0.0, 1.0)],
+            (0.0, 1.0),
+            move |x, y, zz| Point3::new(1.0 + x, y, zz * (1.0 + theta * x)),
+        );
+        let unread = unread_of(&body);
+        let tol = Tol::witness();
+        let lane = <f64 as crate::props::AtRestPolicy>::region_lane();
+        let walls: Vec<crate::entity::FaceKey> = body
+            .face_views()
+            .filter(|f| f.boundary().map(|m| m.vertex()).all(|v| (body.resolve_vertex_point(v, crate::live::Proven).x - 1.0).abs() < 1e-12))
+            .map(|f| f.key())
+            .collect();
+        assert_eq!(walls.len(), 2, "{walls:?}");
+        let records: ContactRecords = [crate::Cited::new(
+            crate::Contact::of(crate::Cell::Face(walls[0]), crate::Cell::Face(walls[1])).unwrap(),
+            crate::Cites::decided(0),
+        )]
+        .into_iter()
+        .collect();
+        let all = census_and_certify(&body, &records, band(), tol, lane);
+        for u in &unread {
+            let v = crate::boolean::carrier_pair_decided(&body, u.a, &body, u.b, band());
+            let w = match &v { Ok(Ok(crate::boolean::PairVerdict::Two(_))) => "Two".to_string(), o => format!("{o:?}").chars().take(60).collect() };
+            let n = |f: crate::entity::FaceKey| body.get_face(f).map(|x| format!("{:?}", body.get_surface(x.surface).map(|s| format!("{s:?}").chars().take(90).collect::<String>()))).unwrap_or_default();
+            eprintln!("RTOPS   pair {:?}/{:?} door={w} a={} b={}", u.a, u.b, n(u.a), n(u.b));
+        }
+        eprintln!(
+            "RTOPS k={k} w={w} unread={} census={} :: {}",
+            unread.len(),
+            all.len(),
+            format!("{unread:?}").chars().take(300).collect::<String>()
+        );
+        for f in &all {
+            eprintln!("RTOPS   {}", format!("{f:?}").chars().take(160).collect::<String>());
+        }
+    }
+}
diff --git a/crates/topo/tests/contact5_gate_and_beam.rs b/crates/topo/tests/contact5_gate_and_beam.rs
index b93f5adcaf..7eec375613 100644
--- a/crates/topo/tests/contact5_gate_and_beam.rs
+++ b/crates/topo/tests/contact5_gate_and_beam.rs
@@ -244,6 +244,8 @@ fn a_beam_tilted_in_band_reads_thin_on_its_supports() {
             )
         })
         .count();
+    eprintln!("RBEAM escalations={} total={}", errors.iter().filter(|e| matches!(e, ValidationError::CensusEscalated { .. })).count(), errors.len());
+    for e in &errors { eprintln!("RBEAM   {}", format!("{e:?}").chars().take(150).collect::<String>()); }
     assert_eq!(thin, 2, "each beam × support face pair is thin: {errors:?}");
     assert!(
         crosses(&errors) > 0,
```
