# PR 8457 — blind correspondence coding (protocol rules 5–7)

Inputs read: `docs/DUAL-REVIEW-PROTOCOL.md` rules 5, 6, 7 only; `A.md`; `B.md`.
Nothing else was opened (no code, no git history, no tracker, no other file
in this directory). Attribution is stripped; no authorship is inferred. Both
reports name the same head (`653fe28eb3`) and merge base (`6de718b296`).

Granularity: one row per underlying defect (rule 6c). Where one report
splits what the other joins, the sub-points are named in the row and counted
once. Severity is the report's own. Evidence is the report's own label:
**DEM** = "DEMONSTRATED", **INSP** = "BY-INSPECTION", **unl.** = no evidence
label in the report (a confidence word alone is not an evidence label).
Class uses rule 6(b)'s names: code / test-gap / contract-API, or doc/claim-only.

## 1. Deduplicated findings

| # | Finding (one line) | In A | In B | Coding | Class | Evidence A | Evidence B |
|---|---|---|---|---|---|---|---|
| D1 | The gate `reader-door-catches.{sh,counts}` is a checked-in table that copies the tree, the form `scripts/gates/README.md`'s census rule retires; not disclosed as a deviation | M-1 MAJOR; Deviations "Silent" | M3 MAJOR; Deviations "Silent" | BILATERAL, same severity | code (gate tooling against the gate contract) | DEM (one removal reds the gate) | INSP + DEM (one count changed: red) |
| D2 | The `checking` scope was removed from around the rays and the volume, so an attempt's decisions carry the caller's role and the sym revalue recorder sees it; undisclosed. A: stale `Role::Check` / `answered` docs, "no decision moves". B: two slow-set `revalue_corpus` rows red on head and green on base; body's "Reds: none" wrong; the deleted `SIDE` paragraph (Style Q4) | m-3 MINOR; Deviations "Silent" | M1 MAJOR; Style Q4; Deviations "Silent" | BILATERAL on the underlying change, **severity divergence MINOR / MAJOR**. The red rows are stated by B only (see §4, T2) | A states it as doc + deviation; B states it as code (red rows) | INSP | DEM (red rows, measured pair; cause "likely", fix not run) |
| D3 | The editor acceptance row `a_tilted_cut_certifies_whole_over_its_box` cannot fail for the unit's subject (green under M1, M5, OWN_C; no leaf leaves attempt 0); no PR topo row pins the record on a reroute; body account and module doc claim otherwise | not raised as a finding. A's NOTE "M1 separation" records the tilted rows green under M1 at `11930ab50f` as a separation result; n-2 reports the rows pass | M2 MAJOR | UNILATERAL-B (adjacent A material: D4, D23, the separation NOTE — see §4, T1) | test-gap (with a doc component) | — | DEM (surviving mutants, door watch, own row red under them) |
| D4 | `members_of_every_certified_leaf_build_the_witness_part` has no rerouted leaf / is green under every mutant; the spec's editor-level member-rebuild row is not delivered and not scheduled | m-7 MINOR; Deviations ("owes a schedule") | Style Q3; Deviations ("fair") | BILATERAL, severity divergence MINOR / style | test-gap | INSP (likely) | unl. (states a mutant result) |
| D5 | The census scanner misses ordinary spellings its "cannot see" list does not name (`if let Err`, `.map`/`.map_err` before the catch, …); live uncounted sites exist, none a hidden catch | m-1 MINOR | m3 MINOR | BILATERAL, same severity | code (gate tooling) | DEM (5 plants, 1 control) | DEM (18 plants, 10 missed) |
| D6 | PR body says `cast (4)`; the register holds 6 | m-2 MINOR | n8 NOTE | BILATERAL, severity divergence MINOR / NOTE | claim-only | INSP | unl. |
| D7 | `read_in_turn`'s signature admits carriers out of an attempt (`R`, `F`, captures + the lazy iterator, which the side reader's volume filter uses); the doc asserts otherwise / has no sentence for it | m-4 MINOR; S5 (`pair_kept`) | "Claims" item 11 (no severity); Style Q7 (unsure) | BILATERAL, severity divergence MINOR / unsevered | contract-API | INSP (likely) | unl. |
| D8 | "The reader refuses, the same at every member" / `Unanswered::Unread`'s doc is false for `Unsettled` endings | m-5 MINOR | Style Q5 (likely) | BILATERAL, severity divergence MINOR / style | doc-only | INSP | unl. |
| D9 | Two door paths have no row: `par_map` carrying the attempt count, and the fault path's escalations (each pushed rows) | m-6 MINOR | m2 MINOR | BILATERAL, same severity | test-gap | DEM (mutants MA, MD survive) | DEM (mutants OWN_D, OWN_E survive) |
| D10 | `read_in_turn`: an attempt that caught a reading wholly in band and ended `Unsettled` comes out terminal, against the doc's "none was Unsettled" | — (S7 concerns a redundant conjunct in the same expression, not this) | m1 MINOR | UNILATERAL-B | contract-API (B: "doc or code should move") | — | DEM (row red on the head) |
| D11 | Ruling (B) leaves the answering attempt's escalations on the node, against ratified E6's sentence, with E6 unedited; "reads as Ev's call" | no finding; Deviations lists it as "an improvement" | m4 MINOR | UNILATERAL-B as a defect (A mentions the deviation and judges it favourably: evaluative divergence, §5) | contract (design doc); adjudicator to say whether this is doc/claim-only | — | INSP (likely), with a measured cost (M6) |
| D12 | A `check_unlogged` nested in a `choose`/`unlogged` scope inside an attempt forwards into that scope and is dropped: undocumented | n-5 NOTE | — | UNILATERAL-A | doc-only | INSP | — |
| D13 | The forwarding is unexercised outside geom-core (author mutant M3 green on every topo and editor row) | — | n6 NOTE | UNILATERAL-B | test-gap | — | note is labelled INSP; this clause reports an executed mutant |
| D14 | PR body's territory lists `solid_contain.rs` and `shell_role_reader.rs`; neither is in the diff | — | n8 NOTE | UNILATERAL-B | claim-only | — | unl. |
| D15 | Dispatch claim wrong: nothing in `turned_inside` was converted | — | n8 NOTE | UNILATERAL-B | claim-only | — | unl. |
| D16 | The door's doc has no sentence for: `name` equal to a funnel predicate's name; an empty `attempts`; an `Undecided` not minted by the funnel | — | "Claims" item 11 (no severity) | UNILATERAL-B | doc-only | — | unl. |
| D17 | `cast_aims` (test-support) is a second copy of the reader's attempt loop | S1 (sure) | Style Q1 (likely) | BILATERAL (style) | code (structure) | unl. | unl. |
| D18 | `door_watch` restates `margin_watch`'s plumbing; `par_map` carries both by hand | S2 (likely) | — | UNILATERAL-A (style) | code (structure) | unl. | — |
| D19 | `VolumeRefusal` hand mappings: a trait on anonymous shapes, plus test impls on `&str` and `()` | S3 (likely) | Style Q7 (likely) | BILATERAL (style) | code (structure) | unl. | unl. |
| D20 | `check_unlogged` re-spells `unlogged`'s body | S4 (sure) | Style Q1 (sure) | BILATERAL (style) | code (structure) | unl. | unl. |
| D21 | Stray empty `///` at the end of `unlogged`'s doc | S4 (sure) | Style Q2 (sure) | BILATERAL (style) | doc-only | unl. | unl. |
| D22 | `side_at_infinity` holds `volume` in a `Cell<Option<_>>` with `unreachable!`s: by convention what a type would hold | S5 (sure); Rubric | Rubric (idiom line) | BILATERAL (style in A; rubric text only in B) | code (structure) | unl. | unl. |
| D23 | Topo row `a_side_read_on_another_aim_is_every_members_side` is guarded only at its fixture's poses and stays green under M1 and M5 | S6 (sure) | row not named (adjacent: D3's "no topo row pins the record on a reroute") | UNILATERAL-A (style) | test-gap | unl. ("measured" for M1) | — |
| D24 | `first.terminal_sliver && terminal`: first conjunct redundant | S7 (likely) | — | UNILATERAL-A (style) | code | unl. | — |
| D25 | "the 277/165 are a lexical count": a measurement with no guard or schedule at the claim site | S8 (sure) | — | UNILATERAL-A (style) | claim-only | unl. | — |
| D26 | The gate's `ladder` lines duplicate `any-climb-pins.counts` key for key | — (A cites the `ladder` count, not the duplication) | Style Q1 (sure); also inside M3 | UNILATERAL-B (style). If folded into D1 under 6(c), totals drop by one | code (gate tooling) | — | unl. |

Sub-points stated by one side inside a bilateral row:
- D1: A — the body's merge section never measures the gate against the rule.
  B — `detached` is the README's clippy `disallowed-methods` case; the
  conversion is not listed in `work/ciw/census-site-marker-conversions.md`;
  the silent deviation is against the unit's "census, pinned at zero" (A
  frames the silent deviation against main's census rule).
- D2: B — the two red rows, the `(2557, 3896)` vs pinned `(2557, 4030)`
  pair, the body's "Reds: none". A — the two stale doc sites in `k_stats.rs`.
- D7: A — the census matches by name and does not see `.into_attempts()`.

### Non-defect items both reports carry (recorded, not counted)

| Item | A | B | Agreement |
|---|---|---|---|
| f64 differential against the merge base: no difference | n-1 DEM (topo ci set, 840 tests, 21,072 reads) | n2 DEM (topo + editor-core incl. slow set, 3,545 tests, 2,229,252 reads) | agree; scope differs |
| M1 separation: the door's rule, not main's rays | NOTE DEM | n1 DEM | agree |
| Tilted cut leaves/splits on head | n-2 DEM (±0.025 4/3, ±0.05 8/7, ±0.1 16/15) | n5, M2 (±0.025 4/3, ±0.1 16/15, ±0.2 25/24) | agree where both measured |
| Volume fallback reached exactly where main's was (claim 8) | n-3 INSP | n4 INSP + n2 | agree; neither built the wrong-sense cavity |
| No caller computes a sign from the reports (claim 2) | n-4 INSP | Claims 2, by reading | agree |
| No silent `unlogged` scope decides a member's answer (claim 5) | n-5 INSP | n6 INSP (likely; "not exhaustive") | agree |
| CI at head: green but `closure tests`, a filed main red | n-6 | n7 | agree (skipped-job lists differ, §5) |
| PR 8455 pocketed cut | n-7 not run | n9 not done | agree |
| Claims 1 and 4 held | — | Claims 1, 4 | B only (a confirmation, not a defect) |

## 2. Counts

| | Total | BILATERAL | A-only | B-only |
|---|---|---|---|---|
| All deduplicated findings | 26 | 13 | 5 | 8 |
| MAJOR tier (highest severity on either side) | 3 | 2 (D1 MAJOR/MAJOR; D2 MINOR/MAJOR) | 0 | 1 (D3) |
| MINOR tier | 8 | 6 (D4–D9) | 0 | 2 (D10, D11) |
| NOTE tier / unsevered | 5 | 0 | 1 (D12) | 4 (D13–D16) |
| Style | 10 | 5 (D17, D19–D22) | 4 (D18, D23–D25) | 1 (D26) |

- MAJORs as each report raised them: A 1 (bilateral); B 3 (D1 bilateral at
  equal severity, D2 bilateral with A at MINOR, D3 unilateral).
- Severity divergences on bilateral rows: D2 (MINOR/MAJOR), D4 (MINOR/style),
  D6 (MINOR/NOTE), D7 (MINOR/unsevered), D8 (MINOR/style).
- Unilateral MINORs (rule 6, recorded both directions): A→ none; B→ D10, D11.
- Sensitive to two coding calls: D2 as unilateral gives MAJORs 1 bilateral,
  2 unilateral-B; D26 folded into D1 gives 25 total, 7 B-only.

## 3. Verdicts and rubrics (rule 5)

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | NOT-MERGEABLE-AS-IS |
| What the verdict rests on, in the report's words | "The door does what it says on every path I could exercise"; M-1 "owed before merge" | "One slow-set row is red on the head and green on the merge base (M1)… Everything else is APPROVE-WITH-FIXES grade" |
| Idiom / structure | 3 | 3 |
| Test quality | 4 | 3 |
| Doc / comment honesty | 3 | 3 |
| MAJOR / MINOR / NOTE raised | 1 / 7 / 7 (+ separation note) | 3 / 4 / 9 |
| Style items | 8 (S1–S8) | 9 |
| Rows pushed | 2 (geom-core) | 8 (7 geom-core, one of them red on the head; 1 topo) |
| Closing line | "Holding for a delta read." | "Holding for a delta read." |

The one-step verdict gap traces to D2: B grades the rest APPROVE-WITH-FIXES.

## 4. Tally candidates (rule 6)

| Cand. | Finding | (a) unilateral + MAJOR | (b) class | (c) dedup | (d) demonstrated by execution | (e) fair pair |
|---|---|---|---|---|---|---|
| T1 | D3 (B M2): editor acceptance row cannot fail for the unit's subject | **meets on this coding** — raised by B as MAJOR; A raises no such finding. Adjudicator point below | meets — test-gap | one defect; its relation to D4 and D23 is the adjudicator point | meets — author mutants M1, M5 and B's OWN_C survive the row on two heads; B's pushed row is red under each; door watch counts measured | to adjudicator |
| T2 | D2 (B M1): two `revalue_corpus` rows red on head, green on base | **fails on this coding** — A m-3 raises the same change, and its effect on the revalue recorder's labels, at MINOR. Adjudicator point below | meets as B states it — code (red rows); A states it doc/deviation only | one defect | meets — red rows on head, green on base, measured `(2557, 3896)` against pinned `(2557, 4030)`. Cause is labelled "likely"; the fix was not run | to adjudicator |
| T3 | D1 (A M-1 / B M3): the gate is a table | fails — BILATERAL at MAJOR | meets — code | once | meets on both sides | — |

No finding is a candidate in the A direction: A's only MAJOR is bilateral.

Points left to the adjudicator:
1. **T2 / D2, clause (a).** Rule 6 has "raised it, at any severity" against
   "never mentioned it at any severity". A names the removed `checking`
   scope, calls it a silent deviation, and says the revalue recorder "now
   labels those decisions Choice", but also says "No decision moves" and
   reports no red row; A did not run the editor-core slow rows. B's finding
   is the red rows. Coded BILATERAL here because both trace to one underlying
   change (6c). If the observable failure is held to be the defect, D2 is
   UNILATERAL-B and meets (a)–(d).
2. **T1 / D3, clauses (a) and (c).** A carries three adjacent items: m-7 (a
   different editor row has no rerouted leaf, by inspection), S6 (a topo row
   survives M1 and M5), and the separation NOTE (the tilted rows stay green
   under M1 at `11930ab50f`, read as a separation result). None states that
   the acceptance row is vacuous for the door's subject. Coded UNILATERAL-B.
   If D3, D4 and D23 are held to be one defect ("the reroute is unpinned
   above geom-core"), it is BILATERAL with divergence MINOR/MAJOR and fails (a).
3. **Clause (e), both candidates.** Rule 6(e) refers to item 4, which this
   coder was told not to read. From the reports alone: both are complete, on
   one head, and neither reports an interruption or truncation. Their executed
   scope differs: A ran geom-core + topo at the ci profile plus the tilted
   editor rows and states the editor-core differential was "not re-run"; B ran
   topo + editor-core with the slow set.
4. **D11's class** (design-contract departure vs doc/claim-only) and whether
   D26 folds into D1. Neither affects the tally.

## 5. Contradictions on facts

Incompatible or apparently incompatible statements about the same fact:

| # | Fact | A says | B says | Note |
|---|---|---|---|---|
| C1 | Are the door's two conditions carried by the types? | m-4: "Condition 2 is held by convention, not by the signature" | Rubric: "its two conditions are in the types" | B's own Claims item 11 lists `R`/`F` carrying a sign, which sits with A |
| C2 | Consequence of the removed check scope | m-3: "No decision moves"; the recorder relabels, test-only; nothing reported red | M1: the pinned pair moves `(2557, 4030)` → `(2557, 3896)`; two rows fail on the head | Mechanism agreed; consequence not. A did not run those rows |
| C3 | Live uncounted sites of blind spellings | m-1: two sites (`props/curved.rs:5739`, `:6821`), "No other shape has a site" | m3: three, adding `topo/src/census/curved.rs:86` (`decide(..).map_err(push).ok()`) | A's sentence may be scoped to the four shapes A planted |
| C4 | `unreachable!`s in the side reader's plumbing | S5: "two `unreachable!`s" | Rubric: "three `unreachable!`" | scope may differ (A: on the `volume` Cell) |
| C5 | Size of the re-take commit `b0ee853142` | M-1: "17 lines"; m-2: "17 of 17" files whose line moved | M3: "13 files" | units may differ (register lines / files) |
| C6 | Register sizes | m-2: `ladder` 56, `detached` 57, `logged` 349 | M3: `ladder` 55 keys, `detached` 48 lines, 123 per-file `logged` counts | probably count sums against line counts; not comparable as written |
| C7 | PR rows red under "abandoned attempt's verdicts kept" | ME: 3 red (one is A's own row, so 2 PR rows) | OWN_C: 1 (geom-core only) | each is the reviewer's own spelling of the mutant |
| C8 | CI jobs skipped by the change filter | interval, demos, python, viewer-app, sym | the same plus "step export" | — |

Checked and consistent: head and merge base; the `cast` register total (6);
tilted-cut counts; M1 red counts (A 7 including its own two rows; B 5 + 2
topo); per-attempt-mint and terminal-if-any counts; CI green apart from the
filed `closure tests` red; the gate reds on a removed catch.

Evaluative divergences (same fact, different judgement; not contradictions):

| Subject | A | B |
|---|---|---|
| Ruling (B) deviation | "an improvement" | conservative, but "owed to Ev" (m4) |
| Rerouted-member row moved to topo | "owes a schedule" (m-7) | "fair", but the editor row's doc was not moved (M2) |
| `face_geos` in `checking` | "matches main's scope… Fine" | "half of what M1 needed" |
| Test quality | 4 | 3 |

Within-report note: B's M3 says it "raised one registered count by 1: red";
B's Executed list says "a lowered count (red)".
