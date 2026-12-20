# Blind coding of reviews A and B, PR 9652 at head d74ad080b3 (rule 6)

Sources read: `rules-5-6.md`, `A.md`, `B.md`, `format-example.md` only. Both verdicts: APPROVE-WITH-FIXES. Both state "No MAJOR".

Columns: **Side** = BILATERAL / UNI-A / UNI-B. **Sev** = as each report labels it. **Demo** = exec (demonstrated by execution) or insp (inspection only).

## Findings

| # | Finding | Side | A sev | B sev | Divergence | Class | A demo | B demo |
|---|---------|------|-------|-------|------------|-------|--------|--------|
| 1 | The framed centred meet in `rates_on` (inj.rs:18552-18558) is pinned by no row: the meet-off mutant survives | BILATERAL | MINOR | MINOR (MINOR-1) | none | test-gap | exec: `framedonly` survives all 837 rows | exec: `no_meet` 0 red in fast sets and both slow rows |
| 2 | Docs at inj.rs:18772 and 18805 ("Red with the centred form off", "…the apex control is not signed") are false at head. B adds a third sentence, `on_side`'s doc 18973-18975 | BILATERAL | MINOR (folded into #1's finding line; style S6 `sure`; "not reported" deviation) | MINOR (MINOR-5) | none; third sentence is B-only | doc-or-claim | exec: `framedonly` leaves both rows green | exec: `no_meet` (third sentence insp, from the PR's own filing) |
| 3 | PR body's "only the geom row kills the leg-sign mutant" is false | BILATERAL | MINOR | MINOR (MINOR-3) | none (counts differ, see below) | doc-or-claim | exec: 12 topo rows, 2 sweep slow rows, own body probe red | exec: 14 fast rows red (11 topo, 3 sweep), own holds probe red |
| 4 | The filed `on_side` row carries no `priority` and no `cost` | BILATERAL | MINOR (also S15 `sure`) | MINOR (MINOR-4) | none | doc-or-claim (filing) | insp | insp |
| 5 | The meridian row no longer pins `on_side`'s closed form: its name and doc claim a subject it does not isolate | UNI-A | MINOR (also S10 `sure`) | not raised (B judges the dropped assertion right and leaves the question to the filed row) | n/a | test-gap | exec: `onside` leaves the row green | n/a |
| 6 | The filed row's "The row still pins `on_side`" is false, and its open question is answerable now (3 rows need the closed form) | UNI-A | MINOR (part of the filings MINOR; S15) | not raised (B: "says what was measured and no more") | n/a | doc-or-claim | exec: `onside` mutant | n/a |
| 7 | Retitled rates row's title overclaims ("a linear separator's rates no longer do"): on a spline chart they still do | UNI-A | MINOR | not raised (B: "the two retitled rows match the code") | n/a | doc-or-claim | insp | n/a |
| 8 | Four routed sites (`curving`, `cornered`, `Zero::Corner`, `tied_read`) have no row that tells framed from world; `monotone` not covered by the mutant | UNI-B | not raised (A ran no route-off mutant; says only that the witness "pins only that the framed path is taken") | MINOR (MINOR-2) | n/a | test-gap | n/a | exec: `world` mutant red on the lens row and slow flat-cone row only |
| 9 | `along.rs`'s fuzz is `gated_to!` `curves/boxes.rs` only, so edits to `surfaces.rs` / `azimuth.rs` / `frame.rs` do not run it | BILATERAL | style (S2, `likely`); in passing, inside the copy finding | MINOR (MINOR-6); also style `likely` | style vs MINOR | test-gap | insp | insp |
| 10 | The framed reading replaces the world one; the dispatch's "met with the world one" does not describe the tree (sound) | BILATERAL | NOTE; "not reported" deviation | NOTE ("not a defect"); "not reported" deviation | none | doc-or-claim | insp | insp |
| 11 | `tied_read` and `plane_side` on a C¹ spline chart now read box ∩ world-centred; "spline readers keep the world path" / "exactly the old path" is inexact (sound, in the row) | BILATERAL | NOTE | NOTE | none | doc-or-claim | insp | insp |
| 12 | The body witnesses (flat-cone row; geom `a_turned_carrier…`, n ∥ axis) pass the rate-corrupting mutants; correctness rests on the geom fuzz and older topo rows | BILATERAL | NOTE (also S13 `sure`) | in passing: table column "both green", NOTE on `ends`, rubric "the author's two body rows see only `world`" | NOTE vs in-passing | test-gap | exec: green under all 8 mutants | exec: green under 7 switches |
| 13 | `ask(1.5)` in the lens row asserts `Some(Ok(_))`, not Positive | UNI-A | NOTE (also S11 `likely`) | not raised (B reports the head reads Positive at 1.5) | n/a | test-gap | insp | n/a |
| 14 | The harmonic is re-minted by `Interval::from_bounds`: a `Def`/`Dac` decoration is not carried | UNI-B | not raised | NOTE | n/a | code | n/a | insp |
| 15 | `tied_read`'s `lean(f, tie)` and `off: f.dot(r)` (2653-2654) are world-box rate reads the rates row does not list, and the PR's shape sweep cannot match them | UNI-B | not raised (A: "found no rate read off a world box that the sweep missed") | NOTE (doc) + style `likely` | n/a | doc-or-claim | n/a | insp |
| 16 | Closed row's "A reading grown to the rim would certify them" is not a measurement | UNI-B | not raised (A: closed row "OK") | NOTE | n/a | doc-or-claim | n/a | insp |
| 17 | Remaining pose dependence on a torus wall is large (31 splits as built, 155/143 turned) and the PR does not move it | UNI-B | not raised (A's S9 names the world divisor residue, no measurement) | NOTE | n/a | observation | n/a | exec: same at base and head |
| 18 | Two closed rows still spell the row's old name | UNI-B | not raised | unlabelled ("no action asked") | n/a | doc-or-claim | n/a | insp |
| 19 | `jet_along` is another hand-written copy of every kind's jet closed forms, tied to `Surface::jet` only by the fuzz | BILATERAL | style S2 `likely` ("not disclosed") | style `sure` ("the copy site says so") | disagree on disclosure | code (structure) | insp | insp |
| 20 | The Affine chain rule is spelled three times (`jet_on`, `along_twice_on`, `Presented::jet_along`); copies drift independently | UNI-A | style S1 `sure` | not raised | n/a | code (structure) | insp (`transpose` cited) | n/a |
| 21 | `[Interval; 5]` positional array replaces the named `JetAlong`; readers pick by slice pattern | BILATERAL | style S3 `sure` | style `sure` | none | code (structure) | insp | insp |
| 22 | Five sites each hand-write the framed-or-world fork; the world fallback has no single name (A's S17 class note) | BILATERAL | style S4 `sure` | style `sure` | none | code (structure) | insp | insp |
| 23 | `rates_on` holds the centred form twice (framed branch, world loop) and its doc reconciles the two | BILATERAL | style S5 `sure` | style `likely` | none | code / doc | insp | insp |
| 24 | Whether the framed centred meet is needed at all (dead weight or rotted guard): neither could tell | BILATERAL | style S6 (cannot tell) | style `unsure` | none | code | insp (from #1) | insp (from #1) |
| 25 | `along.rs:27-47` doc gives the shape, not per-kind forms; checkable only with `Surface::jet` open (A adds the spindle apex; B adds "rigid invariant" holds only to rounding) | BILATERAL | style S7 `likely` | style `likely` | none | doc-or-claim | insp | insp |
| 26 | The framed jet is recomputed at every call (twice per `rates_on`, again in curving/cornered/corner); `Cache` does not hold it | BILATERAL | style S8 `likely` | style `likely` | none | code (perf) | insp | insp |
| 27 | `jet_along` takes the cell as `(f64, f64)` where other `Surface` doors take Interval (A adds: two orientation conventions) | BILATERAL | style S14 `unsure` | style `unsure` | none | code (API) | insp | insp |
| 28 | `tied_read`'s doc (2612-2617) still says the rate is read along `f`; numerator framed, divisor world | UNI-A | style S9 `likely` | not raised | n/a | doc-or-claim | insp | n/a |
| 29 | Fuzz slack is an absolute 1e-12: a loss of outward rounding passes | UNI-A | style S12 `unsure` | not raised | n/a | test code | insp | n/a |
| 30 | `JetAlong` is a parallel jet type beside `SurfaceJet` | UNI-A | style S16 `unsure` | not raised | n/a | code (naming/type) | insp | n/a |
| 31 | `JetAlong` is `pub` with five `pub` fields, re-exported, one consumer | UNI-B | not raised | style `unsure` | n/a | code (API) | n/a | insp |
| 32 | A third place dots frame legs with a direction (cover.rs `Arc::harmonic_along`); the rates row's stated fix went through the cover and the PR did not, unsaid | UNI-B | not raised | style `likely`; "not reported" deviation | n/a | code (structure) / claim | n/a | insp |
| 33 | `curving` and `cornered` still compute the world second derivatives and discard them on the framed path | UNI-B | not raised | style `sure` | n/a | code (perf) | n/a | insp |
| 34 | New assertions pin another reading's looseness (along.rs:293-297, clearance.rs:14023-14025): red for nothing when the world jet tightens | UNI-B | not raised | style `likely` | n/a | test code | n/a | insp |
| 35 | `Psi::rate`'s doc (18291-18292) says `rates_on` meets it; no longer so on an analytic chart | UNI-B | not raised | style `likely` | n/a | doc-or-claim | n/a | insp |
| 36 | "The sphere is `major = 0`": closure naming disagrees with `Surface::jet` on whether a sphere is revolved | UNI-B | not raised | style `unsure` | n/a | code (naming) | n/a | insp |
| 37 | The sweep witness row is in the slow set, so per PR it runs only when the diff spells it | UNI-B | not raised | style `sure` | n/a | test-gap | n/a | exec: 57 s red under `world` |
| 38 | Lens row runs 0.190 s (base 0.172 s) against the 0.25 s bar: thin | UNI-B | not raised (A timed 0.18 s, no remark) | unlabelled | n/a | observation | n/a | exec |
| 39 | Tour slowdown is real but smaller than the PR states (+6% summed; lily_sepal about +16%, not +38%); 48 of the bodies walked, verdicts identical | UNI-A | unlabelled (claim 6) | not raised (B: tour NOT DONE, author's numbers unverified) | n/a | observation / claim | exec: one run each side | n/a |
| 40 | Same two `tilted_cap_rows` fail at head and base (pre-existing) | BILATERAL | claim note (6) | claim note (6) | none | observation | exec | exec |
| 41 | Hosted `slow set` job still in progress at review time | UNI-B | not raised | unlabelled | n/a | observation | n/a | exec (check-run list) |

## Counts

41 findings: 17 BILATERAL, 8 UNI-A, 16 UNI-B.

- MAJOR: none on either side.
- MINOR raised by A: #1, #2, #3, #4, #5, #6, #7. Unilateral: #5 (exec), #6 (exec, doc-or-claim), #7 (insp, doc-or-claim).
- MINOR raised by B: #1, #2, #3, #4, #8, #9. Unilateral: #8 (exec). #9 is bilateral with a style-vs-MINOR divergence.

## Rule 6 tally

**A: 0. B: 0.** Neither review raises a MAJOR, so clause (a) admits nothing.

Unilateral MINORs, recorded both directions: A 3 (#5 demonstrated test-gap; #6 demonstrated claim; #7 inspection claim). B 1 (#8 demonstrated test-gap).

## Fair-pair check (6e)

`A.md` ends mid-line at "- **" in its "Executed vs read" section. The claims, findings, style, deviations and rubric sections are complete, so no finding appears lost, but the file as given is truncated at its last bullet. Whether that is a truncated review or a truncated copy cannot be told from the file. It does not change the tally, which is 0 either way.

## Judgement calls

- **#1 / #2 / #24 kept apart.** One mutant result (meet off, nothing red) yields a test gap, false doc sentences, and an open "is it needed" question. A lists the gap and the stale docs in one MINOR line; B lists two MINORs. Merged into one finding, the bilateral count drops by two; no tally effect.
- **#5 / #6 kept apart.** Both rest on A's `onside` mutant. #5 is the row's gap, #6 the filed row's false sentence. B mentions the meridian row and the filed row and finds neither wrong, so both are coded UNI-A with B's contrary reading noted, not BILATERAL.
- **#8 coded UNI-B, not merged with #12.** #12 is "the witnesses do not see wrong values"; #8 is "nothing sees the route reverting at four sites". A's sentence that the witness "pins only that the framed path is taken" is the nearest A comes to #8 and says nothing about the four sites.
- **#9 coded BILATERAL with divergence.** A states the gate defect inside style item S2 at `likely`; B raises it as MINOR-6. Kept apart from #19 (the copy itself).
- **#12 coded BILATERAL.** B never labels it, but its table, its `ends` NOTE and its rubric line state the same fact.
- **#30 / #31 kept apart.** Both question `JetAlong`, for different reasons (parallel to `SurfaceJet`; over-public).
- **#28 / #35 kept apart.** Two different stale docs.
- A's filings MINOR bundles #4, #6 and #7 in one line; coded as three findings at MINOR each.
- Evidence for #2's third sentence, #7, #4: inspection. A's findings line marks its fourth MINOR with no DEMONSTRATED tag; #6 is coded exec because the `onside` run is what falsifies the sentence.

## Factual disagreements between A and B

- **Is the copy disclosed (#19)?** A: the third copy "is not disclosed". B: "the copy site says so".
- **Did the sweep miss a world rate read (#15)?** A: none found. B: two dots at inj.rs:2653-2654, unlisted in the row.
- **Retitled rows (#7).** A: the rates row's title overclaims. B: both retitled rows match the code.
- **Filed row body (#6).** A: one sentence false, question answerable. B: "says what was measured and no more".
- **Closed row (#16).** A: OK. B: one sentence is an unchecked causal story.
- **Mutant kill counts differ**, on different row sets (A: topo `injective::` `clearance::`, 837 rows; B: topo+sweep fast sets) and possibly different mutant bodies:
  - leg sign: A 12 topo; B 14 (11 topo, 3 sweep).
  - cos/sin: A 14 topo (cos and sin swapped); B 7 (p and q swapped in R).
  - transpose: A 21; B 40.
  - spline zero: A geom + 6 topo; B geom + 10.
  - `ends` 1 and cross-term 3 agree.
- **Slow rows under the leg mutant.** A: `a_cone_cut_through_its_axis…` and `a_quarter_balls_lens_caps…` go red. B: the author's two body rows stay green. Different rows; not a contradiction.
- **Crossing probes.** A: ball and torus crossings are refused (Uncertified or Budget), never convicted. B: its sphere and torus bodies read `Crossed` at the larger tips. Different bodies; both report no `Holds` on a crossing.
- **Fast-set totals at base.** A 9228 of 9230; B 9229 of 9231. Same two reds.
- **Coverage, not disagreement.** A ran the tour (cut at 48 bodies) and did not re-run the author's tipped row; B re-ran the tipped row and did not run the tour.
