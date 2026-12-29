# Blind coding of reviews A and B

Read: `instrument.md`, `A.md`, `B.md`, and nothing else. "Style" is a point raised only in a review's Style section, with no severity of its own. DEM = demonstrated by execution, INSP = by inspection, as the review itself reports it.

## 1. Findings

| # | Defect | A: severity, place | B: severity, place | Coding | Class | A / B evidence |
|---|---|---|---|---|---|---|
| 1 | `pick_of` (`eval/wire.rs:4999`) hands on a picked assembly's carry without the outer instance's marks, so the next operation spells names without them: silent carry-over to the other copy, or unselectable names. Includes the missing row for it, the marks being held in several places, and B's split and product-pick symptoms | MAJOR, M1; also MINOR 7 (last sentence), Ratings | MAJOR, MAJOR 1; also Ratings, Deviations, Style Q7 (`Pieces::marks`) | BILATERAL, same severity | code | DEM / DEM (B's `gather_pick`, `product.rs:1691`: INSP) |
| 2 | An intersect over a copy of an assembled part has no instance mark: silent carry-over between copies. On the merge base too. Includes the PR body overstating it, the tracker row not saying it is silent, and P2 looking low (both); the `persist::save` refusal (A only); README N1 lacking a *Not yet* (B only) | MINOR, MINOR 1 | MAJOR (stated as not blocking), MAJOR 2 | BILATERAL, **severities differ** | code | DEM / DEM |
| 3 | An old bare name often gets the wrong reason and no offer (part in a part, past a `⊔` or union, split pieces, a pick out of a placed `⊔`); the PR states the new refusal without that limit. Includes A's "asked in two ways" (`select.rs:1137`, `resolve/mod.rs:364`), which A ties to this | MINOR, MINOR 4; Style Q1 | MINOR, MINOR 5 | BILATERAL, same severity | contract-API | DEM / DEM |
| 4 | A mutant of `Pieces::spelled` that drops the holder's marks survives: no row covers a whole copy of such an assembled part | MINOR, MINOR 7 | MINOR, MINOR 6 first bullet | BILATERAL, same severity (see 4.2) | test-gap | DEM / DEM |
| 5 | The `OfPart` doc "Copied by the node that marks it" is left from the old `Copy` | Style Q4, sure | Style Q5, unsure | BILATERAL, confidence differs | doc | INSP / INSP |
| 6 | `.expect("a pattern that can match here")` pasted about 50 times | Style Q7, likely | Style Q7, unsure | BILATERAL, confidence differs | contract-API | INSP / INSP |
| 7 | `SiteSpeaker` keeps a place that nothing reads (scheduled) | Style Q6, sure | Style Q2, unsure | BILATERAL, confidence differs | code | INSP / INSP |
| 8 | A pattern without the mark can answer in part, in silence (`names/select.rs:1137`): 4 names became 2 at a `⊔` or union; a split half went from 1 to 0 | MINOR, MINOR 2 | not raised (B's claim 7 says "Holds") | UNILATERAL A | contract-API | DEM / - |
| 9 | The host's own rim, after a placement is re-pointed, is refused for the wrong reason and another entity is offered (`resolve/mod.rs:364`) | MINOR, MINOR 3 | not raised (see 4.3) | UNILATERAL A | code | DEM / - |
| 10 | `split` now accepts names that derive from both sides, and the PR does not say so; stale texts at `refactor.rs:150-152`, `:1298` and in the refusal | MINOR, MINOR 5 | not raised | UNILATERAL A | claim | DEM / - |
| 11 | A recorded crossing has an unstated cost: splitting the new instance out alone now refuses (`PartNameReachesRemainder`) | MINOR, MINOR 6 | not raised | UNILATERAL A | claim (see 4.6) | DEM / - |
| 12 | Mutant survives: `split`'s `base` taking the whole path (A: may be equivalent) | no severity, claim 11 | not raised | UNILATERAL A | test-gap | DEM that it survives, not that it is a defect / - |
| 13 | An inline of a copy of an assembled part under a cut loses what the cut made (23 of 763) | NOTE, first | not raised | UNILATERAL A (see 4.1) | code | DEM / - |
| 14 | Edge tie at a union (`MemberEdgeTied`) at two seeds; on the merge base too | NOTE, second | not raised | UNILATERAL A | code | DEM / - |
| 15 | The hosted "gate ok" on the commit is no run: every job was skipped | NOTE, third | not raised | UNILATERAL A | claim | INSP / - |
| 16 | DESIGN has no `[versioning]` clause tag | NOTE, fourth | not raised (B cites the same bullet, not the missing tag) | UNILATERAL A | doc | INSP / - |
| 17 | `PlacedPart` is public but its methods are not, so callers compose `OfPart` by hand | Style Q7, sure | not raised | UNILATERAL A | contract-API | INSP / - |
| 18 | Stale comment, `emit_union.rs:181` (who put the mark on) | Style Q4, sure | not raised | UNILATERAL A | doc | INSP / - |
| 19 | Dangling comment, `emit_union.rs:285` ("As in [`member_view`]") | Style Q4, sure | not raised | UNILATERAL A | doc | INSP / - |
| 20 | Stale comment, `emit.rs` `name_copy` ("keeps every name of its source") | Style Q4, sure | not raised at this place (see 4.4) | UNILATERAL A | doc | INSP / - |
| 21 | `through_part` / `entered(.., by_holder: bool)`: the flag is the whole rule and reads as an option | Style Q7, unsure | not raised | UNILATERAL A | code | INSP / - |
| 22 | Three successive cuts through a whole copy of an assembled part panic the evaluator (`product.rs:2288`, `unreachable!`); at two cuts, 8 names tie. On main too | not raised (A's claim 2 says "Held") | MINOR, MINOR 3 | UNILATERAL B (see 4.1) | code | - / DEM |
| 23 | Inline of a **named** source over a pick still refuses as a kernel defect (`refactor.rs:5604`); same on main | not raised (A: refused inline of a pick "is fixed") | MINOR, MINOR 4a; Deviations | UNILATERAL B | code | - / DEM |
| 24 | Inline where the instance is moved by a `Place` and then picked from refuses as a kernel defect; same on main | not raised | MINOR, MINOR 4b | UNILATERAL B | code | - / DEM |
| 25 | Inline of a pick two parts deep succeeds and gives a broken document: `host_path` (`refactor.rs:5344`) maps deeper steps through the wrong part's ids. Includes the same inference in `split`'s `part_path` | not raised | MINOR, MINOR 4c; Style Q1 | UNILATERAL B | code | - / DEM (`part_path`: INSP) |
| 26 | Mutant survives: `embedded` walking on into the part's ids (`resolve/mod.rs:3276`) | not raised (a "walk that does not stop" mutant written, not run) | MINOR, MINOR 6 second bullet | UNILATERAL B | test-gap | - / DEM |
| 27 | A mate on an unmarked face says "refers to a node that is not live", not what is missing | not raised | NOTE 7 | UNILATERAL B | contract-API | - / DEM |
| 28 | `Union` over a copy, then a split of the copy, refuses `NameStraddlesCut`; not compared with main | not raised | NOTE 8 | UNILATERAL B | code | - / DEM |
| 29 | `recarried` / `recarried_by`: leftover of a dropped parameter | not raised | Style Q1, sure | UNILATERAL B | code | - / INSP |
| 30 | Stale comment, `tests/edit_instance_crossing_names.rs:79` ("verbatim"), and the reason its rows give | not raised (see 4.4) | Style Q4, sure | UNILATERAL B | doc | - / INSP |
| 31 | Stale doc of `in_part`, `tests/fixture/resolver.rs` | not raised (see 4.4) | Style Q4, likely | UNILATERAL B | doc | - / INSP |
| 32 | Stale doc of `body_went`, `edit.rs` | not raised (see 4.4) | Style Q4, likely | UNILATERAL B | doc | - / INSP |
| 33 | Unwrapped comment line in `refactor.rs` | not raised | Style Q2, sure, trivial | UNILATERAL B | doc | - / INSP |

Not coded as findings: test rows red on the merge base too, lists of what was not run, and B's correction to the brief about tool walls.

## 2. Totals

33 distinct findings.

| | Total | MAJOR | MINOR | NOTE | Style | No severity |
|---|---|---|---|---|---|---|
| BILATERAL | 7 | 1 by both, 1 by B only (A: MINOR) | 2 | 0 | 3 | 0 |
| UNILATERAL A | 14 | 0 | 4 (8-11) | 4 (13-16) | 5 (17-21) | 1 (12) |
| UNILATERAL B | 12 | 0 | 5 (22-26) | 2 (27, 28) | 5 (29-33) | 0 |

The one divergence in severity is row 2: A MINOR, B MAJOR. Rows 5 to 7 differ only in stated confidence.

## 3. Tally candidates

**None.** The two findings raised as MAJOR are both bilateral, and no unilateral finding was raised above MINOR.

| Nearest | (a) unilateral and MAJOR | (b) class | (c) dedup | (d) demonstrated | (e) fair pair |
|---|---|---|---|---|---|
| Row 2, the intersect | **No**: MAJOR in B, but A raised it as MINOR 1, so bilateral | Yes, code | Yes, counted once | Yes, by both | See 4.5 |
| Row 22, the panic | **No**: unilateral B, but MINOR | Yes, code | Open, see 4.1 | Yes | See 4.5 |
| Row 25, the deep inline | **No**: unilateral B, but MINOR | Yes, code | Yes | Yes | See 4.5 |
| Row 8, the partial answer | **No**: unilateral A, but MINOR | Yes, contract-API | Yes | Yes | See 4.5 |

Row 1 is MAJOR in both, so it fails (a) as bilateral.

## 4. Not decided from the three files

None of these changes the tally result.

1. **Are rows 2, 13 and 22 one defect?** B says the panic has the "same cause as the row above", which reads as the `work/refs/a-boolean-over-a-copy-...` item; A says that item covers row 13. *One:* all three merge into row 2, bilateral, giving 7 bilateral, 13 A, 11 B. *Separate (coded):* the symptoms and places differ, and neither reviewer mentions the other's symptom. In the same way, A's `persist::save` refusal is coded inside row 2, but A also saw it at a cut (8 edges), so it could be a further unilateral A finding (part of a MINOR).
2. **Is row 4 one gap?** *One (coded):* both mutate `Pieces::spelled` to lose the holder's marks. *Two:* B's mutant is only the case where `by` is `None` (a part whose product is a cut `⊔`), while A describes a cut of a whole copy; then it is one unilateral MINOR test-gap each way.
3. **Are rows 3 and 9 one defect?** Both concern the refusal at `resolve/mod.rs:364`. *Separate (coded):* row 3 is an old bare name that gets too little help; row 9 is a host-owned name wrongly said to be a copy's. *One:* row 9 merges into row 3, giving 13 unilateral A.
4. **Are rows 20 and 30 to 32 one finding?** All are texts saying that a copy keeps its source's names. *Separate (coded):* the places do not overlap. *One:* a single stale-text class, bilateral, giving 8 bilateral, 13 A, 9 B.
5. **Condition (e).** Both reviews are complete in form, with a verdict, all 12 claims, ratings and a list of what was run. Both also report two sittings (26 and 29 December) without saying why, and A stopped its slow rows at 536 of 2,216. *Fair:* a pause that lost nothing. *Not fair:* an interruption in the sense of (e). The files do not say, and "item 4" is not in the extract, so I could not check it.
6. **Class of row 11.** *Claim (coded):* A's complaint is that the cost "is not stated". *Code:* a split that the merge base accepts now refuses.
