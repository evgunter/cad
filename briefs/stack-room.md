# ux/stack-room: a proof or a run must not overflow the stack it is given

Read `briefs/lane-common.md` first. Branch: `ux/stack-room`, from up-to-date main.

## What was found

The hosted job `viewer app feature` of PR 10158 aborted with a stack overflow in
`app::properties_pane_tests::a_fitted_picture_says_every_stand_in_it_shows`
(slow set, `app` feature). That job gives a test thread the default 2 MiB; the
other jobs, and every lane's local run, set `RUST_MIN_STACK=8388608`, which hid
it. It reproduces in a plain `cargo` build at `RUST_MIN_STACK=2097152` and passes
at 3 MiB. It is no endless recursion: 70 frames, 2.09 MB. The coincidence prover
(`coincide::prove`, `replay::with_replay_session`) evaluates at `Sym<f64>`, and
that runs a boolean. The largest frames, in bytes, at the dev profile's opt-1:

| frame | bytes |
|---|---|
| `topo::boolean::join::bool_connect::<Sym<f64>>` | 602 448 |
| the test's own function | 340 688 |
| `geom_brep::certify::EdgeCurve::attach` | 159 664 |
| `topo::chord_join::ChordJoiner::join` | 153 408 |
| `geom_brep::certify::MintedEdge::minted` | 139 696 |
| `editor_core::eval::wire::run_op` | 99 248 |
| `geom_brep::certify::resolve_spec` | 94 216 |
| `topo::boolean::ops::boolean_pipeline` | 61 184 |

(`gdb -batch -ex run -ex bt`, and the difference of `rsp` between frames.)

Without the test's frame that is about 1.7 MB. The app's workers
(`evalseam::Thread…::spawn`) take the default 2 MiB. **The browser page has 1 MiB**
(`test_utils::own_thread::WASM_STACK`) and runs the same work inline. An overflow
is no error that is caught: it ends the app or the page, with whatever was not
saved.

## First, what a person can meet

Report this before you fix anything:

1. The same test on main at the merge base, at 2 MiB, so that we know it is main's.
2. The depth in what is shipped: the release profile on the desktop, and the
   release wasm build of the page in Chromium (`crates/viewer/web`, and
   `round-trip.mjs` shows how a page is driven). Which documents come nearest:
   a mated assembly over a union, a cut, a blend, a pattern, a part inside a
   part; at each scalar that the app evaluates at (`f64`, `Interval`,
   `Sym<f64>`, a dual where it is used); from `evaluate`, the prover, the
   certifier, the indexer and the fitter.
3. Does anything overflow there today? If a person can end the page or the app
   so, the row is P0. If not, say how much room is left: P1 under a factor of
   two, else P2.

File the row under `work/ux/` with the answer.

## Then, the fix

- **The frames come down** where a few functions hold most of the depth. A frame
  of 600 kB is a function that holds many large values by value at once, or a
  large callee inlined into it. Find which, and part the function where its work
  parts, or box the value that is large. No change of any result: the rows of
  `topo`'s and `geom-brep`'s records stay bit for bit. `topo` and `geom-brep` are
  other programs' ground, so keep the change small and say in the PR which
  functions it touches. Measure its cost in time on a boolean of a few hundred
  faces, before and after.
- **The stack a worker gets is said, and not left to a default**, if the
  measurement says that it is needed after that: one constant for the five
  workers, and the page's by its link argument.
- **Something holds it.** `own_thread::on_the_smallest_stack` is how other doors
  hold that they fit 1 MiB; one or two rows over the documents that came nearest,
  in the profile that the gate builds, whose frames are larger than the shipped
  ones. If the gate's profile cannot meet 1 MiB, say so and hold what can be held
  honestly. DESIGN `[simple.checks]`: nothing is added to the code for a check's
  sake.
- **The gate's own disagreement**: one job runs these tests at 2 MiB and the rest
  at 8. Decide which is right once the numbers are in, and say why. Raising it
  everywhere hides the next one; the default everywhere makes a test's own
  large frame a red.

The gate builds some crates at opt-0 (`scripts/rustc-test-crates-opt0.sh`), whose
frames are larger again; that file says what was measured.
