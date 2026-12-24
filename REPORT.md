# Review of PR 10303 at `aea6679b8` (reviewer lane 2)

Diff read against merge base `76132d27b`. Probes, logs and the planted-fault patch are on `sect/review-10303-2` under `review-probes/10303-2/`. I read no other review, branch under `analysis/`, session or comment, and glimpsed none. The PR had no comments and no reviews when I read it.

## Verdict

**APPROVE-WITH-FIXES.** I found no unsound read and no regression against the merge base. The one thing that must happen before merge is finding 1: no suite has run on the frozen head.

What the verdict rests on: my own reading of the whole diff; 16 planted faults (10 in `covers`, one in the replay, five in the hand-downs), all run at the frozen head; 181 end-to-end boolean results compared line by line with the merge base. It does **not** rest on the gate: on `aea6679b8` and on every earlier head of this draft PR the hosted jobs (lint, test, slow set, interval) are *skipped*; only "gate ok", "change filter" and "merge ref" ran.

## Findings

1. **MAJOR (process), DEMONSTRATED, sure.** Nothing but clippy has run on the frozen head. The body says so itself ("What ran": clippy at `aea6679b8`, everything else at `03008110f`, "being rerun"). The merge between the two (`03008110f..aea6679b8`) took 1008 files from `main`, among them 2136 changed lines in `crates/topo/src/boolean/join.rs`, 278 in `crates/topo/src/chord_join.rs` and 53 in `boolean/edge_join.rs`, three files this PR itself edits. How: `git diff --stat 03008110f aea6679b8`, and the check runs of the head via the API. My own runs below cover part of it, not the fast sets or the slow rows.
2. **MINOR, BY-INSPECTION, likely.** `crates/geom-brep/README.md:120-123` (C2, "The proof at rest is the proof that was first made … nothing that only a search knew may be needed") is left as it was, while an edge may now hold a march's certificate whose region is the march's slab and the operation's extent (`locus_certificate.rs:105-125`, `SearchRegion::Slab`). A validator at the door proves another statement (another box) than the one held. The test-build pin (`march_again`, `locus_certificate.rs:558`) compares the outcome only. The body discloses the mechanism; the clause's sentence is not reconciled with it.
3. **MINOR, DEMONSTRATED, sure.** `nurbs_iso.rs:101`, `carrier_run_back`: "Run back twice it is `carrier` again" is false by bits for a net with a `-0.0` knot and for a closed-form curve with a `-0.0` offset (`0.0 - k` gives `+0.0`). It is true by `==`. `covers` compares by bits (`locus_certificate.rs:269`), so such an edge loses a read and derives; it is never read wrongly. How: `views.rs` probe, `probe10303b`.
4. **NOTE, DEMONSTRATED, sure.** "exact for every kind" (same doc) is exact in the stored numbers; the f64 evaluation of a net at `t` and of its run-back at `−t` differ by up to 1.3e-15 (0 for lines, circles and the closed forms). No reader I found needs bit equality of the two evaluations.
5. **MINOR, DEMONSTRATED, sure.** `analytic_rung3_certificate.rs:986`, `a_split_child_reads_its_parents_proof_and_records_alike_at_both_scalars`, stays green when a read replays nothing (planted fault 5, `relog` removed at `locus_certificate.rs:396`); only `a_read_records_what_a_derivation_records` (`:907`) goes red. "Records alike" there means the two scalars alike, not read and derivation alike.
6. **MINOR, BY-INSPECTION, likely.** `door_limbs` (`locus_certificate.rs:403-426`) cuts the clamped view a second time beside `certify::reading_of` (`certify.rs:6319`), with another refusal for the same failure (`Unsupported` at `:414`, where `reading_of` gives `PeriodicView`). I found no input that reaches the arm.
7. **MINOR, BY-INSPECTION, likely.** `searched` has an arm for `Lane::AtRest` (`locus_certificate.rs:462`) that no production caller passes, and `prove_again`'s chart arm (`:341`) returns an error string for it. Dead code that reads as a third way to make a certificate.
8. **MINOR, BY-INSPECTION, sure.** The doc of `CarriedComponent` (`pair_section.rs:3997`) says nothing gives one another span and keeps its certificate; `PairSection::seat` (`pair_section.rs:2753`, `:2769`, `:2780`) builds one with another span and `..component.clone()`. No harm follows, because `covers` is asked again of every edge; the sentence is false as written.
9. **NOTE, DEMONSTRATED, sure.** One of 181 results differs from the merge base, in the 9th digit of a re-import gap (`rod,rod-blind-cross subtract ba`: 9.999501116e-9 at base, 9.999501061e-9 at head, same STEP byte count). So the stored numbers of that result moved by about an ulp. Volume, area, mesh and the refusal class are the same.
10. **NOTE, DEMONSTRATED, sure.** At f64 a loop's certificate is read past its base turn, at a box it is not, so on such an edge f64 reads and the box derives. I did not run a body through both to compare their logs.
11. **NOTE, DEMONSTRATED, sure (pre-existing, not this PR's).** STEP re-import of nearly every result with a spline edge fails, identically at the merge base ("a built carrier that does not reverse", "a built spline carrier whose end does not project onto it", `Ambiguous{EdgeOnDescription}`). Also identical at base: `lofted-cylinder,ball-off-axis` subtract-ba and both intersects end `ResultInvalid{VolumeUncomputable}`, and its union's volume differs between the two orders in the 7th digit.

## Claims

1. **`covers` is sound — held.** Faults planted one at a time, each red in the row the body names: no upper containment (3 rows), pair ignored, band ignored, `covers` always false (2 unit rows, 7 integration rows). A same-kind pair named the other way round (two cylinders) derives and reads to the same record, whole and over a piece (my added row).
2. **Limb 3 over a piece — held by inspection**, with the gap of finding 2. End to end, making every edge derive at its own door (fault 20) changes no result in 18 operations (ball/rod open arcs, cone/ball twice).
3. **`carrier_run_back` — held for the read, fell in two sentences** (findings 3, 4). Interval not negated → red (`a_curve_run_back_reads_over_the_negated_interval_alone`). No kind I built equals its own run-back.
4. **Loops — held.** Inside the base turn 0 of 7800 box evaluations are disjoint from the base opening's; past it 10 of 3384 are (gap 6.7e-17), so the box's exclusion is needed. Dropping the base-turn test, the `whole` test, the window, or giving the box f64's rule: each red.
5. **Cones — held.** Fault 4 → `a_searchs_certificate_against_a_cone_covers_no_edge` red. End to end the exclusion is what makes 4 to 7 edges per cone operation derive; with it removed the results are the same on my two cone/ball pairs, so nothing I ran shows the harm, only the tests in `ssi/certify.rs` on the double cone do.
6. **Unforgeable outside tests — held by inspection.** Fields private; constructors `at_the_door`, `searched` (`pub(crate)`, f64), `narrowed`; `stand_in` under `cfg(test)`. Finding 8 is a doc, not a hole.
7. **Ends, witness, contact class, check 4 — held by inspection**; the short shallow chord passes where the base refused, as the spec item asks. Not run: the sweep rows that pin it.
8. **Replay — held for f64 (fault 5 red); not reached for f64 against box** (finding 10).
9. **Readers of a chord read the span — held as far as run.** All chords on analytic walls give the base's results. The `cut_arc` exception is *needed*: with it removed (fault 16) all 12 lofted-cylinder operations fail, 9 of which pass with it. Always cutting, or dropping the component's certificate: the topo unit row red. Complete: not shown; on spline walls my runs count 0 locus reads and 0 derivations, so the exception's edges never ask for a locus certificate in what I ran.
10. **`edge_join::carried_far` — held.** Fault 6 → `a_curve_beside_itself_run_back_carries_at_the_negated_parameters` red. It compares by `==` (`edge_join.rs:1515`) where `covers` compares by bits; harmless in what I ran.
11. **Nothing weaker or wrong against the base — held on what I ran.** 20 pairs × union, subtract, intersect × both orders (balls, rods, crossed and blind rods, cones, a torus, a brick; open and closed arcs), two nested operations, and each result moved rigidly and finished again: 181 lines, one differing in a last digit (finding 9). Two lofted-cylinder pairs, run apart at both commits, agree in all 12 operations, failures included. Refusals are the same four at base and head. Locus derivations fall (ball/rod blind union: 16 → 4; cone/ball union: 13 → 7) with reads + derivations constant.
12. **Rows can go red — held for the unit and integration rows I ran** (14 faults red in a named row, all at the frozen head, so after the last two merges).
    **Not reached:** `a_dual_body_copies_out_to_its_plain_build` (read only; it now drops `": locus"` differences at `:61` before comparing), and the sweep rows for faults 16 and 19, whose end-to-end effect I saw only in results and counts; the row for dropping an edge's own proof (my fault 21) I did not run at all (fault 18/19: 52/0 → 44/8 or 48/8, results equal).
13. **Texts — held, except findings 2, 3, 5, 8.** The O5 note now names two rows, both filed and both passing `work.py lint`. The `periodic_nurbs` module doc matches the code. The credit to Ev is gone from `read_or_derive`.

## Spec deviations

- Reported by the PR: the spline-wall chord keeps its cut net; the cone exclusion; boxes hold door-made certificates only. Each is filed as a row and each is an improvement on doing it wrongly (see Q6).
- Not reported: none found in behaviour. Finding 2 is a clause left unreconciled, not a behaviour.

## Rubric

- **Idiom and structure: 3.** One sound choke point (`covers`), but f64-only data inside a generic type (`PhantomData<T>` at `locus_certificate.rs:105`, `:124`, a `fn` pointer at `:122`) and three near-copies of "carrier as a clamped net over a span".
- **Test quality: 4.** Every planted fault in the certificate went red in a named row; one row promises more than it catches (finding 5).
- **Doc and comment honesty: 3.** Careful and mostly true; four sentences are not (findings 2, 3, 4, 8).

## What I did not run

The fast sets, the slow rows, the interval rows at either ε, `run-gates.sh`, `doc-gate.sh`, clippy; any sweep `all` row (the cone/ball slow row, the dual copy row, the lofted rows); callgrind or any timing claim; picks; a body at box scalar; the second stream of end-to-end planted faults stopped early (`ball,rod-through` under fault 18 has one line, `rod,rod-blind` none).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The three marked ★ matter most.

- ★ **Q1 (parallel roles), likely.** `certified_net` (`pair_section.rs:3388`), `net_over` (`locus_certificate.rs:547`) and `SsiBranch::net` each turn a carrier and a span into a clamped net. A certificate's soundness now rests on the reader and the prover cutting the same net, and three cutters can drift apart by a knot. The class: a proof re-read by rebuilding its input, where the rebuild has more than one author.
- ★ **Q1, likely.** `door_limbs` (`locus_certificate.rs:403`) beside `certify::reading_of` (`certify.rs:6319`): the same reading, with two refusals for one failure (finding 6). A caller matching on the refusal sees one or the other by the path taken.
- **Q1, sure.** `Proved<T>` and `CarriedComponent<T>` (`pair_section.rs:3997`) carry a carrier and a span beside a certificate that holds its own. Two copies of a fact with nothing keeping them equal; `seat` (`:2769`) already makes them differ, on purpose.
- ★ **Q2 / Q5 (a comment doing the code's work), sure.** "Nothing gives one another curve or span and keeps its certificate" is a rule held by a sentence, and the same file breaks it (finding 8). The type lets any holder rebuild the struct. What makes it safe is `covers`, which the sentence does not mention. The class: an invariant stated in a doc where the real guard is elsewhere.
- **Q2, likely.** `ProvedBy::Search` holds `again: fn(&LocusCertificate<T>)` (`locus_certificate.rs:122`) under a cfg, and `PhantomData<T>` twice, to say "this is f64 only" inside a type generic in `T`. The type could not say it, so a marker and a comment do.
- **Q3 (can this test fail), sure.** Yes for every certificate row I mutated. Finding 5 is the exception in name. I could not show that the loosened dual row still fails for a non-locus difference; I read it and did not run it.
- **Q4 (premises others cite), likely.** C2's "proof first made" sentence (finding 2) is the premise of the at-rest validator; the PR changed what an edge holds and left the premise. I did not list who cites it. Also `nurbs_iso.rs:101` is a premise `edge_join.rs:1515` leans on by `==` and `covers` by bits.
- **Q5 (promises), sure.** Findings 3 and 4: "exact for every kind" and "twice it is `carrier` again" promise more than signed zeros and f64 evaluation give.
- **Q6 (disclosed deviations), sure.** The spline-wall exception is an improvement over the rule it departs from: without it 9 operations that work stop working (fault 16). The cone exclusion costs derivations and I could not make its absence change a result, but the double-cone tests make the reason real. Dead `Lane::AtRest` arm (finding 7) is not disclosed.
- **Q7 (how I would have done it), unsure.** I would have expected the search's certificate to be made a door certificate once (proved again at the door when the march ends) rather than held as a second kind with its own region and re-proof function; that would leave C2 true as written. I do not know what it costs, and the body's counts suggest the cost is the point.
- **Q8 (context), sure.** I read the spec item, the O5 and C2 clauses, the whole of `locus_certificate.rs` and every changed hunk. I did not read the sweep rows' fixtures in full, and I know the STEP writer only from one function (`edge_curve` writes a net edge's whole net; unchanged by this PR).
