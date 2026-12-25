# Review of PR 10920 at `746009445e5`

**Verdict: APPROVE-WITH-FIXES.** Nothing moved at `f64` in 12,793 folds compared to the bit. Two of the PR's claims are false as written (findings 1 and 2), two CI gates will go red (3 and 4), and the claim path at `Interval` has no row (5).

**One decision for you.** The brief calls a sign that decided on main and does not here "a stop". I have that case only on synthetic faces, at the last bits of the flux sum. No body I ran does it. I graded it MINOR; whether it stops the PR is your call.

Rows are pushed on `scalar/review-volume-sum` (`fc053bf3794`, from the frozen head).

## Findings

1. **MINOR, DEMONSTRATED, sure. "It can be narrower and is not wider" is false.**
   - Real bodies: of 169 `Interval` folds with a quadrature face, 131 are narrower, 21 equal and 17 wider. The most is 1.3e-15 m³ wider (`cqc`, 7 faces: 1.4908545509e-9 to 1.4908549951e-9). No sign changed.
   - Synthetic runs: 200,000 random folds of 2 to 7 faces, summing to a few 1e-16 with half-widths up to 1e-16. In 13,244 main decides and the head does not; in 400 it is the reverse. With no cancellation: none either way.
   - Example, fluxes `q .409, q .846, q .153, c -.258, q .985, q -2.134`: main `[1.0e-16, 1.9e-16]`, head `[-0.8e-16, 5.3e-16]`.
   - Cause, by inspection: main adds midpoints as points, often exactly, and their pads apart. The head rounds both ends outward at the flux's size on each add, and sums the two kinds apart (`fold_runs`).
   - A volume has to be within a few ulps of its own flux terms for this to matter. The PR body needs the corrected sentence.

2. **MINOR, DEMONSTRATED, sure. A told tolerance does not hold typed back at `Interval` beside a quadrature.** Of 100,000 random claims (`AtMost`, closed sum + enclosure), 49,538 read `Open` when asked again with the number they were told, short by up to 3.2e-16 m³.
   - Main fed `holds_at` the same ends that its step read, so there it holds (by inspection).
   - The type's doc discloses this, but the author's row was moved to `at_both`, which has no quadrature, so nothing measures the loss.
   - Nobody types it back at such a scalar today: `f64` and Python read the re-derivation, whose ends are whole.
   - It can probably be given back: `holds_at` widens `t` until its own `room(t)` clears, and could widen over the expression that `relation_step` reads (sum, then one allowance). Not built.

3. **MINOR, DEMONSTRATED, sure. A broken doc link.** `Round`'s doc links `Self::reading` (`crates/topo/src/props.rs:2130`), which this PR deletes. `cargo doc -p topo --no-deps --document-private-items` with `-D warnings` errors on it. The other errors in that run are links into code behind features I had off. `ci.yml`'s lint job runs the doc gate's workspace pass.

4. **MINOR, DEMONSTRATED, sure. `demos/tour` is not formatted.** `cargo fmt --check` there fails at `src/lib.rs:685`, `src/probe.rs:115`, `src/teapot.rs:2641` and `2648`, and `tests/lily.rs:871`. The base passes. `ci.yml:1041` runs it. The body's "fmt: green" does not cover the demos.

5. **MINOR, DEMONSTRATED, likely. A claim at `Interval` beside a quadrature had no row.** With `claim_walk` made to drop the quadrature's ends, every row I ran stayed green: `topo`'s `props::`, role and tier-3 unit rows, and 67 quick sweep rows. The kernel then answers `AtMost(0.9 V)` with `Holds(true)`. With the two ends swapped, the `topo` unit rows stay green too (not run in sweep). At `f64` the re-derivation hides both. My two claim rows go red on them. I did not run the whole suite under these mutants.

6. **NOTE, DEMONSTRATED, sure. The walk's order was unpinned in the rows I ran.** Quadrature faces summed first: no `topo` unit row of the PR goes red. `the_reported_volume_is_summed_in_the_walks_order` does. No golden was run under it.

7. **NOTE, DEMONSTRATED, sure. A refused enclosure answered as `[0, 0]` in the report** (`enclosure()`) is caught by no unit row of the PR. `a_refused_quadrature_has_no_ends_no_number_and_no_sign` catches it. In the sign read, the author's own row catches it.

8. **NOTE, BY-INSPECTION, sure. `AtRestPolicy::reported` says "No decision reads it" (`props.rs:10195`), and decisions do.** `area_bracket` goes through it into `change.at(area)`, which is the claim's allowance, and into `whole_width_len`, which steers the walk.

9. **NOTE, DEMONSTRATED, likely. A closed-form face that takes a region's carry** (`FaceRun::terms`, the `Closed` arm) never occurred in any fold I logged, and dropping that carry turns nothing red. Where it did occur, `quadrature` would be `Some` on a body with no quadrature face, against the field's doc. It may be unreachable. The arm is main's too.

## Claims

1. **`f64` does not move: held.** I put main's fold beside the head's in one build and compared `volume`, `surface_area` and both pads to the bit: 12,786 folds at `f64` and 7 at `Sym<f64>`, 3,372 of them with a quadrature face, interleaved orders included (`cqc`, `cqcq`, `qcqcqc`, and a carried region). No difference. `whole_width_len` differs in 1,270 of those 3,372, as the body discloses for last bits; I logged that it differs, not by how much, and did not check whether a stop round ever turns on it. Goldens, the demos' output and Python's output were not compared.
2. **No sign lost: held on every body run, falsified on synthetic faces** (finding 1). No `Sym<Interval>` body with a quadrature face came up, so that scalar has only the unit probe.
3. **One decision: held.** One record under the caller's name; by inspection, a passing record's margin is now the end that decided, where it was the whole hull. Read at `Interval` and `Sym<Interval>`:
   - refused: poisoned, never two ordinary numbers;
   - open on one side: the head decides `5 + [1, ∞)` as `Outer`, where main was poisoned; where the open side matters both are poisoned, so it reads as unreadable and not as undecided;
   - ends equal: as a point.
   - `None`: no reader in `crates` or `demos` takes it as zero or skips it. The tests and demos panic; `test_support_volume` panics with words.
4. **`Straddles` could not be built: held, by inspection.** On main every production `read_sign` call hands it `Exact`: `own_sum` takes the hull, `certify_role` the re-derivation. `Bracket` reached it only from `role_unread_rows`. No refusal is lost.
5. **A claim: held on its sides, with the lost promise of finding 2.** The allowance flipped to the wrong side turns three of the author's rows red. No volume is divided by an area. Rounding that allowance the wrong way (`above` and `below` exchanged) turns nothing red; it is worth ulps.
6. **A dual: held by today's callers, not by type.** A dual has no lane, so no carry and no quadrature, and `quadrature` is `None`. Nothing in the type says so. A trimmed or spline face there gets the closed form's typed refusal, and never a volume without that face (by inspection of `face_flux_about`'s `None` arm; not run at a dual).
7. **Every reader: no missed one found.** The demos, with and without `probe`, `pncad-py`, `viewer` and `mesh` compile. The demos' generic readers run at `f64` and `Probe`; the tour's `f()` panics at `Interval`.
8. **Python, viewer, demos: likely.** They read the four `f64`s, unchanged above. None was run.
9. **Would the rows have caught it?**

| Mutant | The PR's rows | With mine |
|---|---|---|
| middle back at `T` | red | red |
| enclosure's ends not negated in the sign | red | red |
| pad dropped in the sign | red | red |
| quadrature summed first | green | red |
| refused read as zero, sign | red | red |
| refused read as zero, report | green | red |
| claim's ends swapped | green | red |
| claim drops the quadrature | green | red |
| claim's allowance on the wrong side | red | red |
| claim's rounding exchanged | green | green |
| quadrature dropped from the bracket | red (sweep) | red |
| limit dropped | red | red |
| closed-form carry dropped | green | green |

## Style

Exercised: Q1 to Q8. The first two matter most.

- **`.expect("a certified volume")` is written 105 times** over the tests and demos, often two to four times in one expression (`demos/tour/src/teapot.rs:2641`, `crates/sweep/tests/tcost_k3_certificate.rs`, `sign_walk_plus_v.rs`). A reader who wants two ends has no short way to ask. Q7. sure.
- **Four spellings of one bracket**: `volume ± volume_pad`, `enclosure().volume`, `volume_bracket()` and the test-only `held_volume()`, which only forwards. `volume ± volume_pad` leaves out the closed sum's own width at `Interval`; its doc says so, but the field sits next to `volume` and invites the old reading. The struct doc does tell `closed` from the four numbers well, and does not say which one to pick for a bracket. Q1, Q7. sure.
- **Four rows now assert on `closed` alone** "its enclosure less the pad no wider than 1e-9" (`coincidence_door.rs:2919`, `self_intersection_proves_injectivity.rs:6584`, `spheres_crossing_off_every_edge.rs:334`, `verbs_germarms2_interval.rs:313`). It passes on width 0 if no face is closed-form. Main's left the pad out too, so little is lost. The whole bracket's width is what one would want. Q3. likely.
- **`MassMeasurement::enclosure`'s doc still says "midpoints and half-widths"** (`settle.rs:269`), and Python's `From` says "the kernel's four fields" (`value.rs:480`), of six. Probably more of this class; look for "midpoint" and "zero pad". Q4. sure.
- **`MassProperties`' doc keeps the zero-pad rule** ("It never takes a zero pad as exactness") although `quadrature: None` now says it. Q4. likely.
- **`past_the_closed_sum` hands back `NaN` ends** for a refused enclosure, two lines from a type (`Option<Ends>`) made so that this need not be done. It works, since a `NaN` poisons the margin. Q7. unsure.
- **`claim_walk` reads one volume twice**, as `ClaimEnd`s for the step and as `volume_bracket` for what is told. That second spelling is what finding 2 is. Q1. sure.
- **The row `volume-bracket-ends-are-t-fields-…` stays `open`** with text that describes main, while the body names it as this PR's row. Q6. unsure whether closing is left to the merge.
- **Is it plainer?** Yes: `read_sign` goes from 38 lines to 26, `shell_role_refusal`, `BracketEnd` and `decided_at` are gone, and `topo`'s source loses 97 lines net. `FaceFlux` as an enum is the better shape. `FaceTerms` and `ToldTerms` beside it are two more shapes for one face's numbers. likely.

## Executed

- One build with main's fold inside the head's, logging bits, widths and the sign both ways; 519 sweep rows under it at 15 s each: 468 passed, 51 timed out, none failed. Earlier partial runs feed the same log.
- `topo` unit rows (`props::`, roles, tier 3): 196 passed, on the instrumented tree with no mutant set.
- 13 mutants, switched by environment in one build; probes for the width, the typed-back tolerance and open ends.
- `cargo check` of `demos/tour` (both features), `pncad-py`, `viewer`, `mesh`; `cargo doc` on `topo`; `cargo clippy -p topo --tests -- -D warnings` clean on my branch. The rows ran green on the instrumented tree; on my branch they were compiled, not run.

Not run: any other ε, the demos themselves, the Python suite, `editor-core`'s tests, the whole of `topo` or `sweep`, the doc gate script. Hosted CI has run nothing but its filter at this head (the PR is a draft).

## Deviations

- `HoldsAt` weakened at an enclosing scalar: disclosed, not scheduled. It owes a row under `work/`, or the fix in finding 2.
- `enclosure()`'s ends rounded outward at `f64`: disclosed, better than before.
- `Straddles` and its helpers removed, closing the ONEROUND row: disclosed, better.
- The stackup row replaced by `blend_dual_tangent`: disclosed, and right if no stackup measures a volume; I did not check that.
- Silent: the demos' formatting, and the bracket being wider.
