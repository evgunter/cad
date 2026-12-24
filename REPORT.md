# Review of PR 10303 at `aea6679b862` (merge base `76132d27b`)

**Verdict: APPROVE-WITH-FIXES.** I found no unsound read, no way to forge a certificate, and no body, volume or refusal worse than the merge base's in what I ran. Two things are owed before the merge: the test list on this head (finding 1), and the PR's account of cost (finding 2). The rest is text and structure.

**What the verdict rests on.** No hosted test ran on this head: its CI run is "success" with 18 check runs skipped and 3 passed (change filter, merge ref, gate). The PR says only clippy ran at this head. Its green list is from `03008110f`, before a merge of `main` that changed 392 files in `geom-brep`, `topo`, `geom` and `geom-core`. So it rests on my reading and on these runs at the frozen head:
- 87 operations compared with the merge base, through the public API (`review/ops.rs`, logs in `review/logs/`).
- Unit probes of `covers`, run-back and the edge door (`review/unit.rs`, `review/bent.rs`).
- 15 planted faults against the 7 `locus_certificate` lib rows and the 19 `analytic_rung3_certificate` rows, with a green control.

## Findings

1. **MINOR, DEMONSTRATED (looked up), sure. No suite has run on the merged tree.** The PR is a draft and says so. The full list must be green on the head that merges. I would not merge on the old list.

2. **MINOR, DEMONSTRATED, sure. A rod and cone boolean is about 1.5 times slower than at the merge base, and the PR does not say so.** `crates/topo/src/chord_join.rs`, `carried_chord_spec`.
   - Rod 0.559 with cone 0.968, release, no pins, both builds running side by side: A∪B 15.0 s → 22.5 s, B∪A 15.5 s → 22.4 s. In the main comparison, under more load, all six plain operations were 1.51 to 1.78 times slower.
   - Cause, from 26 stack samples a side: 23 on each side stand in `edge_contact` → `WedgeWalk::contact_class` → `length_upper_bound` → `speed_pieces_by_span`. That call rebuilds the speed pieces of the *whole stored net* on every ask (`crates/geom/src/curves/nurbs.rs:1415`, `:1744`). The chord used to store its cut net, and now stores the component's. The bound's value is still the span's alone, so no verdict moves.
   - On one 717-control section on a cone, four chords' edge doors cost 0.39 s on the whole net and 0.25 s on cut nets. One chord costs the same either way.
   - It is not the proof itself: see claim 5. Any open fitted section cut into several chords is exposed. Off a cone the saved proof can offset it, and on a cone no component proof is read.
   - The rebuild predates this PR and is filed (`work/tesslane/a-nets-speed-table-is-rebuilt-on-every-ask.md`, P3), but that row does not know of this caller. The PR's cost table measures ball ∪ rod only, whose components are loops, and gives the cone's "before" as "not measured".
   - Other pairs, summed: ball×rod 53 → 48 s, rod×rod 237 → 198 s, ball×torus 340 → 330 s, ball×cone 74 → 75 s, cone×cone 84 → 80 s. These ran under uneven load, so read only the large ratio.

3. **MINOR, BY-INSPECTION, sure. The module says that one rule serves both certificates, and it no longer does.** `crates/geom-brep/src/locus_certificate.rs:2-4`, `:601` (`Certified`), `:611` (`counts`), against `LocusCertificate::of_edge` (`:375`). See Style 1.

4. **MINOR, BY-INSPECTION, sure. Three docs still state the old rule, "where its support is the edge's":** `certify.rs:2760`, `certify.rs:3200` (`recertify`), `crates/topo/src/euler.rs:4307`. The rule is now that the certificate covers the edge.

5. **NOTE, BY-INSPECTION, sure. `CarriedComponent`'s doc is false** (`pair_section.rs:3992`). It says nothing gives a component another span and keeps its certificate. `PairSection::seat` (`:2753`) does exactly that. It is harmless, since the certificate names its own span and `covers` asks that one. The PR body's "fields are private … for the same reason" also reads wider than it is: `shape`, `winds`, `pad`, `reach` and `witness` stay public.

6. **NOTE, DEMONSTRATED, sure. At `f64` `covers` answers yes for intervals the edge door can never use.** A whole-turn proof covers 1.4 turns, two turns, a whole turn and an ulp, and an interval with its ends reversed, where `clamped_view` refuses. `covers_curve`'s doc says it covers "any interval a clamped view is cut over". I judge it harmless: every point is still the loop's, and `run_checks` refuses the interval before check 6. But `covers` is public, and its answer rests on that order of checks.

7. **NOTE, DEMONSTRATED, sure. "Run back twice it is `carrier` again" fails on bits for a signed zero** (`nurbs_iso.rs:98`, `carrier_run_back`). A spiric of offset `-0.0` comes back as `+0.0`. By `same_value` such a curve reads as another one, so the effect is a missed read, and never a false one.

8. **NOTE, BY-INSPECTION, sure.** `work/ssiarith/log.md:104` tells another program that `SsiBranch` is read by `span()`. The method is `params()` (`ssi.rs:2332`).

## Claims

1. **Soundness of a read: held.** The probes agree with the reading on outer ends, an ulp outside, NaN, and the pair in either order. One surface taken twice reads no, and so does a cylinder whose frame is moved along its axis (a miss, which is safe). Faults in the containment, band and pair tests each go red. The wide-box case I checked by inspection only.
2. **Limb 3 over a piece: held, with the limit the PR discloses.** The statement restricts to a piece. But a marched proof is unique *inside the search's slab*, and the edge's own door cuts to no slab, so the two are not the same claim. Within the operand's extent the difference reaches no edge. By inspection.
3. **Run back: held.** Line, circle and net come back bit for bit at `f64`, and are the same at `Interval`. The spiric does except at `-0.0` (finding 7). Negating an interval parameter was exact on every one I tried. Faults that skip the negation, the exchange of ends, or the run-back go red. A curve that equals its own reversal I did not reach by a run. By inspection the first arm answers and its interval is right.
4. **Loops: held for what can reach a certificate, and the doc is looser than that** (finding 6). An ulp below the opening and an ulp past the window read no. The view past the turn stood 4.6e-16 off the opening. Dropping the window, the whole-turn or the base-turn condition each goes red.
5. **Cones: first half held, second half fell.** `reads_both_nappes` stands in front of every read, and its removal goes red. The claims do differ. "Loses nothing but time" fails twice. The PR's own row says a chord can stop where the march did not (I met no such refusal). And an operation there is dearer than *before* the PR, not merely unimproved (finding 2). I suspected that a cone chord's own proof also charged it the whole net. It does not: a net bent by 6.7e-4 past 88 % of its length refuses over its whole span and passes over its first quarter, like the unbent one.
6. **Unforgeable: held, by inspection.** I followed `Proved`, `CarriedComponent`, `FittedCarrier`, `SsiBranch`, `Kept`, struct updates, `seat`, `uncertified`, rebases and dual maps. A certificate carries its own support, so placing it beside another curve yields a miss.
7. **What is still asked of each edge: held.** Ends, witness, contact class and check 4 run before or beside the read. Tier 3 at rest reads the edge's own certificate as well, so a short chord that passed does not refuse later. A row pins check 4.
8. **Decision record: held where reached.** Omitting the replay turns `a_read_records_what_a_derivation_records` red. The subdivision driver I did not run.
9. **Whole carrier and a span: held.** Volumes agreed on every compared body, mesh volumes to about 1e-4 relative. A STEP export or its re-import failed on 27 bodies on each side, the same ones. On cone bodies the re-import's reason differs: the head writes the whole net trimmed, the base its cut net. The exception for spline walls sits where the chord is made and tests both the divided surface and the partner. That it is *needed* I take from the PR.
10. **`carried_far`: held, by inspection and by result.** The comparisons are exact. Cone bodies have fewer edges than before with equal volumes: A∩B of two cones 8 → 6, cone less rod 5 → 3. Those are section vertices joined away as intended. I saw no crease lost that a volume would show.
11. **Nothing weaker: held on bodies and refusals, fell on time for rod×cone.** Nine pairs (ball×rod, ball×torus, rod×rod, rod×torus, ball×cone, rod×cone, cone×cone, torus×torus, ball×ball), up to 12 operations each: ∪, ∩ and − in both orders, (A−B)∪(A∩B) both ways, (A∪B)−B, (A∪B)∩A, and the union less a box and less a second rod. 87 compared: 52 gave a body and 35 refused, the same operations on both sides. 69 are identical, and all 18 differences are at rod×cone and cone×cone: fewer edges, the text of a STEP refusal, or the keys a refusal names. One refusal changed kind: rod×cone (A−B)∪(A∩B) was `SplineCrossingUnsettled` and is now `PointSplitCarrierUnsupported`. No panic. **rod×torus and torus×torus refused all six plain operations on both sides, so for them no body was compared.** ball×rod compared 3 operations.
12. **The rows can go red: held at this head.** All 15 faults go red: low end, high end, any band, any pair, one order, cone read, no run-back, not negated, not exchanged, past the window, part of a turn, over a box past the turn, no replay, every certificate read, none read. The control is 26 green. The loosened row still catches what it was for, by inspection: it drops the locus against the plain build and compares it, whole, with the plain body's own copy. I did not re-run the `topo` and `sweep` mutants.
13. **The texts: fell in small places** (findings 3 to 5 and 8). O5's note, the `periodic_nurbs` doc and the filed rows read true. Removing the credit is right: on PR 7182 Ev speaks of trusting certificates kept in memory and says nothing of decision records.

## Spec deviations

Reported by the PR:
- A chord on a spline wall still stores its cut net, so `cut_arc` stays. Filed, with its reason.
- A search's certificate against a cone is not read. Filed.
- A dual's copy compares its locus with the copy, not with the plain build.

Not reported:
- The cost of a whole carrier to a reader that rebuilds per net (finding 2). The PR gives "charged the whole curve" as its reason for keeping the cut on spline walls. The same kind of charge, in time and not in verdict, falls on cone chords.
- `read_or_derive` no longer serves the locus (finding 3).

## Rubric

- **Idiom and structure: 4.** The certificate naming its own support is the right design and removes a class of bug. `of_edge` beside `read_or_derive`, and four spellings of one view, cost it the fifth point.
- **Test quality: 4.** Every fault I planted was caught, mostly by the row that names it. No row holds the cost of a chord of a long net.
- **Doc and comment honesty: 4.** Departures and stale measurements are disclosed unprompted. The misses are docs outside the diff's own hunks, and the unreported slowdown.

## What I did not run

- The suites as they stand, the slow rows, the Python and demo gates, clippy.
- The `topo` and `sweep` mutants, and callgrind.
- Any boolean over a box or at a dual scalar through the public API, and the subdivision driver.
- Any body of a torus with a rod or a second torus (all refused, both sides).
- Closed fitted sections on a cone that are cut into several chords, beyond what seeds 4 to 6 gave.
- Read and derived counts for rod×cone. With pins on I counted ball×rod only: 10/2, 8/2, 8/0, 8/0, 8/0, 8/2, in a pose of my own, not the PR's.
- I did not see any other review, or look up who wrote the code.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The first two findings matter most.

1. **Q1, Q4, Q5: two roles that were one** (`locus_certificate.rs:375` `of_edge`, `:707` `read_or_derive`). `of_edge` tallies, asks `here`, pins and relogs by itself, which is what `read_or_derive` does for a row. The generic function is left with one caller (`pcurve_cache.rs:7481`), while `Certified::Locus`, the module's first sentence and the `counts` doc still describe a shared rule. A change to how a read is recorded or pinned now has to be made twice, and nothing would notice if it were made once. Confidence: sure.

2. **Q4: a premise that the PR changed and its readers did not hear of.** Several readers were written when a chord's net was the chord. `length_upper_bound` is the one I caught costing time (finding 2). The class is every reader whose work, and not only its answer, grows with the stored net: limb 2 reads `net.domain()` too (`pcurve_cache.rs:4919`, `Limb2Net::of`) and clears only the parts that meet the window. The PR's sibling sweep looked for *wrong* readers of the domain and does not mention *dear* ones. Confidence: sure of the two named, likely for the class.

3. **Q1: "the clamped view of a carrier over a span" has four spellings.** `net_over` (`locus_certificate.rs:547`), `certified_net` (`pair_section.rs:3388`), `reading_of` (`certify.rs:6319`) and the match inside `door_limbs` (`locus_certificate.rs:411`). They differ in how they fail. The last recomputes a view that `run_checks` already made, and carries a refusal that looks unreachable from there. Confidence: likely.

4. **Q4: stale statements outside the hunks** (finding 4). All three are the old rule in the same words, so a search for "support is" finds the class. They sit on public doors, where a caller learns when a certificate is read. Confidence: sure.

5. **Q7: `Proved` holds the carrier and the span that its certificate already holds** (`pair_section.rs:2799`). The reason, that a dual carries no certificate, is real and is given. The result is still two copies, kept in step by there being one constructor. `CarriedComponent` then spreads the same three as separate fields, which is how `seat` comes to contradict its doc. Confidence: likely.

6. **Q7, Q8: the shape of `ProvedBy`** (`locus_certificate.rs:105`, `:122`, `:124`). `PhantomData` in two variants and a function pointer that exists only in test builds are there to serve the pin. A reader of the release build meets a type parameter with nothing behind it, and has to find the cfg to learn why. Confidence: likely.

7. **Q2: long prose carries arguments that the code could carry.** The `covers_curve` doc spends a paragraph on past-the-turn views and still misses the longer intervals it accepts (finding 6). The word "interval" there means two things: what is asked, and what a view can be cut over. Confidence: likely.

8. **Q3, Q6: no finding.** Every planted fault was caught, and both deviations left standing have rows with an owner and a priority.
