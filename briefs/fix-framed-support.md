# framed-support (PR 8643): the fix pass

The review of the frozen head `23edfdea30` is in: NOT-MERGEABLE-AS-IS,
with the mathematics unbroken (four fuzz probes, fifteen mutants). The
reviewer's probes and mutants are on `embed/framed-support-review-cd489c`
(`mod review_probe` in `support.rs`, the end of
`revolved_notch_bodies/rows.rs`, `review-probe/mutants.py`,
`inflate-mutant.patch`). Everything below is taken unless it says not.

`embed/framed-support` is no longer frozen: finish
`embed/framed-support-gates`, merge it in, and do the rest there.
A delta round by the same reviewer follows, because the construction it
read is replaced by another. Read `docs/prompts/implementer-discipline.md`
again before you start.

## A. The construction lives in the cover (the review's M1 and M2)

Your `Surface::cover_over(u, v)` in `geom::cover` @ `0b3f9659bf` is the
right direction and is what the reviewer asks for. Owed on it, since it
replaces what was reviewed:

1. **Every guard re-homed.** The pose row, the containment row with its
   1.05 width bound (the degrade side), and the per-kind list (plane,
   cylinder, cone, sphere, torus, lemon and apple spindle; windows across
   poles, the apex, the tube's inner half) hold on `cover_over`. Rebuild
   the reviewer's mutants M1 to M13 where a site still exists, red by row
   name. For each that has no site any more, say what now guards that
   property (a harmonic's range in the arc's and the patch's supports).
2. **"The patch's support holds at either sign of its radial factor"**
   changes `Cover::patch` for every reader. List its other readers and
   say whether any value they read moves. One row with its mutant (the
   old premise assumed, i.e. the radial factor taken non-negative), red
   by name.
3. **Nothing moved against the frozen head.** The notch row's table in
   every pose, both scalars, ε 1e-9 and 1e-12; the sweep's embedding rows
   and the tour's verdicts: identical to `23edfdea30`, or each difference
   listed. Timings of the notch row and the two geom rows, with the cargo
   profile, against the frozen head.
4. **`Interval::from_bounds(x, x)`**: if it survives, say why that is the
   right door for the value and not a way round the `from_f64` gate. If
   the move removed it, say so.
5. **The `unreachable!` in `clearance.rs`** that rests on
   `spline_chart()`'s arms agreeing with another crate's `None` arms: one
   match decides it, or the caller handles the `None`. No invariant held
   by convention across two crates.
6. **Lint, whole, on the final head**: `scripts/gates/` as `ci.yml`'s lint
   job runs it (`GATE_BASE` = origin/main), rustfmt, the workspace clippy
   line with `--all-features`, the doc gate. The `Cover::arc`
   disallowed-method is fixed at its cause (the allowed door), not by an
   `allow` or a list entry. The PR body's gates line names each and the
   head.

## B. A body that must still refuse on the arm's live path (M3)

Take the reviewer's row
(`review_probe_a_notch_whose_rim_is_inside_the_band_over_the_plate_is_not_embedded`):
the revolved notch with `T`'s rim a fraction of the band over `P`.

- Fast set: one pose and one gap (about 0.2 s; under the 0.25 s bar
  measured alone on the gate profile, else the slow set).
- Slow set: the table as measured, each cell pinned to what it reads and
  not to "any refusal": 0.03 band `Crosses`; 0.3 band the depth budget;
  5 bands `Embedded`, asserted as the control; the mirrored `Interval`
  1e-12 exception asserted by name.
- The inflating mutant (the `Chart` arm's support pulled in 2e-8 at each
  end) is red by this row's name, built, tree diffed clean after.

## C. Minor

- **m1.** The body's sentence "the rate readers above are the ones dotted
  with a direction" is false. `injective::monotone` reads `rect_jet` over
  the cell in world coordinates dotted with two fixed directions and
  decides a sign, and is called from the file you swept. The norm shape
  (`speeds(rect_jet(..))`, six sites) is pose-dependent as an upper bound
  and invisible to your pattern. Correct the sentence, put both in the
  sweep's hit list with their disposition, and extend the filed row
  (`work/embed/a-presentations-rate-…`) to name them by function, marked
  "read, not measured" unless you measure one. Re-word that row's
  proposed fix: the reading goes in the cover, not "in `geom` beside
  `support_along`".
- **m2.** `docs/predicate-dimension-audit.md`'s row on the support still
  describes the mean-value form. Update it.
- **m3.** The `S`, `stepR` pin cites the row whose new section says
  nothing of it remains. Cite the row that holds it.
- **m4.** If a sentence like "to rounding at every width of x, for every
  p, q of their enclosures" survives the move, make it true (it holds for
  point coefficients). A boxed direction is sound and loose; the doc says
  so. No width bound is owed for it: no reader passes a box.
- **m5.** The filed mirrored-notch row names the second departure (`S`
  against `8v1` across edge `6v1` once `P` is out of scope; main and head
  alike).
- **m6.** One number for the notch row's timing, with its profile and how
  it was run; `.config/nextest.toml`'s comment and the PR body agree.

## D. Style

- **A harmonic's range.** After the move, list every spelling left in
  `geom` and the three in `geom-brep` (`pcurve_cache/rate.rs`'s
  `trig_range`, `speed.rs`'s `harmonic_range` and `harmonic_enclosure`)
  in the sweep's hit list. Grep the owner's slate
  (`scripts/work.py territory --files -`); add your evidence to a row
  that covers it, else file one there (two implementations of one logic
  is P1 by the band's definition; price it honestly).
- **`turn` and the per-kind `carriers` list** are copies of test helpers
  elsewhere. One home if `test-utils` already serves both crates' tests;
  otherwise leave them and say so in the body's sweep list.
- **topo's `an_analytic_cells_support_holds_its_points_and_is_narrower_than_its_box`**
  is now the live path's guard in topo. Its doc says so in one sentence.
- **The soundness argument** is cut to the invariant now that the cover
  holds the construction.
- **The 1e-13 rounding allowance** is tied to the fixture's scale, not
  absolute.

## E. Filings and the neighbouring PR

- Push `work/green/main-red-the-cone-cavitys-cap-and-cone-refuse-at-a-departure-across-their-hyperbola-as-built.md`.
- PR 8359 (wedge-clears) edits `revolved_notch_bodies/rows.rs` too, pins
  the same mirrored `Interval` 1e-12 `Departure` at `S`, `stepR`, files a
  row about it, and is giving that file's `topology` builder one home.
  Whichever of the two merges second merges main, keeps one row and one
  pin, and re-runs the notch row. Say in your report what you expect to
  collide.
- near-run (PR 8408) adds `geom::cover::carrier`. You said you would read
  it for a shared kernel: report what you find.

## Report

Per letter: done, with the row or mutant name, or not done and why. The
new head. The hosted run on it, read at the step level (a draft or a
conflicting PR runs no gate; merge main first if it moved). The PR body
pasted in full: I PATCH it. Lane commits carry no trailer and no model
name.
