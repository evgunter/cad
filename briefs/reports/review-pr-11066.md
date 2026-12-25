Review of PR 11066 at `4e136560f48`

Base for every comparison: tree `fc1d2a93` (main `7f263c904f4` merged with PR 10923 `93896aedd3c`).

**Verdict: APPROVE-WITH-FIXES.** Do not merge before F1: a `geom` test is red at the frozen head and green on the base. The change of decision itself holds. Over 120,000 posed points no answer moved.

## Findings

**F1. MAJOR, DEMONSTRATED, sure. A `geom` row goes red with this PR.**
`crates/geom/src/curves/on_carrier/rows.rs:423` `a_carrier_past_the_box_reads_a_point_on_it_conservatively` asserts `CarrierEscalation::Straddle(_)` at :431. The head answers `Gap`, enclosure `[0, 2.33e-8]`.
- Reproduce: `cargo test -p geom --lib --all-features on_carrier`. Head: 49 passed, 1 failed. With the base's `predicate.rs`, `allowance_rows.rs`, `solved.rs`, `solved/rows.rs` and `on_carrier.rs` put back: 50 passed.
- The whole `geom` lib at the head: 442 passed, 1 failed.
- The new answer is the one that the PR body describes, so the row is what is stale. The diff does not touch it. The body's "geom, fast set: 25 readings go from `Positive` to undecided, and nothing else moves" compares records, and does not say that a test failed. A search for this test's name in `.config/nextest.toml` found nothing, so I take it to be in the fast set.
```diff
--- a/crates/geom/src/curves/on_carrier/rows.rs
@@ :417
-/// carrier, and a point half a zero off reads not `On` but the straddle
-/// of its gap and reach against the lower bound. The answer is
+/// carrier, and a point half a zero off reads not `On` but undecided:
+/// its gap, for every candidate within that reach, is no one sign. The answer is
@@ :431
-            Err(CarrierRefusal::Escalated(CarrierEscalation::Straddle(_)))
+            Err(CarrierRefusal::Escalated(CarrierEscalation::Gap(_)))
```

**F2. MINOR, DEMONSTRATED; sure of the panic, unsure that a body reaches it. `within_eps_along`, which the row calls "sound", panics where its two ends are decided apart.**
- `crates/topo/src/replace_face.rs:5064` calls `straddle(.., near, far, band)`. `near` is `ε − gap + along`, the upper bound, and `far` is the lower one. The door takes `(lower, upper)` and hits `unreachable!` when the first is not below the second (`k_stats.rs:1084-1110`).
- Probe at K = 10, (gap, along) in ε: (0, 11.5), (0.5, 12), (6, 5.5), (7, 6), (20, 19.5) and (30, 40) each panic. `corner_apart` with a pair 6ε apart and a reach of 5.5ε panics too.
- It needs `along` of about 4.5ε or more. Reaches are a few float steps today, so only large coordinates at the least ε come near it.
- The same line is on main, so this PR did not bring it in. But the PR's row gives this function a new reason to stay as it is, and `a_pair_is_read_for_every_candidate_within_its_reach` says "the pair straddles" of a pose (0.5ε, 4ε) that is only in band, so the straddle arm is never run.

**F3. MINOR, DEMONSTRATED, sure. The same fault is left at a third `one_record` reading, and neither the row nor the body lists it.**
- `crates/topo/src/one_record.rs:578` reads `OneRecordRead::OnRecord` through `read_as`. For a curved edge of a planar face the number is a cover's range (`PlaneGap::at`), "a sound bound over all of the cover". Past the band it answers `Definite`.
- Probe: quadratic Bézier edges in a planar sheet, the kept plane tilted so that the farthest point (sampled 20,001 times) stands 9.9ε off, which is in band. 53 of 96 poses are refused as "stands definitely off it", with margins up to 10.7ε. The loosest cover read 1.081 times the true distance.
- The refusal itself is right. The word is not shown, which is what this PR fixes one line up.

**F4. MINOR, DEMONSTRATED, sure. What a bound-only refusal tells the user is still more than the bound shows** (claim 8).
- `one_record.rs:287` now says "is not shown to stand on it". The same sentence still says "no record they wear holds every cell the act moves within ε" (:321) and "the input's geometry is to blame" (:327), and advises "tighten ε below the gap between the faces" (:266).
- Probe: two equal nets, one vertex slid 30ε along the net. The vertex stands on the record and there is no gap between the faces, and all three clauses are printed.
- For the short torus face (under 2ε off, bound 20ε) the advice is wrong in the same way: the bound is no gap.
- This is better than main, which said "definitely off".

**F5. NOTE, DEMONSTRATED, sure. An in-band measurement loses to a larger bound.** An edge measured 5ε off beside a description bound of 20ε is refused naming the face and `[0, 2e-8]`, not the edge. Both are `InBand`, and `worse` (:360) takes the larger size. Main named the face too. The body's "where a vertex or an edge is measured off, that cell is named" is true only past the band.

**F6. NOTE, DEMONSTRATED, sure. The text of an ordinary in-band gap changes too, and the body does not say so.**
- At `f64`, a gap in band at a foot with any reach was "margin 5.1e-9 lies inside the ambiguity band … a near-coincidence". It is now "enclosure [4.9e-9, 5.1e-9] cannot be classified against the ambiguity band".
- Its `terminal_sliver` goes from false to true: 9,834 of 60,000 probe poses at K = 10. I found no reader on this path that acts on the flag at `f64`.

**F7. NOTE, DEMONSTRATED, sure; no caller reaches it. A negative length behaves differently.** `decide_reaching` of −2e-8 with a small reach is now `Ok(Negative)`, where main fell through to its straddle. A length just below zero with a reach near ε is refused as "[0, 5e-10] cannot be classified against (1e-9, …)", a statement that is false on its face. Every caller passes a norm or `abs()/fall`, and the doc says "never negative", but nothing holds it.

## Claims

1. **No answer changes side: held.**
   - Grid of 6,040 cases at `f64` and `Interval` (reach zero, below and above the length, at and one float past each band edge, ∞, NaN, negative; enclosures of every pair of lengths) against main's two decisions written out. With length ≥ 0 and reach ≥ 0 there is no difference in `decide_reaching`, and in `decide_lengthened` only `Positive` becoming undecided.
   - A negative reach is now poisoned, where main could answer.
   - `edge_join::past` has main's truth table by reading, and its rows pass. `decide_reaching_signed` is untouched. `Sym` by reading only: a zero with a reach is decided on its bracket, as before.
2. **Swallowed nowhere: held, by reading and by one large probe.**
   - `on_carrier` answers `On` only on a `Zero` and `Off` only on the lower bound, so a gap that is undecided instead of "past" can change only the refusal.
   - Probe: the old gap reading put back behind a switch, 120,000 random points on ellipses (axis 1e-3 to 1e5), spirics and splines, K = 10 and 1.04, part of them at `Interval`. **Answers changed: 0.** Refusals: 4,996 `Straddle` and 1,270 `InBand` became `Gap`.
   - Last readers, followed by reading, all treat every `Err` alike: `restart` (`.ok()?`), `Span::read_steps`, `walk::return_steps`, `curved_edges::passes`, `foot_read_at`, `spline_face::settle`, `carried_site_refusal` (`CarrierGap` is special only for a stood-in circle, which has no reach). In `one_record` every reading but `Zero` refuses or tries the next record, as before.
   - Rows run green at the head: 132 in `topo` (containment, curved edges, edge join, corner, stood-in circle), 739 in `geom-brep` (curve × face, pair section, span, meet, one-plane).
   - Not re-counted: the 72 + 8, 7 and 25 readings.
3. **Falsified in part; the loss is disclosed.** There is such a case: `displacement_over` on coaxial cylinders is the distance itself. At 20ε main said "definitely off", rightly, and the head says "[0, 2.0e-8] not shown to stand on it". It still refuses. Planes are not affected. A vertex's sum is a true bound. DL5.2 already names the means for a distance that can be measured at one place (`decide_measured`).
4. **Held, by reading.** `near_gap` is the plane's offset at the carrier's end, on an `f64`-only lane. Both constructors of `ReanchorPastCarrierEnd` pass a measurement. The refusal text is unchanged, the shell verb folds it with `Supremum` as it did the measured arm, and the bindings do not name it. The `encl_curved_loft_shell` row got tighter.
5. **Held.** `within` changes the refusal alone, and the terminal flag is computed before the floor. For length ≥ 0 the upper end is the larger magnitude, so no reader of `edge_reach`, `may_be_zero` or `binds_before` sees a different answer. The floored enclosure misstates only a negative length (F7).
6. **Held, by reading.** Inside is `gap − along` at one meter. Past is `gap + along + 2ε`, with its near side at the other meter. They are not two ends of one quantity, and here `straddle` gets its arguments in the right order. The `Desync` arm rests on `along ≤ ε`, which `On` gives.
7. **Falsified in two places** (F2, F3).
   - Sound by reading: `RunBoxApart`, `FarShortOfATurn`, `height_against_tube`, `SiteFootWindow`, `farther`, `settle`'s probes, and the scaled doors at `ssi/certify.rs:5427,5453`, `certify.rs:1027,1042`, `spline_trim.rs:1885`, `chain_parity.rs:74`, `pcurves_rings.rs:876`, `mate/value.rs:989` and `coincide/replay.rs:949`.
   - Missing from the list, and sound: `SectionChoice::held_past` (`pair_section.rs:233`), a chosen width that only steers.
8. **Falsified in the text** (F4), with F5 for the mix. A definite reading ranked above a larger bound is true as told.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6. The first two matter most.

- **S1 (Q4, sure). The PR's own row file contradicts itself.** `work/scalar/a-margin-less-a-bound-…md` still ends "None of the three sites that take a definite sign from the wrong side is a one-line move", and lists `CellOnRecord`, `bound_within_eps` and `decide_lengthened` as open. This PR closes all three and deletes one of them.
- **S2 (Q4, sure). Prose still says "straddle" or "definite" where the answer moved.** The class, beside F1's row:
  - `geom-brep/src/curve_face/rows.rs:315` ("read as the straddle of gap and reach");
  - `geom-brep/src/curve_pair/arc_held_rows.rs:3720` ("refuses on the straddle");
  - `topo/src/one_record_rows.rs:826` ("at `d = 30ε` it refuses definite"), above an assertion this PR changed to the opposite.
- **S3 (Q4, sure). Open rows cite code that is gone.** `bound_within_eps`: `work/boxfinish/a-leaf-is-refused-as-final-…md:41`, `work/germ/size-refusals-left-unrowed-…md:47`, `work/scalar/the-margin-allowance-parameter-…md:35`. `EndGap`: the paragraph on `ReanchorPastCarrierEnd::gap` in `work/scalar/certificate-bound-fields-…md`.
- **S4 (Q5, likely). `ClassReading::InBand` now holds readings that are not in band.** Its doc (`one_record.rs:204`) says that `Indeterminate::in_band` tells a measured one from a bound. It does not at an enclosure scalar, where a measured residual across the band's edge also reads false. At `f64` a bound of 1.6ε, inside the band, reads false too. `ClassUnheld::refusal`'s doc (:340), the "falsifier" paragraph (:196) and `validate.rs:6738` still speak of two states.
- **S5 (Q1, likely). `upper_bound` and its "mirror" `lower_bound` differ.** `lower_bound` keeps every answer where no bound went in. `upper_bound` drops the far side whatever went in. That asymmetry is what costs claim 3 its definite answer.
- **S6 (Q1, likely). Hand-written two-end pairs remain beside the one door**: `within_eps_along` and `decide_reaching_signed`. The first is where F2 is.
- **S7 (Q3, sure). The new rows can go red.** See the mutants below. The straddle arm of `within_eps_along` is run by no row (F2).

## What I ran

- `geom-core` lib: baseline green (1,170, with two probe rows of mine). Mutant "refusal not floored": red on `an_undecided_distance_is_never_said_to_be_negative` alone. Mutant "a `Zero` quotes the nearer end": red on `a_zero_over_two_ends_reports_the_farther` alone (`predicate` and `solved` rows only).
- `geom` lib: whole at the head; the `on_carrier` rows on the base; the 120,000-pose probe.
- `topo` lib: the probes of F2 to F5; 132 reader rows; `one_record::` rows under four mutants, each putting one bound back on both sides. Each is caught:

| Bound put back | Row that goes red |
|---|---|
| nets' gap | `a_wall_on_a_net_is_read_by_the_nets_gap` |
| `region_bound` | `the_curved_arm_refuses_…`, `a_cylinder_sheet_…` |
| `far + was` | `a_vertex_whose_bound_is_past_the_band_…` |
| `far + limb` | the same row |

- `geom-brep` lib: 739 selected rows, green.
- **Not run**: `sweep`, `editor-core`, the integration tests, other values of ε, clippy, the gates, hosted CI. No body was built end to end. I did not trace a body to F2's panic.

## Deviations

- Disclosed: `clear_of` stays a pair (right, claim 6); `near_gap` is a measurement (right, claim 4); the seven `Held` sites and `bound_or_identity` are left on the row (scheduled there).
- Disclosed as unfinished: the body's `geom-brep` record comparison ("running") and its results section. Both are owed before merge, and F1 is what they would have shown.
- Silent: F3 and F6. F3 owes a line on the row or a fix.

## Machine notes for you

- **My `topo` test build may have cost another lane a build.** At about 10:32 UTC it overlapped another large `rustc` and the kernel killed both for memory (mine 17988, the other 18295, not mine). If a lane's build died then with SIGKILL, that is why. I put a memory guard on my own build after that.
- I twice stopped my own runs with `pkill -f` by pattern instead of by process id. The patterns were my own script's path and `test -p geom-core --lib --all-features`. The process list just before showed no other match, but I did not check at that moment.
- My worktree, target directory and scratch files are removed. Nothing was pushed, posted or committed, and `/home/user/cad` is clean.
