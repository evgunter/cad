# Blind coding of reviews A and B, PR 9669 at head b1804a8b4e (rule 6)

Sources read: `rules-5-6.md`, `A.md`, `B.md`, `format-example.md` only. Both verdicts: APPROVE-WITH-FIXES. A labels no MAJOR; B labels one (M1) and says to fix it before merge. Rubrics are identical (3 / 2 / 3).

Columns: **Side** = BILATERAL / UNI-A / UNI-B. **Sev** = as each report labels it. **Demo** = exec (demonstrated by execution) or insp (inspection only).

## Findings

| # | Finding | Side | A sev | B sev | Divergence | Class | A demo | B demo |
|---|---------|------|-------|-------|------------|-------|--------|--------|
| 1 | The PR's pins do not pin the reading: the soundness rows carry 5% slack and compare against no true distance; no asserting row reads a rest, `Split` or `NoRest`; `head_level`'s +ε is read from `head_level` itself. Semantic mutants survive every PR row | BILATERAL | MINOR ×3 (MINOR-1, -2, -3); claim 7 "partly falsified" | MAJOR (M1); claim 7 "falsified" | MINOR ×3 vs MAJOR | test-gap | exec: `carrier`, `reach_half`, `level_band`, `touch_rest`, `near_norest` survive; own exact probe red on the first two | exec: `carrier`, `reach_half`, `level_band`, `norest_always`, `norest_near`, `rest_on_touch`, `foot_unclamped`, `convex_any` survive; own oracle red on five |
| 2 | The near_run row's comment says it builds "an edge with both ends on what they share" and does not; closed edges and seams are not built either | BILATERAL | MINOR (MINOR-4) | MINOR (m3) | none (B adds: no real body has a both-ended rest, 0 of 1,452) | test-gap / doc | exec: own row builds the three cases, passes | exec: own probe builds four cases, passes |
| 3 | `STALL_CUTS = 256` has no measurement and no guard; its doc argues from prose | BILATERAL | style (`likely`), and a clause of MINOR-5 | MINOR (m2) | style vs MINOR | test-gap | insp (A's `stall1` mutant is red on two rows; no surviving value shown) | exec: n=32 all green, slit ring 12.3 s against 19.0 s |
| 4 | The stall's "idle" would cut off a frontier of more than 256 pairs tied at the least low while it is being worked through | BILATERAL | MINOR (MINOR-5); claim 5 "idle partly falsified" | claim note (5); "could not falsify" | MINOR vs claim note | code | insp (not observed in any row run) | insp (none found) |
| 5 | The wired stall's `BandGap` refuses with text false for its pair: `ask` runs only on faces that share something, and both renderers say "share nothing"; the field doc's "least distance" is one part's distance | UNI-B | not raised | MINOR (m1) | n/a | contract-API | n/a | insp |
| 6 | The stall stop does not stop the pyramid rests that end at RUN_CUTS; the unit item reads as if that owed case were done | BILATERAL | MINOR (MINOR-6) | MINOR (m4, part) | none | doc-or-claim | exec: measurement, 4 `Undecided Cuts` | exec: measurement, 4 + 4 |
| 7 | The P1 item's line cites are off (`ask` 1774 → 1821, `distance_to_face` 640 → 631) | BILATERAL | MINOR (MINOR-7) | MINOR (m4, part) | none | doc-or-claim | insp | insp |
| 8 | The body says the no-stall mutant "misses its time bar"; it fails its assertion | BILATERAL | NOTE | MINOR (m4, part) | NOTE vs MINOR | doc-or-claim | exec: red by assertion in 12.8 s | exec: red by assertion in 10.5 s |
| 9 | Blockers 2 and 3 have no work row of their own; they live in the unit item's section | UNI-B | not raised (A: "three blockers filed or noted", no finding) | MINOR (m4, part) | n/a | doc-or-claim | n/a | insp |
| 10 | `.config/nextest.toml:39-49` still says 29.8 s for the slit ring | BILATERAL | NOTE | style (`sure`) | NOTE vs style | doc-or-claim | insp | insp |
| 11 | The body's "Removed: the corner-sector prototype" is not in the net diff | UNI-A | NOTE | not raised | n/a | doc-or-claim | insp | n/a |
| 12 | `head_level` is `escalate()+zero()` in round-to-nearest f64, up to half an ulp over | UNI-A | NOTE ("negligible") | not raised | n/a | code | insp | n/a |
| 13 | `a_slit_ring_reads_its_slit_by_one_bracket_per_pair` runs 0.24 s against the 0.25 bar | UNI-A | NOTE | not raised (B timed the same row at 0.155 s, no finding) | n/a | observation | exec: timed | n/a |
| 14 | The dispatch's DESIGN quote is superseded; it survives in the PR body, fork log and work files | UNI-B | not raised | NOTE (N1) | n/a | doc-or-claim | n/a | insp |
| 15 | `foot_on` clamps to the middles of the span's end enclosures, so a foot can lie past a member's true end by half an enclosure's width | UNI-B | not raised | NOTE (N2, `unsure`) | n/a | code | n/a | insp |
| 16 | `split` drops `Within.stop`: a head ended by the budget hands over a rest that refuses as InBand, a gap named where a budget was the cause | UNI-B | not raised as a finding (A's claim 4 describes the same behaviour as held, conservative) | NOTE (N3, `likely`) | n/a | code / contract | n/a | insp |
| 17 | `part_distance.rs` module doc still says "the two asks" and the old stop; names no head, rest or stall | BILATERAL | style | style | none | doc-or-claim | insp | insp |
| 18 | Measurement kit woven into production: thread-local override in `head_level`, a `cfg(test)` field on `Pair`, `ask_times` / a tally call in the hot loop, the `probe` module | BILATERAL | style (two bullets) | style | none | code (structure) | insp | insp |
| 19 | "Designer A's sign check": a lane's name in code | BILATERAL | style | style | none | doc-or-claim | insp | insp |
| 20 | `rest_census` / `RestLine` are `pub` test-support API with no consumer outside topo; `RestRead` carries measurement fields; reads as scaffolding | BILATERAL | style | style | none | code (structure) | insp | insp |
| 21 | The same `cfg_attr(expect(dead_code))` block repeated 8–9 times (B adds: "a follow-up" names no item) | BILATERAL | style (`unsure`) | style (`likely`) | none | code (structure) | insp | insp |
| 22 | `rest_rows/neck.rs:41-150` is a near-verbatim, undisclosed copy of `polyhedron_by_euler_ops::topology`; a third copy in `near_run_bodies` | UNI-A | style (`sure`) | not raised | n/a | test code | insp (diffed) | n/a |
| 23 | `piece_within` asks the costly `station_near` before the cheap vertex/edge arms | UNI-A | style (`unsure`) | not raised | n/a | code | insp | n/a |
| 24 | `within_band_from` / `split` docs do not say every convex set must be of the trimmed face, the property the `carrier` mutant broke | UNI-A | style (`likely`) | not raised | n/a | doc-or-claim | insp | n/a |
| 25 | `within_band_from`'s doc omits the plane cell decided Inside, and does not say the straight-edge set is the segment between the feet | UNI-B | not raised (A says the doc "names each set") | style (`sure`) | n/a | doc-or-claim | n/a | insp |
| 26 | A hand-rolled stall beside `Descent`, the declared one home of the stop rule; its census of loops is not updated; it differs from the twin it names | UNI-B | not raised | style (`sure`) | n/a | code (structure) | n/a | insp |
| 27 | `ask`'s doc lists what it can return and omits `BandGap` | UNI-B | not raised | style (`sure`) | n/a | doc-or-claim | n/a | insp |
| 28 | "// bounds: quadrature …" on two measurement functions reads as a pasted justification | UNI-B | not raised | style (`unsure`) | n/a | doc-or-claim | n/a | insp |
| 29 | Two ignored measurement rows over the same bodies, with `report` / `report_f64` / `door_secs` near copies | UNI-B | not raised | style (`likely`) | n/a | test code | n/a | insp |
| 30 | `rest_rows/rows.rs:243` "proposed two levels": status scaffolding after ratification | UNI-B | not raised | style (`sure`) | n/a | doc-or-claim | n/a | insp |
| 31 | `time_the_part_asks` times part asks, not rests, and four items went `pub(crate)` for it | UNI-B | not raised | style (`likely`) | n/a | test code | n/a | insp |
| 32 | A fourth `foot_on` in the workspace, an eight-step Gauss–Newton with bare constants | UNI-B | not raised | style (`unsure`) | n/a | code (structure) | n/a | insp |
| 33 | `share_nothing_rows.rs:283-284`: the new arm accepts any `BandGap` with `lo <= k`, zero included, where the arm beside it asks `zero < lo` | UNI-B | not raised | style (`likely`) | n/a | test code | n/a | insp |
| 34 | Module doc's "a station of a cell not decided inside is never taken as on the face" against `place`'s undecided arm (not in this diff) | UNI-B | not raised | style (`unsure`) | n/a | doc-or-claim | n/a | insp |

## Grouping notes

- **Row 1 is the split-versus-lumped finding.** B reports one MAJOR (M1, "the pins can pass nearly empty"); A reports three MINORs (soundness rows cannot see unsoundness; Split/NoRest and the rest asserted by no row; `head_level`'s +ε unpinned). I coded them as one finding under rule 6(c), because all of it traces to one defect: the PR's asserting rows do not constrain the reading they claim to pin. The evidence overlaps almost mutant for mutant: both reviews show `carrier`, `reach_half` and `level_band` surviving, both show a touch-rest and a near-NoRest mutant surviving, both cite the 1.05× slack, and both note that only the ignored measurements read rests.
- Folded into row 1 from B only: the `foot_unclamped`, `convex_any` and `norest_always` survivors; the neck row running "in band" and "clear" through identical assertions; and m4's first bullet (the body's "Rows: head and rest on the cube, the pyramid, the neck and the tongue"), which B itself points at M1.
- Row 2 folds B's style bullet on `near_run.rs:354-355` into m3.
- Row 3 folds A's style bullet on `STALL_CUTS`' doc with the last sentence of A's MINOR-5 ("the constant has no measurement or guard"). The rest of MINOR-5 is row 4.
- B's m4 is five separate claims, so it is split across row 1 (folded), rows 6, 7, 8 and 9.
- Row 18 merges A's two instrumentation bullets with B's one.
- Not coded as findings: each reviewer's own list of what it did not run or build, the slit ring's differing wall-clock readings, and A's cost remark on the `level_band` mutant.

## Tally (rule 6)

**Tally: 0 (A-only 0, B-only 0).**

- (a) Unilateral and MAJOR: no finding qualifies. The only MAJOR in either report is B's M1, and it is BILATERAL: A raised the same defect as MINOR-1, -2 and -3. Rule 6 counts a finding as bilateral when both raised it "at any severity", so the divergence is recorded and the finding stays out.
- (b), (c), (d) on M1, for the record: it is a test-gap, it dedups to one defect, and both sides demonstrated it by execution (surviving mutants, and each side's own probe red on them). Only (a) keeps it out.
- The two unilateral MINORs (rows 5 and 9, both B's) are below MAJOR. Row 5 is also by inspection only, and row 9 is doc-only.
- (e) Fair pair: neither report shows an interruption or truncation. Both end with a full executed-against-read section and a wall clock (A about 55 min, B about 65 min), and both declare the same kind of unrun work (sweep, the tongue far-corner rows, hosted CI). Item 4 is not in the rules file I was given, so I could not check the pair against it. With a tally of 0 the check changes nothing here.

## Close calls

- **Row 1, whether B's extra survivors make a unilateral remainder.** `foot_unclamped` (heads 1.17× and 1.67e6× the level by B's oracle) is a part of the reading A never mutated. I kept it in row 1: it is another instance of "head soundness rows cannot see unsoundness", A's MINOR-1 in substance. Coded separately it would be a UNI-B piece of a MAJOR, test-gap, executed, and would count 1 for B. That reading splits one defect by mutant, which 6(c) forbids.
- **Row 3, bilateral or UNI-B.** A's mention is a style bullet plus one clause, and A shows no surviving constant; B measured one. I coded it bilateral because A names the same lack ("no measurement, guard or register"). MINOR either way, so no effect on the tally.
- **Row 4.** B states the same plateau hazard inside claim 5 without labelling it a finding and concludes "could not falsify"; A labels it MINOR and calls the claim partly falsified. Same substance, different labels.
- **Row 16.** A's claim 4 describes the identical behaviour (a head that stops early leaves a rest that refuses "InBand or Budget") and counts it as conservative. B makes it a finding about the refusal naming the wrong cause. Coded UNI-B because A raised no defect.
- **Rows 24 and 25.** Both are about `within_band_from`'s doc, but they name different omissions and partly disagree: A says the doc names each set, B says it omits the plane cell. Coded as two unilateral style findings.
- **Row 13.** B timed the same row at 0.155 s; A's 0.24 s is the only reading near the bar. Coded UNI-A as an observation.

## Summary counts

- Findings coded: 34. BILATERAL 13, UNI-A 6, UNI-B 15.
- Bilateral severity: 8 with no divergence, 5 divergent (row 1 MINOR ×3 vs MAJOR; row 3 style vs MINOR; row 4 MINOR vs claim note; row 8 NOTE vs MINOR; row 10 NOTE vs style).
- MAJOR: A 0, B 1 (bilateral). Unilateral MAJOR: 0 each way.
- Unilateral MINOR: A 0, B 2 (rows 5, 9).
- Unilateral NOTE: A 3 (rows 11, 12, 13), B 3 (rows 14, 15, 16).
- Unilateral style: A 3 (rows 22, 23, 24), B 10 (rows 25–34).
- Tally under rule 6: 0.
