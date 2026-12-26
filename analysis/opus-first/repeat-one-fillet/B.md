# Review of PR 11378 at fcd47c83dae1561e42d9de0e8a2cb6aeb0093c90

## Verdict: APPROVE-WITH-FIXES

I found no wrong geometry in anything I drew. The fixes are:
- one accidental doc-hiding (F1);
- text that is untrue about `along`'s point (F2) and about the comparison with the old verbs (F3);
- tests that stay green when real checks are removed (F4).

Paths are relative to `/root/.local/share/cad-work/rfil-x`. Probe names are tests in the scratch files listed under "What I ran".

## Findings

**F1. MINOR. DEMONSTRATED (`cargo doc`, and a comparison with the merge base).** `crates/profile/src/path.rs:453`.
- The PR removed `pub use family::BoundSide;` but left its `#[doc(hidden)]`. The attribute now sits on the next `pub use family::{ArcLeg, ArrivalSpec, DirectedIncoming, PointIncoming, RadiusArrival, …, ViaArrivalStart}`.
- Pages for `ArrivalSpec`, `DirectedIncoming`, `PointIncoming`, `TangentIncoming`, `RadiusArrival` and `ViaArrival` are absent from the generated docs. `ArcLeg` still has one. I did not build the docs at the merge base.

**F2. MINOR. DEMONSTRATED (`along_point_decides_a_shallow_corner`).** `crates/profile/src/path.rs:5993-6012`; text at `path/fillet_one.rs:198` and `path/arc_fillet.rs:130`.
- For two straight sides, `along`'s point decides whether the fillet builds. The turn is levered by the distance from the tip to that point.
- Input at ε = 1e-9: tip (0,0) heading +x, a line crossing at x = 1 mm with a turn of 1e-3 rad, radius 1.
  - Point 1 mm back along the line (next to the tip): refuses, "its turn, sin φ = 0.001 … over the anchors' separation of 1e-6 m, is zero at tolerance … move both anchors away from the corner".
  - Any other point tried on the same line (0.9 mm back, or 1 m or 100 m on): builds.
- With a corner 1 m away and a 5e-5 rad turn, the point nearest the tip escalates, and the others get past that gate.
- Both doc sentences say the point "only fixes the line". The body discloses the lever, but says it matters "only for lines that are parallel to within about 1e-4 rad". The angle depends on ε and on how near the point is to the tip, and here it is 1e-3.
- The advice names "both anchors", though the author of an `along` does not think of its point as one.

**F3. MINOR (PR body). DEMONSTRATED (`old_against_new`).**
- The body says every arrival but the two `along` forms "refuses in the same words", and "All the differences are `along(pose)`'s". Neither holds.
- `Arc::center` or `Arc::via` with `Start.arrives_tangent()` on a first step now refuses `ClosesWithNothingDrawn`. The old verb gave a corner, tangency or seam reason. That was 9,827 of 180,000 random programs.
- The new behaviour is right, and the body's "Decisions" states it. No program that the old verb drew was lost.

**F4. MINOR, and the one I would fix first. DEMONSTRATED (mutants).** 25 mutants, each run against `profile`'s `--lib` and `--test all`: 9 killed, 16 survived.

Survivors that my own probes show to change behaviour:

| mutant | site | effect in my probes |
|---|---|---|
| first `departure_check` dropped | `fillet_one.rs`, `leave_self_aimed` | programs that `arc_to` refuses `DepartureOffDirection` now draw, 31 of them validating; so do 1,235 that `arc_to` escalates and that validate |
| `Checked` → `Supplied` for `Arc::center(.., Start.arrives_tangent())` | `fillet_one.rs`, `Center<T, ArrivesTangent>` | 2,364 programs draw that the old verb refuses |
| written arrival radius not passed on (`Some(self.spec.r)` → `None`) | `fillet_one.rs`, `ArrivingRadius` | 681 drawn chains differ from the old verb's |
| `positive_radius` dropped | `fillet_one_kernel` | 4,244 refusals differ |

- `one_fillet::an_incoming_arc_is_held_to_the_bearing_bound` is named for the first of these and passes without it: its wrong bearings are caught by the second check too.

Survivors whose effect I did not measure:
- all three `FilletOne` arms in `path/prefix.rs`. The two closing arms do work (`drawable_prefix_of_a_fillet_ending_on_the_start`), but nothing in `profile` pins them;
- `along`'s tip built as `Incoming::fresh`, and its arm multiplied by 1e3;
- the seam line stored by its chord;
- `incoming_side` and `arrival_side` not recorded;
- `is_offered` always true, and `Close::at` answering `None` for `FilletOne`;
- `end_at` shortened to 0.3 of (R+r), and `through: None`. For these two my probes also saw no change, so they may be equivalent.

I ran only `profile`'s tests, so `editor-core` or `viewer` may kill some, `is_offered` and the recorder ones above all.

Killed: second departure check, `pend_junction`, `construct_seam`, `reads_the_start`, `along` held to its point, exact-fit `ends_at` joint, `along`'s end declared, centre anchor check, winding swapped in the replay.

**F5. NOTE. DEMONSTRATED (`seam_near_limits`).** `along(Start)` onto a first side that is an arc, where the exact fit misses by about 0.78–0.98 ε.
- The walk accepts it, and validation escalates `ContactAtSharedVertex` just over ε. That was 11 or 12 of 60,000 aimed cases.
- Example: entry (0,0) toward (1,0); `Sweep{r:20, Left, 0.3}`; lines to (6,30), (−25,30), (−3.284896538931079, 1.2639458258026997); toward (0.8399070785844164, −0.5427302270408301); `fillet_one(Ahead, 4.504981184581379, along(Start))`.
- The old-verb control does not refuse these particular cases.

**F6. NOTE. DEMONSTRATED (`seam_on_an_ellipse_first_side`).** With an ellipse arc as the first side, the walk drew 37,284 seam fillets and moved no earlier piece. Validation refused every one, `EllipsePairUnbuilt`, so an ellipse arc beside a fillet arc cannot validate today. This limit is in `validate.rs:2712`, which the PR does not touch.

**F7. NOTE. DEMONSTRATED (`sentences`; pinned at `crates/profile/tests/path_program.rs`, about 1091).** The refusal's "continue with …" list (`path/program.rs:2778`) offers `fillet_one`, because it does not ask `Verb::is_offered`. The body says the sentences that tell a person what to write next leave it out "by the same predicate"; this one does not. By inspection, `editor-core` maps the refusal to its own, so a document user does not see it.

**F8. NOTE. BY-INSPECTION.** `Bulge` with b = 0: `arc_to` draws the chord, while `fillet_one` refuses `DegenerateArcSpec`, as the old `arc_fillet` does. So "admitted where `arc_to` of the spec is" holds for types and not for this value.

**F9. NOTE. BY-INSPECTION.** I found no test that `LoopProgram::from_recorded` refuses a `FilletOne` step. `display_contract.rs:3245` pins only the sentence of a refusal built by hand.

## Claims

1. **Held.** `later_steps_the_same`: about 107,500 programs, `along` against a hand-written line, tangent and arc, then random later steps. Every outcome was the same.
2. **Geometry held; words broken by F3.**
   - 180,000 random programs at each of ε = 1e-9, 1e-6 and the least ε. No pair drew differently, and none drew under one verb only (at 1e-9, 20,716 drew identically).
   - "No geometry moved": 200,000 random old-verb programs, comparing vertices, segments, joints, records and every refusal's text, hash to `70293735767a952a` at both the merge base and the head (ε = 1e-9). That covers the whole PR; I did not run the first commit alone.
3. **Held for an arc first side, except F5. For an ellipse arc, see F6.** 400,000 closed chains: the entry and first vertex never moved. At 1e-9, `along(Start)` loops either validated (24,460) or crossed themselves (8,873). At 1e-6, 21 more escalated.
4. **Held where tried**: the incoming tip, the arrival's end, the entry (seam fillet) and the incoming arc's own end. For the last, `own_end_on_the_run` drew 163,424 fillets, none losing the written point. I did not try every kind of written point separately.
5. **Held, subject to F8.** `tilted_departures`, 150,000 programs at each of three ε: no fillet drew where `arc_to` refuses, and each one drawn either validated or crossed itself. The second reading does refuse some that `arc_to` of the written arc accepts (for example 54 refused and 1,483 escalated after `.tangent()`). The drawn run is longer there and validation reads that run, so I count those as right. The body discloses it.
6. **Held.**
   - `typed_against_replayed`: 71 of the 72 (from, to) pairs drew, each at least 536 times, and every replay was identical. The missing one is `Ahead` with one of the nine arrivals; I did not find out which or why it never drew.
   - Interval: about 50,000 boxes, none missing its f64 vertex and 225 escalating. Old and new verbs agreed in all 5,915 interval pairs compared.
7. **Held.** `rfil_types.rs`: every admitted pair compiles, and 16 forbidden ones each fail. They include `Ahead`, `Sweep`, `ArcLen`, `End` and `Radius` at a point; an incoming `Start`; `along(Start.arrives_tangent())`; and `Arc::via(q, Start)`.
8. **Held by inspection only.** `from_recorded` refuses `NoStepForVerb` (`crates/editor-core/src/program.rs:5415`), the viewer lists `offered_verbs`, and Python lists the verb as not bound. I built nothing outside `profile`.
9. **Partly broken**: F4.

Refusal advice for `along`'s radius worked in 7,831 of 7,831 cases at 1e-9. At the least ε it failed in 249 of 7,768, in the shared fits; I did not check whether the old verbs fail alike.

## Deviations from the spec
- Disclosed: `along`'s point has no say between two corners; the departure is read twice; the declared seams refuse on a first step; the turn's lever, with a wrong bound (F2).
- Silent: F1; the part of F7 that the body states otherwise; F8.

## Ratings
- **Idiom and structure: 4.** One `Fitted` value feeds both verb families, and inadmissible pairs are missing impls.
- **Test quality: 3.** The 110-cell grid is strong for geometry, but 16 of 25 mutants survived, four with effects I could show.
- **Honesty of docs and comments: 4.** The body gives its unfavourable numbers and what it did not run; F2 and F3 are overstatements.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 was not worked separately. The ones that matter most are marked **[*]**.

- **[*] S1 (Q1, sure).** `path/fillet_one.rs:122-190` and `:192-300`, with `path/shape.rs` `ToForm`. One arrival is spelled three times: the stored `FilletTo`/`Arriving`, the typed `Along`/`EndsAt`/`ArrivingRadius`/`ArrivingVia`/`StartAlong`, and the value-erased `ToForm`. `written()`, `do_fillet_to` and `From<&FilletTo>` convert between them by hand, and `fixture_at` is a fourth full match. The incoming side has the same shape (`FilletFrom`, the specs, `FromForm`). The class is any new verb whose data are not plain slots.
- **[*] S2 (Q3, sure).** `tests/one_fillet.rs:489`. The bearing test's cases are each caught by either departure check, so it cannot show that both exist. The class is the redundant pair: each check needs a case that only it catches.
- **[*] S3 (Q5, sure).** `path/fillet_one.rs:198` and `path/arc_fillet.rs:130`: "only fixes the line" is false for two straight sides (F2). The same promise heads the test at `one_fillet.rs:268`, which tries only points well away from the tip.
- **S4 (Q1, likely).** `path/program.rs` `FILLET_FROM_POINT` and `FILLET_FROM_DIRECTED`. The two dispatch tables repeat the three self-aiming rows and most of the refuse list, and `do_fillet_at_point` and `do_fillet_ahead` differ only in what `Ahead` does. The typed side states the same admission through `self_aiming!` and `bearing_taking!`. The lattice is written twice, with censuses to compare them.
- **S5 (Q7, likely).** `path/prefix.rs:346-357`. `closed_on_start` has an early return for `Via` alone, ahead of the general match on targets. It exists because `Arriving` is not a `Target`, so one closing form needs its own equality test and rebuild. The reader meets the exception before the rule.
- **S6 (Q2/Q4, likely).** `path/prefix.rs:368-372`. The comment on the "no target" arm explains binders, pending fillets and far-end anchors. The arm now also takes the remaining `FilletOne` forms, among them `EndsAt` and `Radius`, which do end on a written point. The words "one with no `Start` spelling" stretch to cover them.
- **S7 (Q1, likely).** `path/shape.rs` `StepForm::roles`. `RoleList::of(verb)` answers one list for `FilletOne`, and the form then narrows it for `Along`. Anyone who asks by verb gets a run out that the step may not draw, so there are two sources for one fact.
- **S8 (Q2, likely).** `path/arc_fillet.rs:145-162`. `end_at`'s doc derives a bound of 2R + r, and the code returns 2(R + r) as `past + past`. The slack is not mentioned. A mutant at 0.3 of (R + r) survived the tests, so nothing holds the bound that the comment argues for.
- **S9 (Q7, likely).** `path/arc_fillet.rs`, `ArrivalSide::Through`. An arrival with no end is given an invented far one so that a fit wanting an anchor can run. The type says "no end", and the next line manufactures one. That looks like a fit whose signature should admit the missing end, as `line_line_fillet_trims` now does with an `Option`.
- **S10 (Q1, likely).** The same idea in the two fits: `fit_lines` passes `ends.then(..)` into an optional `next`, while `fit_arcs` uses `end_at`. "No end" is handled in two ways, one per fit.
- **S11 (Q7, unsure).** `crates/profile/src/sugar.rs` `line_line_fillet_trims`: `len2.unwrap_or(setback)` reports a length for a side that has none. It reads as a measured value to whoever uses `lengths`.
- **S12 (Q7, likely).** `path.rs:4190`. `fit_arcs` takes a `resolver` function pointer, and `Corner::round` always passes `arc_fillet::resolve::<T>`. For the new verb this knob never varies. It is there for the old verbs' deferred binders, and will look odd once they go.
- **S13 (Q5, unsure).** `profile::Arc`, `profile::Line` and `profile::Pose` are very general names for "the arrival side of a fillet". `Arc` stands in a crate that also has `Segment::Arc`, `FilletFrom::Arc`, `FromForm::Arc`, `PieceRole::Arc` and `Seg::Arc`. A reader of `use profile::Arc` would expect an arc.
- **S14 (Q1/Q6, sure).** `Bearing`, `Pose` and `Arriving` duplicate what a sibling branch builds for `arc_onto`, by the body's own account ("Keep one"). I did not look at that branch. The body names no tracker row for the reconciliation.
- **S15 (Q7, unsure).** `path/words.rs` branches on `Verb::FilletOne` inside general sentence builders ("for a side straight ahead, or an arc by", "cannot leave along a side of this form"). Each is a one-verb exception in shared text.
- **S16 (Q4, likely).** The module docs of `path.rs:1-160` and `path/family.rs` still describe the fused verbs, pending arrivals and "the full matrix" as the whole fillet story, and do not mention `fillet_one`. That may be meant to wait for the unit that deletes the old verbs, but the crate's front page is now incomplete.
- **S17 (Q7, unsure).** `crates/viewer/src/sketch.rs:157`, `:3742`, `:3778`, `:3933`, `:4006`, `:4066`, `:4800`, and `widgets.rs:3204`. The viewer has arms for a step that no menu reaches, one with a comment saying so. They satisfy exhaustiveness and carry invented defaults that nobody will see tested.
- **S18 (Q3, likely).** `tests/one_fillet.rs:453`, `a_leg_after_along_leaves_the_tangent_point`. It checks that `.tangent()` carries on "along the written line", but replacing the written-line run with a fresh one leaves it green. The numbers are axis-aligned and exact, so the two runs coincide.
- **S19 (Q6, likely).** The body's comparison (360,000 corners) is "made once and not kept". Claims about the old verbs rest on it, and nothing goes red if they stop being true before the old verbs go.

## What I ran
- The `profile` integration suite without my probes: 901 passed, 1 ignored. `--lib`: 121 passed, 1 ignored. Doctests: all passed. `cargo fmt -p profile --check`: clean. `cargo doc -p profile`.
- The probes and mutants above. Unless another ε is named, they ran at 1e-9.
- Hosted CI at this head: the gate and change filter passed, and the lint, test, interval, Python, demo and viewer jobs were all **skipped** (draft). So no hosted run supports this head.

Files that found something are in `/tmp/claude-0/s/523781484013/scratchpad/rfil-x/`: `rfil_probe.rs`, `rfil_types.rs`, `rfil_base.rs`, `rfil_attr.rs`, `mut.py`, `mut2.py`, `mut.txt`. My checkout is back at the frozen head with no changes, and `/home/user/rfil-x-target` is deleted.

## What I did not look at
- Builds or tests of `editor-core`, `pncad`, `pncad-py`, `viewer` or the demos; clippy.
- The body's 331, 25 and 6,723 counts, and its list of calls that would move.
- Which corner the rule ought to choose, as instructed.
- `crates/profile/README.md` beyond its diff.

Isolation: I did not fetch, and read no `analysis/` branch, no other agent's checkout or scratch, and nothing on `repeat/orchestrator`. One disclosure: a `git log` of the merge base printed the titles of a merge from `repeat/orchestrator` ("the one-fillet unit cut into five"). I read no more of it.
