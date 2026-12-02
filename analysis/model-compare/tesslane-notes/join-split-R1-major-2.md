REVIEWER lane, PR 7573 @ 24ee9a28fb — MAJOR (claim 13), DEMONSTRATED. Hosted `lint` on this head is red for THREE reasons, and only one is main's. Two are this unit's own code, and they hide a third that never ran.

Hosted run 45189870448, job `lint (fmt, clippy, gates)` (137746716462), on this head, step `gates (scripts/gates)`:

1. `scripts/gates/interval-square-allowlist.sh failed`
   `crates/mesh/src/join.rs:422: [theta + turns * period, nappe * Real::sqrt(x * x + y * y)]`
   `##[error]use powi(2): ...`
2. `scripts/gates/period-spelling.sh failed`
   `ROSE crates/mesh/src/join.rs midpoint: 0 -> 1`
   `##[error]a whole turn is spelled in production code outside its homes — read it from where it is stated (... a chart's: Surface::angle_periods ...)`
   (the `core::f64::consts::TAU` in `join::midpoint`, join.rs:420)
3. `NEW payload rung ... NodeErrorClass at crates/editor-core/src/eval/class.rs:41` — main's known red, as the brief names it.

Reproduced locally, both trees: on the frozen head `scripts/gates/interval-square-allowlist.sh` and `scripts/gates/period-spelling.sh` both exit red with the lines above; on the merge-base `dd8e70198d` both print OK ("period-spelling OK: ... 46 in all"). So 1 and 2 are this diff's.

What they hide. In `ci.yml` the `rustfmt`, `clippy (--all-features)` and `rustdoc` steps come AFTER the gates step in the same job with no `always()`, so on this head they did not run: the job ran 90 s (14:18:00 to 14:19:30). The PR body leaves "clippy and fmt on `editor-core` and `pncad-py`" to hosted CI. Nothing has run them there. Locally, on the pristine frozen head:

    cargo clippy -p mesh -p editor-core -p pncad-py --all-targets --all-features -- -D warnings
    error: used `unwrap()` on a `Result` value  --> crates/editor-core/src/resolve/pick.rs:2875:20
    ... 2878:17, 2891:13, 2898:13, 2905:19
    = note: `-D clippy::unwrap-used` implied by `-D warnings`
    error: could not compile `editor-core` (lib test) due to 5 previous errors

All five are in the new test helper `rod_sliver` (pick.rs:2872-2907); the `tests` module allows `expect_used` and `panic`, not `unwrap_used` (pick.rs:2796). `mesh` and `pncad-py` raise nothing. `cargo fmt --all --check` is clean on the head. `python3 scripts/work.py lint`: ok.

The other hosted jobs on this head, as read:
- `test (app)`: red, not this diff's and not one of the three the brief names: `check-slow-set-names: 1 dead` — `viewer: app::properties_pane_tests::refused_slot_entry::the_range_buttons_grey_from_the_admission_door`. The entry is on current main's `.config/nextest.toml:512` (the job tests the merge ref; the test exists only under the viewer's `app` feature). "no nextest row failed".
- `test (kernel)`: red on a time bar only: `SLOW [default eps] sweep::all shell8_r2_probes::r2_three_solids_on_one_sphere_chart_open_additively 1.056 s (existing test: 1.0 s)`. No row failed. Not one of the three named. Whether this diff slowed it I have not yet measured (my differential's `sweep` legs will give its time on both trees).
- `python suite`: success. `mesh budget meter + certificate falsifier`: success. `merge ref`: success. `gate ok`: queued when read.
- `tools (k-lint, tess-lint, tess-meter)` and `demos (tour + wild)`: SKIPPED by the change filter, though the PR body leaves "the tour and tools roots" to hosted CI. Locally on the pristine head, each tools root with `cargo clippy --all-targets -- -D warnings && cargo test`: k-lint 49 passed, tess-lint 93 passed, tess-meter 36 passed, all clean. The tour I have not run.

The fixes are small, but as it stands the head does not pass its own gates and the PR's "Verification" does not say so (`scripts/run-gates.sh` is not among what it lists as run). This alone makes my verdict no better than NOT-MERGEABLE-AS-IS until a head exists on which the gates step is green past main's known red and clippy has actually run.
