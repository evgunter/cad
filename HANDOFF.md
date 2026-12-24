# Hand-off of canal/fitted-volume

Delete this file before the PR. Nothing about the fitted band has been
**timed or profiled** by this lane yet: its release build waited 13
minutes for the shared build slot and never started. The cause below was
found by reading the code. It is a strong candidate and not a profile.

## Branches

- `canal/fitted-volume`, commit `4d19abae706` on main `730c9a4dbec`: the
  fix and its two tests.
- `canal/fitted-volume-probes`: main plus the survey's probes
  (`crates/step-import/tests/canal_survey/`), a `[[test]]` entry for them,
  and a new one, `cost.rs`. It has the old code, so it is the baseline.
  Merge the fix into it for the after reading. The ported probes have not
  been compiled against this main.

To take the readings (release, one small binary):

    CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_DEBUG=line-tables-only \
      cargo test --release -p step-import --test canal_survey --no-run
    CAD_TOLERANCE_EPS=1e-6 <binary> cost_of_a_fitted_face --nocapture

`cost.rs` prints the fit's grid and degrees, `CERTIFY` (the certificate
derived again, alone), the finish, and `MASS` twice. `PLAIN=1` puts **the
same fit** on the face as a plain `Nurbs`. `SMOOTH=1` takes the smooth
band, 1734 points by the survey. The shared machine has no `perf`; it has
gdb and valgrind.

## The suspected cause

- **The numbers so far are the survey's, and not mine**: one mass reading
  takes 30 s at 525 control points and 189 s at 1734, and 0.1 to 0.3 s for
  "the same band" as a plain `Nurbs`.
- **That comparison is not of one net.** The survey's plain band
  (`band_net`) is quintic in u and has far fewer points (37 x 2 creased).
  The fit is bicubic (`OFFSET_FIT_DEGREE` = 3). They take different rules,
  so I expect the fit as a plain `Nurbs` to be as slow. `PLAIN=1` tests it.
- **The rule.** A net of degree at most 4 each way goes to
  `patch_flux_exact` (`crates/geom-brep/src/props/quad/patch.rs`): 10 x 10
  Newton-Cotes nodes on each knot-span rectangle of a bicubic net.
  Anything higher goes to the composite rounds, which collapse u once a
  column (`grid_slice`).
- **The waste.** Each node read `PatchGrid::channel` (`net.rs`), which
  collapsed **every** u-row of the net in v and then read only the 4 rows
  of its span. So a node cost the net's row count, and the face about
  (span rectangles) x (rows). From 525 to 1734 points that predicts a
  factor of about 1.5th power, 6.0; the survey's is 6.3.

## What the commit does

- `Dir::reads(op)` answers which coefficients a line's collapse reads, and
  `channel` collapses only those rows. The others are held as
  `Interval::refused()`.
- It is not specific to `Approx`, to its description, or to the exact
  rule: every reader through `channel`, `vec` and `grid_vec` gains, the
  trimmed lane's per-node reads and the rational lane's among them.
- **Why it is sound.** The order of the collapses and the arithmetic on
  the rows read are unchanged, so every enclosure is the same to the bit.
  No bound, check or schedule moved, and nothing is cached. The spans come
  from the same locators the collapse uses (`spans_over`,
  `loose_span_ends`, now shared with the hulls).

## Verified

Dev profile, on the shared machine with other lanes running, on the tree
of `4d19abae706`: `cargo test -p geom-brep --lib -- props::quad::net
props::quad::patch`, 7 passed. Two are new:

- `a_channel_reads_as_if_every_row_were_collapsed`: bit equality with the
  full collapse, on clamped, discontinuous and span-constant directions,
  at points, knots, past the ends, at NaN and over ranges.
- `the_exact_rules_work_a_span_does_not_grow_with_the_net`: a count of
  lines collapsed a span rectangle, equal at 2 x 2 and 6 x 6 spans.

## Not checked

- Everything timed: baseline, after, and any profile.
- That either new test goes red under its mutation (all rows collapsed; a
  row left out of `reads`). By argument only.
- The volumes at a whole body, any other suite, other eps rows, clippy,
  the gates in `scripts/gates/`, and rustdoc.
- The new tests' own cost against the 0.25 s limit for a fast test. The 7
  took 16.4 s together, and I did not see which one did.
- No row was filed, and no PR is open.

## What may be left after the fix

- **The area pass** (`area_midpoint_taylor`): 32 x 32 cells on each span
  rectangle, for every spline face. By count it should lead next. Rows:
  `quad/the-rectangle-lanes-area-passes-are-not-in-the-work-they-spend`
  and `quad/the-rectangle-lanes-re-derive-their-area-pass-on-every-window-entry`.
- **The v collapse of the exact rule** is still repeated at each u node.
  Hold the collapsed rows for each v node and the bits stay the same, if
  the sums keep their order. Worth it only if the profile says so.
- `boundary_chord_perimeter_lo` runs in release too, since the release
  profile keeps debug assertions.

## Other operations that pay

- **By the survey's times**: finish 35 s, move then finish 39 s, a union
  with a far brick or a cut across a wall 30 s each, a blend on a cap rim
  31 s. Each is about one volume reading, which fits tier 3's check 7
  taking the quadrature in every finish. I did not trace the callers.
- **The certificate**: the finish reads the slot's own where the surface
  and the classification are the run's (`offset_read_tally` counts read
  against derived), and derives it on a moved image. Tests in
  `topo/src/transform.rs` (`approx_rows`) state both. So the 4 s that a
  move adds may be the certificate. Not measured.

## Next steps I had planned

1. Baseline and after with `cost.rs`, `PLAIN=1` beside each.
2. A profile of what is left, then the two steps above if it asks.
3. The two mutations.
4. The tests that the diff selects, lint and gates, then the draft PR.

## Dead ends

None yet, beyond the slot.
