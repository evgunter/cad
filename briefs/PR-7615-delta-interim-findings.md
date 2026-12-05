# PR 7615 — findings from one delta reviewer's interim, ruled (2026-12-05 04:19Z)

One delta reviewer's interim on 0c8419b36d is in: APPROVE-WITH-FIXES
so far, no MAJOR, and the re-reading of the spur cap holds (both spur
bodies `validate` Ok and `validate_closed` refuses
`ScaffoldingStrutVertex`, by its own probe). The other reviewer and
the full reports are still to come; more may follow. These go into
the **same one push** as the integration. They touch `mesh` rows and
docs, so the `mesh` legs of your pre-push list re-run after them;
the legs that do not read `mesh`'s tests stand.

Each is stated as the reviewer found it on 0c8419b36d. You are on
the integrated tree, where the shared-side cure is gone: read each
against that tree and fix what is true there.

## Fix

A. **"No builder of the valid seamed cap exists in this suite" is
   false.** It is said in `loops_the_meridian_guard_admits.rs`'s
   module doc, in the tracker row's condition 2 and in the PR body.
   `the_one_face_ball::a_wrap_tip_cap_meshes_off_its_rim` builds and
   pins one (`revolved_about_y`, a full revolve). The reviewer's
   caps at y ≥ 0, 0.3, 0.5, 0.8, 0.95, 0.99, a cone cap and the
   one-face ball are tier 2 and 3 valid and mesh watertight at δ 2 to
   1e-3 with no panic. So ruling 3 of
   `briefs/PR-7615-major-1-ruling-2.md` applies: the pole-reaching
   spur's "meshes watertight" pins move to the valid wrap-edge cap,
   built with that builder, and the three sentences are corrected.
   Check the builder yourself first.

B. **`rowless_cylinders.rs`' `CORRECTED` table says correction where
   there was none.** On 0c8419b36d three of its six cells (two
   notches at δ 0.1: 2 points; the comb: 10; the bar 0.9: 8) take no
   correction round: their points were the shared-side cure's (one
   structural rebuild, zero rounds, by the reviewer's per-face log).
   Only the bar 0.6 and the two δ 1e-3 cells were corrections. You
   are re-reading this table on the integrated tree anyway. For each
   cell, read from a per-face attempt log what its points are (a
   correction round, the join's split, or nothing), and let the
   table and its doc claim only that. A cell with no correction
   round does not sit in a table named for corrections.
   The PR body's reason for five of the seven cylinder faces that
   hold more triangles is wrong the same way. The four cone faces
   you had not traced (fix-list item 9), the reviewer traced: 25 to
   26 triangles, one more shared-side point, no round. Re-trace both
   groups on the integrated tree and say what is true there.

C. **"The correction is not consulted there" is false** for
   `spheres_crossing_off_every_edge`'s face (6v1) on 0c8419b36d: its
   attempts read fold, correction (1.76 δ), fold five times, then
   `FoldedTriangle`. A correction's round sits between the folds. On
   the integrated tree the fold rows are green: say what that face's
   attempts read there, and make the sentence (PR body, and any doc
   that carries it) true of the tree you push.

D. **No row holds "the correction fires on `Exceeded` alone".** With
   both lanes firing on `Unresolved` too, nothing reds but the
   standing fold row. The condition is spelled once at each lane.
   One spelling, in `correction`, read by both lanes; and a row that
   reds under that mutant. If no natural body gives a first verdict
   of `Unresolved` that a correction would then change, the row is a
   unit row on that one spelling; say which it is.

## Notes, to answer in the report (no build unless the answer says so)

E. The rectangle lane's refusal of an uninsertable point is held only
   by the strutted cap's two out-of-contract cells (with the refusal
   removed, only that row reds). After A, does a valid body hold it?
   If one does, that is its row; if none does, say so at the site.

F. Under the forcing seam at 8 and 10 times, a VALID wrap cap
   (y ≥ 0.8, δ 0.1), corrected, trips `curved`'s fan assertion
   (nu = 1) where uncorrected it refuses typed. The reviewer says no
   natural first guess reaches it. An assertion a valid body can
   reach is a defect; one only the test seam reaches needs the
   argument at the assertion for why no natural guess gives nu = 1
   to a face that is then corrected. Give the argument, or make that
   path refuse typed. The reviewer's full report (due in about 40
   minutes) should carry the source; I will send it. Do not wait on
   it for A to D.

Confirm receipt in one line. Report with the integration report, one
line per letter.

## Added 04:23Z: the other delta reviewer's interim (also APPROVE-WITH-FIXES so far, no MAJOR)

It found A and D apart from the first, by mutants of its own, and
adds:

- **To A.** A second builder of the valid seamed cap:
  `sweep::test_support::ball_poled_y(1, 0)` met with
  `brick(y ≥ y0)` through `topo::boolean::intersect`, as
  `a_remnant_keeps_its_seam.rs` already builds; `validate_closed` Ok
  at y0 = 0.9, 0.5, 0 and −0.6; its sphere face goes to the rectangle
  lane and meshes with `check_mesh` Ok at six δ. Use whichever of
  the two builders `mesh`'s tests can reach without a new
  dependency.

- **E is now a fix, found twice.** With the rectangle lane's loop
  going back to `continue` on an `OnVertex` or `OnEdge`-constraint
  location, the only rows red are
  `loops_the_meridian_guard_admits::four_cells_of_two_strutted_caps_outside_the_contract_answer_as_pinned`
  and the fold row. A refusal held only by an out-of-contract body
  is not held. Find a valid body that reaches it (the valid cap
  under the forcing seam is the first to try) and make that its row.
  If no valid body reaches it in an hour's search, say at the site
  what was tried, and the mutant goes in the table as surviving on
  valid bodies.

- **G. The test seam scales the grid and not the rims.**
  `correction::first_guess` scales the rectangle lane's grid, and
  `chords.rs:544` reads `steps(delta)` directly. Forced at 4 to 8
  times on a coarse δ, the ball and the seamed cap reach the census
  panic with 0 rounds: no correction is involved, and the grid is
  coarser than any natural step. At natural δ up to 10 the ball,
  cone, donut, washer and sphere wedge all mesh. This is likely the
  same artifact as note F. Either the seam scales what a coarser
  first guess would really scale, or its doc states the range in
  which a forced guess is one a natural run could make, and every
  row that uses the seam stays inside it. Say which, and answer F
  with it.

What held for this reviewer, not for you to redo: forced first
guesses 1.5 to 8 times at five δ on ten valid bodies, 283 meshes Ok
and checked, every corrected mesh (rounds 1 to 6) checks; `mesh`
with its slow set on both trees at three ε, the only head red the
fold row; 12 mutants, all caught but D's and E's; 0 `chord segment`
panics in any run.
