# Review of PR 11211 at 273703a0cb8

**Verdict: APPROVE-WITH-FIXES.** The doors do what they claim. I found no wrong answer and no wrong finality. One fix is needed before merge: the docs gate is red at this head (M1). The rest is minor. Main below means the merge base, 96c18da9ffd.

## MINOR

**M1. The PR deletes `region::reached`, and one doc link to it is left, so the docs gate fails. Blocks the merge.** DEMONSTRATED, sure.
- It is `crates/topo/src/region.rs:458`, the `# Errors` of `meetings`: "disagree ([`reached`]) sets the path". The PR fixed the two sibling links and missed this one.
- `cargo doc -p topo --all-features --no-deps --document-private-items` with the gate's lints (`-D warnings -A rustdoc::private_intra_doc_links`) gives `unresolved link to reached`. It is the only error.
- The link was already broken at 99acb2d7fe5, where the body reports "the gates" as run. CI does not show it: at this head the lint job reads "skipped" and "gate ok" is green.

**M2. A question that the new doors answer can still leave an `indeterminate` K sample.** DEMONSTRATED at the door, sure. The effect on a real sweep is by reading, likely.
- At `Probe`, `decide_whether_positive` of -5e-9 (band 1e-9, 1e-8) answers `Ok(false)`, and its sample says `Indeterminate`. This happens with `reach: None` and with a reach of 1e-10.
- Cause: `one_sample` re-tags the kept sample only where the decision is `Err`, and the `None` arm of `of_one_sign` does not go through it. `one_sample`'s doc says the sample is kept "as the decision came out".
- k-lint's rule 1 flags every `indeterminate` row, so a landing 5 nm past an apex would be reported as an in-band landing though it was answered. `decide_past` has `SampleOutcome::Within` for the same case.
- By reading, the `None` arm also leaves the re-valuation recorder's entry as not answered.

**M3. The search missed hand spellings of the same class, and the row closes as if it had them all.** BY-INSPECTION. That they exist: sure. That they are harmless: likely.
- `geom_brep::roots::spread_readings` (`roots.rs:376`) decides `value - spread`, then `value + spread`, two records under one row. `rounded_readings` beside it does the same. Three callers in `curve_face/pose.rs` (near 2637, 2983, 3009) each merge the two ends their own way.
- `topo::census::enclosure_reading` (`census.rs:8420`) is positive against the rest over two ends (`Enclosed::Above` / `AtMost`): the new door's question, by hand. On a refusal it reports the lower end's escalation first.
- `props::settle::relation_step` is disclosed in the scalar row, and not in the body or the closed row.
- In the first two the spread or the ends are a `T`, not a `Reach`, so finality at one end is a member's own. I found no wrong finality there. The row should name them with that reason.

## NOTE

**N1. `encloses_a_zero` is not what `Unreached::Straddle` told.** DEMONSTRATED, sure. Main asked whether the hull holds the number 0. This asks whether it meets the band's zero. At `f64`, a value of 2.11e-12 with a reach of 1.79e-12 at ε = 1.37e-12 was `InBand` on main and "encloses a zero" here. In one run they differ on 7,361 of 429,048 refusals at `f64`, and 40,044 of 475,258 over boxes. No production code outside `geom`'s `on_carrier` calls it, and that call is not touched, so only the tests' two classes move. The body presents it as the replacement and does not say that the line moved.

**N2. The one answer that moves is right, and is not pinned in topo.** DEMONSTRATED, sure. Mutant D2 below, main's behaviour for a landing with no reach, passes all 465 topo rows that I ran. Only geom-core's door row catches it. The new region row covers a reach at `Interval`.

**N3. The body's reason that the corner gap cannot move at `f64` is not the real one.** DEMONSTRATED, sure. The door does answer more than main's hand spelling (value 1e-8, reach 5e-10: main undecided, here "not negative"). The site does not move because ε - gap never passes ε.

**N4. "A box leaves what its members leave" holds up to an ulp.** DEMONSTRATED, sure. The box [-5e-324, 0] with a reach of exactly ε answers, and its member -5e-324 at `Interval` refuses. It is outward rounding and costs nothing.

## The claims

1. **Every candidate's answer: holds.** 400,000 random boxes and reaches per run, 5 seeds, three questions, three ε, with values on the band's edges and an ulp off them. NaN, infinite, negative and `f64::MAX` reaches refuse, not final. Empty and unbounded boxes, a value zero by form, and a reach sharing its parameter all read correctly.
2. **Finality: exact both ways** in the same hunt, for all three questions. `None` follows the same rule.
3. **The record: no reader found** that the missing entry fed (reading, likely). All 431 topo unit rows whose names speak of records, verdicts or logs pass. I did not re-run the 363 drives. By the body's own count they never reach the one-sign doors, so `short_of_end` at an open end and `within_eps_along` under a reach rest on rows alone.
4. **The apex pose: holds.** I built a face on both nappes whose straight edge runs through the apex, stood up to 0.9 ε sideways, so legs meet it between ε and Kε past the apex. Over 150 poses, 39 paths went from in-band to unread and none gained a side. `topo::curved_face_containment` answers the same on both trees in all 150. The body fails at-rest validation with 8 findings, so this shows the containment door and not a valid part. By reading, a path left with no crossing is `Unread`, so "off the leg" is not taken for more.
5. **No other `f64` answer moves: holds** at `decide_reaching_signed` and at the gap site, 600,000 random cases per run each. At the open end every move is undecided to "off", with the far candidate between ε and Kε past.
6. **The two left out are rightly so** (reading, likely). For missed sites see M3.
7. See N1. The tests do still go red: D5 and D6 below.
8. **The rows can fail.** Ten mutants, all caught:

| Mutant | geom-core rows red | topo rows red |
|---|---|---|
| D1 one candidate of the asked sign answers for all | 2 | 3 |
| D2 no reach: refused in the band on the other side | 1 | 0 |
| D3 the other side answers only wholly in one sliver | 1 | 0 |
| D4 the asked side of the band answers "no" | 1 | 4 |
| D5 a one-sign refusal names one end, not both | 0 | 1 |
| D6 the signed door reads as a distance | 0 | 1 |
| S1 the open end drops its reach | not run | 2 |
| S2 the open end asks the mirror question | not run | 5 |
| S3 the corner gap drops its reach | not run | 4 |
| S4 the ray walk's pair drops one reach | not run | 2 |

D5 and D6 are door behaviour that geom-core's own rows do not hold.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. The first two matter most.

- **Q1, `predicate.rs` `of_one_sign` beside `TwoEnds::less` and `reaching`** (likely). The two are one skeleton twice: the NaN guard, the `end` closure, `one_sample`, the hull, `over_ends`, then finality from `reading_alone`. They differ in which signs count as alike. The finality test is written twice, once with an extra side check.
- **Q1, one sign against the rest now has four spellings** (likely): `decide_past`, `decide_miss`, the new pair, and `census::enclosure_reading`. `decide_miss` and `decide_whether_positive` both answer positive against zero and negative, and prose alone tells them apart.
- **Q2, the finality rule** (sure). It is stated in the README, on `of_one_sign` and on `decide_whether_negative`. What enforces it is one expression in `of_one_sign` and the grid rows. The README also keeps the wider sentence just before it, "final only where the reading alone is in the band", which the closed row calls too wide for these questions.
- **Q5, the names** (likely). `decide_whether_negative` and `decide_whether_positive` do not say that a reach is read, where `decide_reaching` and `decide_reaching_signed` do. `decide_positive` against `decide_whether_positive` is a gate against a question, one word apart.
- **Q7, where `None` is handled** (likely). `of_one_sign` takes `Option<Reach>`. `within` and `either_way` take a `Reach`, and two functions in `solved.rs` match the `None`. The four doors over a reach are split between `solved` and `k_stats`.
- **Q7, `Decided` from `of_one_sign`** (unsure). It can pair `Zero` with a margin of 5e-8. The door drops the margin, but the margin watch sees it.
- **Q4, M1 is a half-fix** (sure): two of three links to a deleted name.
- **Q3, `solved/rows.rs`** (unsure). The new counts (`finals > 1000` and the like) are floors on a fixed grid, so they are fixtures and fine.
- **Wrapping** (sure). Over-long doc lines remain in `decide_reaching_signed`, `within_eps_along`, `gap_within_eps_along` and two docs in `solved/rows.rs`, though the head commit says the docs are wrapped.

## Ran, and only read

- **Ran at the head:** the hunt; the docs build; 465 topo rows (region, ruled, torus, sphere, `replace_face`, `ray_walk`, leg over edge) at the default ε; the 431 record rows; 212 slow integration rows, 28 of topo and 184 of editor-core. The topo and integration runs used a tree holding the mutants, switched off.
- **Red on main too, with the same message** (all `editor-core::all`): `m10_di_dual_corpus::at_rest_census_verdicts_match_f64_at_interval`, `m10_p_fence::the_interval_corpus_holds_sectcones_move_unjudged`, `the_lanes_record_alike_at_the_nominal_interval::die_composed`.
- **Not finished, so unknown:** `cut_cylinder` and `die_composed_tour`, each in `the_lanes_record_alike_at_the_nominal_interval` and in `a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval`. All four passed my 400 s limit. In a longer rerun one tour row was killed for memory and I stopped the rest. These pin records, so a nightly should answer for them.
- **Only read:** `cross.rs`, `link.rs`, `ops.rs`, `on_surface.rs`, the pose readers, E6 and E12. I ran no geom-brep, geom or sweep suite, no clippy, and topo at no other ε.

Pushed to `review/one-reader` (never merges): the hunt (`crates/geom-core/src/solved/hunt.rs`), the apex probe (end of `ruled_region_rows.rs`), and in `review-probes/` the mutants as a patch and the apex answers, main against the PR. Nothing was posted on GitHub.


Correction by the reviewer: the box hunt of claim 1 passed on 4 seeds, not 5. The first run stopped on the ulp case in N4; the hunt then skipped member checks where an end lies within rounding of a band edge.
