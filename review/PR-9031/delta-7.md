# PR 9031 — delta read 7 (fix pass 6, then the merge of main)

Range: the lane's commits `df09918427..dc055d1b31` and the merge
`951a206348` (main at `4f6580fbc1`), read by `git show --remerge-diff`.
Head read and run: `951a206348d822b157774ea7a78b13d0df5e0c5f`.
PR thread: 0 comments, 0 review comments. The body's "Fix pass 6"
section read in full.

## Verdict: APPROVE-WITH-FIXES

Delta 6's MAJOR is closed: I could not make a held axis panic or leave
a frame past the keep, at any length, and the row that holds it reds
under its mutant. Claims 1 to 4 stand. Claim 5 stands for three of the
four files and fails for the fourth: the merge pinned a sweep row to a
refusal that the merged head no longer gives (M1). One MINOR, three
NOTEs, no MAJOR.

## Findings

**M1 — MINOR, DEMONSTRATED, sure. The merge's resolution in
`band_open_mixed_chain_shapes.rs` is red at ε = 1e-12.**
`a_turned_l_plates_run_builds_at_interval` (`:704`) is pinned
`Tightest::Refuses(assert_shared_row_touch_unsettled)` (`:734`): main's
wrapper around this branch's assertion. On the merged head the fillet
builds, so `built_or_pinned` panics
(`band_closed_mixed_chain_shapes.rs:454`): "turned L-plate, Interval:
built where it is pinned to refuse".
- Run: `CAD_TOLERANCE_EPS=1e-12`, sweep's `all` binary, release.
  The file's 16 rows: 15 pass, this one red. At 1e-6 all 16 pass.
- Sweep's whole fast set at 1e-12 (`nextest --profile ci -p sweep
  --test all`, the one binary): 2,954 of 2,955 pass, this row the one
  red. Sweep's unit tests were not built.
- The body's tight-ε runs name geom-core, geom-brep and topo. Sweep is
  not among them, and this pin is read only at 1e-12, so no run of the
  lane's reached it.
- Not run: the row on main alone or on `dc055d1b31`, and the row with
  the pin changed. So I have not seen that the body built here is the
  right one (the row checks its volume only where it is not pinned).
  That main moved every `assert_touch_escalation` in this file to
  `Tightest::Builds` suggests main's touch now settles and this
  branch's shared row admits, the two together building. That is an
  inference from the diff, not a measurement.

**N1 — NOTE, DEMONSTRATED, sure. No geom-core row holds that a held
axis within the keep is stored bit for bit when its frame is
repaired.** With `Repair::SquareAboutHeldW` always squaring about `w`
read over its length (the first squaring computed and dropped), all of
geom-core passes: lib 1,044 of 1,044, `tests/all` 526 of 526. The new
row asserts only that the stored frame passes the keep. The property
holds on the head (4.4M axes, below); nothing in this crate would see
it go. Other crates' rows were not run under the mutant.

**N2 — NOTE, BY-INSPECTION, sure. M2 is closed by deletion, so there is
no line to check.** Main deleted `crates/geom-core/tests/recourse_roster.rs`
(`8e27e653ed`, closed enums); the merge takes the deletion over the
lane's corrected line. `turned_onto` now takes `site: impl Names` and
reads `self.w()`. Nothing is left that names `self.w`.

**N3 — NOTE, BY-INSPECTION, sure. `crates/geom-core/README.md` "A stored
frame" (`:445`) states a step no code takes, with no *Not yet* beside
it.** It is main's text, untouched by this PR (the README does not
differ from `4f6580fbc1`), and the body says so and names PR 9965 as
carrying the marker. Listed because the fix list asked about that
section.

## The claims

1. **Stands, DEMONSTRATED.** `zz_d7_probe.rs`: 400,000 axes (products of
   turns, `held` of a composed frame's turn, unit axes scaled by `1 +
   k·u` with `k` to ±40 and log-spaced to ±1e9; 13,153 poisoned by
   `held`, as it documents), each through `squared_about`,
   `squared_about_stated`, `aimed` and `from_aim_and_reference`: 0
   panics, worst exact Gram entry 8.999u, none past 9u. The same axes
   as point boxes at `Interval`, 25,000 of them through the four doors:
   0 panics. A second run of 4,000,000 axes scaled within ±7u (so
   `w·w − 1` spans ±14u, both sides of the keep): 0 panics, worst
   9.000u, none past. `zz_d7_ext.rs`: axes from the public
   `UnitVec3::squared` of vectors at every decade from 1e-324 to 1e308,
   with ordinary, tiny and huge references, 56,970 calls at `f64` and
   `Interval`: 0 panics.
   Mutants, `cargo test -p geom-core --lib --release rigid_motion`:
   - the last squaring dropped (`SquareAboutHeldW` returns the frame
     about `w` as held): red,
     `a_frame_about_a_held_axis_is_stored_within_the_keep_at_every_length`,
     the one row of 71. The row carries the reviewed `ring_path` axis
     and `held(m.turn(d))`, as the list asks.
2. **Stands.** Bit for bit, DEMONSTRATED: in both probe runs no axis
   with `|w·w − 1| ≤ 9u` had its bits moved by any of the four doors,
   and no axis past 9u was stored as held (see N1 for what holds it).
   The callers, BY-INSPECTION: I read every production caller of
   `from_aim_and_reference` and `frame_about`. The two changed
   (`plane_plane_blend` `arms.rs:1093`, `Ruling::blend` `:1997`) now
   give their trim lines `frame.axis_unit()`. Of the rest, each either
   returns the frame alone, reads the frame back (`Meridian::axis`
   reads `frame.w()`), or keeps an axis that came from a stored frame,
   a decided door or `UnitVec3::squared` (`axis_of(odd)` in
   `open/planar.rs:426`, the plane's normal in `plane_sphere_blend`,
   the station tangent in `skin.rs`). `ring_path::parallel` reads its
   own `axis` for `phi` before the frame exists, as the body says. An
   axis read over its length differs from the caller's copy in length
   only, by its own defect (some 1e-15 relative), so I found no reader
   that needs the bits of an axis past 9u.
3. **Stands, BY-INSPECTION** on the re-pin, with delta 6's measurement
   (main `[0, 1.33e-12]` stalls, head `[0, 7.67e-13]` answers, the
   reader `Within` on both). Both enclosures contain the true distance,
   zero, and the narrower one is what the stored frame reads to once
   the re-squared twin is gone. `PLANE` leaves the `Interval` list at
   the three placements the body names and nowhere else. I did not
   repeat the bisect.
4. **Stands, DEMONSTRATED.**
   - `relabelled`'s assertion removed: red,
     `a_relabelling_that_would_reflect_a_frame_panics` alone.
   - The walk storing its image as given: red,
     `a_walked_frame_keeps_its_bits_on_f64_dual_and_form_targets`
     alone (delta 6: this mutant passed).
   - The roster line: N2.
5. **Three files stand, one does not.**
   - `rigid_motion.rs`: main's `RigidCheck::*` names on this branch's
     six charged rows plus `det_margin`; main's inline
     `mean.powi(3) + one` row is the one this branch had already
     replaced. Compiles and its rows pass.
   - `pcurve_cache/mutants.rs`: `SITES` is main's 61 less `"frame"`,
     checked entry by entry; the base had 56, main added five, this
     branch removed one.
   - geom-brep's README: this branch's only edit against the base was
     removing "and the chart frame's rounding, `Frame::rounding`" from
     C4. Main rewrote C4 without it. The head's README equals main's.
   - `band_open_mixed_chain_shapes.rs`: M1.

## Style (`docs/prompts/reviewer-style-lane.md`, on the delta)

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 has nothing new to weigh, and Q8:
I did not read sweep's blend rows for what the changed trim direction
moves.

- **S1 (Q4), likely.** Other files still say a held axis is kept, with
  no condition. `ring_path.rs:603`, "The caller's unit axis, turned by
  an exact sign, held", sits on the call whose axis is 11.47u off and is
  now read over its length. Also `ring_path.rs:549` ("held as the unit
  it was squared to"), `section_loops.rs:96` ("`n` kept bit for bit")
  and `on_surface.rs:1320`. The last two are true of their inputs.
- **S2 (Q1), sure.** "Kept bit for bit where its own length passes the
  keep, read over its length where not" is now written in eight places
  (module doc twice, `Repair::SquareAboutHeldW`, `squared_about`,
  `squared_about_stated`, `aimed`, `from_aim_and_reference` twice,
  `frame_about`), in slightly different words. They will drift.
- **S3 (Q5), unsure.** The words say the axis's own length decides. The
  code decides on the whole frame (`held.keeps()`). I found no axis
  where the two differ in 4.4M, and `SquareAboutHeldW`'s own doc says
  only "needs". But nothing holds them equal (N1), and an axis within
  the keep whose frame fell past it would lose its bits silently.
- **S4 (Q3), sure.** In the new row, `keeps_its_bits(..) &&
  exact_gram_within(c)` asserts the second twice (`keeps_its_bits` ends
  in it), and "held keeps it as given" compares the `x` and `z` bits
  and not `y`.
- **S5 (Q7), unsure.** `SquareAboutHeldW` squares about the held axis,
  tests, and squares again. It reads as trying an answer and then
  another, where the rule is a test on one length.
- **S6 (Q2), unsure.** `within_band/rows.rs:367`: the comment cites "PR
  9031" (history in a comment that otherwise states the present), and
  "three and twenty kilometres out" are per-coordinate (the points are
  5.2 km and 28 km from the origin).

## What was executed, and what was only read

Executed, all on `951a206348`, one build directory for this one tree:
the two probe files (copies beside this report, `zz_d7_probe.rs.txt`,
`zz_d7_ext.rs.txt`); four planted mutants (`zz_d7_mutants.py.txt`), one
of them also against the whole of geom-core; the 16 rows of
`band_open_mixed_chain_shapes` at 1e-12 and 1e-6; sweep's `all` binary
fast set at 1e-12. Release builds (debug assertions are on in release
here). The tree was restored after each.

Read only: the callers of claim 2, the census re-pin of claim 3, the
merge's four files against both parents, the body. Not repeated, as the
brief says: the lane's suites, clippy, the gates, the slow set.
