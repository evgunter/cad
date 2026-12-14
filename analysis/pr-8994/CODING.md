# Blind coding, PR 8994: four review rounds, one A/B pair each

## Files read
I read these files and nothing else:
- `CODER-BRIEF.md`
- `round1/brief.md`, `round1/A.md`, `round1/B.md`
- `round2/brief.md`, `round2/union-of-round1.md`, `round2/A.md`, `round2/B.md`
- `round3/brief.md`, `round3/union-of-round2.md`, `round3/A.md`, `round3/B.md`
- `round4/brief.md`, `round4/A.md`, `round4/B.md`

I did not read the repository, git, any log, or any other file.

Abbreviations used below:
- DEM = DEMONSTRATED (shown by running something).
- BY-INSP = BY-INSPECTION (shown by reading code or text only).

---

## Round 1 (head d9d5a7e59f, full review)

Verdicts: A gave APPROVE-WITH-FIXES; B gave NOT-MERGEABLE-AS-IS.

**Bilateral headline.** Both reviewers demonstrated the same defect: whether a contact builds depends on where a circle's chart seam falls, because the foot is looked for only on one support face's rims. A rated it MAJOR; B rated it MINOR.

### Bilateral list

| # | Finding | A | B |
|---|---|---|---|
| 1 | Seam placement decides whether the contact builds (`open/contact.rs:368-399` / `:378-397`) | MAJOR, DEM | MINOR, DEM |
| 2 | `ContactCapRing` passes an area through `Margin::of` (the length door), so it is not levered; fails at small scale | MINOR, DEM | MINOR, DEM |
| 2a | Sub-point of 2: `loop_turn` reads a vertex polygon, not the loop | sub-point, BY-INSP | sub-point, BY-INSP |
| 3 | Two contacts in one request refuse with a misleading or defect class (stale plan made off the source) | MINOR, DEM | MINOR, DEM |
| 4 | Mixed-seam kiss gets no line record from `topo::union` (upstream of this PR) | NOTE, DEM (likely) | NOTE, DEM |
| 5 | Narrowings not scheduled in `work/` | style Q6 | MINOR m4, BY-INSP |
| 6 | Remaining `unreachable!`s are structurally unreachable | NOTE, BY-INSP | claim 5 holds, BY-INSP |
| 7 | Whole-body O(F·H) scans inside loops | style Q8, likely | style S3, likely |
| 8 | `ContactPlan::plan`'s orientation doc is longer than the code it defends | style Q2, likely | style S8, unsure |
| 9 | `pncad-py` tags `Repeated` as `repeated_edge` for a contact | style, likely | style S6, sure |
| — | The ruling (one Link per crescent) is sound | agree | agree |

Severity divergence: item 1 is MAJOR for A and MINOR for B. Item 5 is style for A and MINOR for B.

### Unilateral A

| Finding | Severity | Tag | Class |
|---|---|---|---|
| m3: unequal-length or z-offset tubes refuse `Ends`; the filed issue under-describes this | MINOR | DEM (behaviour); the finding itself is a tracker/doc point | doc/tracker |
| n2: the `FaceClearance` margin of about −1.2e-8 looks fixed, not measured | NOTE, unsure | BY-INSP of output | code? |
| Sub-point of 2: the `CONTACT_UNBUILT_RECOURSE` advice is wrong for an in-band reading | sub-point | BY-INSP | contract |
| Q1: battery copies (`resolve_link` restated, `Chain::minted`, the `radius_headroom` loop) | style | BY-INSP | — |
| Q7: `chunks(2)` pairing should be `[ContactLink;2]`; `crescent: u8` | style | BY-INSP | — |
| Q3: the rod-on-plate seam pin's premise excludes the failing seam; the block test accepts two refusals | style | BY-INSP | test gap |
| Q5: the step-6 doc says "across its own seam", but the code merges transitively | style, likely | BY-INSP | doc |

### Unilateral B

| Finding | Severity | Tag | Class |
|---|---|---|---|
| **M1: a contact fillet consumes another contact's record on a shared plane support** (`rest_of` / `fates`, `open/contact.rs:836,857,923`). Order-dependent; passes every finish gate. | **MAJOR** | **DEM** (red p15) | code |
| Sub-point of 2: `source_turn == Zero` with one face Zero picks a cap | sub-point | BY-INSP | code |
| n2: `touch_line` does not check parallel axes; `end_point` divides by an undecided value | NOTE, likely | BY-INSP | code |
| n3: defect conditions are mapped to user-geometry refusals (`Line`, `Ends`) | NOTE, likely | BY-INSP | contract |
| S1: the consumption pin is monotone the wrong way (over-consumption passes) | style, sure | BY-INSP | test gap |
| S2: local copies `faces_of` and `loop_of` | style | BY-INSP | — |
| S4: three carriers of (meet, crescent) | style | BY-INSP | — |
| S5: a contact refusal names a face | style | BY-INSP | contract |
| S6: stale test doc (`at` parameter); `Caps` "square" | style | BY-INSP | doc |
| S7: `edge_key() -> Option` used as the site kind | style | BY-INSP | — |
| S9: the two seam forms are never compared to each other | style | BY-INSP | test gap |

### Contradictions
- **Record consumption (claim 2).** A lists "records consumed" under claims it could not falsify. B demonstrates over-consumption (M1, red p15). A did not run the two-rods-one-plate layout, so this is A's untested pass against B's red probe.
- No other factual contradiction. Both say claim 4 ("levered") is false.

### Tally candidates
- B M1: unilateral, MAJOR, code, DEM, fair pair. **Counts.**
- A M1 (seam): B raised it as MINOR, so it is bilateral and does not count.

**Tally: +0 A / +1 B.**

Fairness: neither review was truncated. A discloses a glimpse of another lane's cargo command line naming `review_line_contact_probes::p19…`. That is very likely B's probe file, since B's file has a p19. A says it read nothing else. I judge the pair still fair.

---

## Round 2 (head cc4635bb4c, confirming re-review)

Verdicts: both NOT-MERGEABLE.

**Bilateral headline.** Both demonstrated that MAJOR B (seam placement decides the build) is only PARTLY fixed: a rod in a bore still refuses `BodyNotIntact` "…only along its end arcs". Both trace it to the arbitrary fallback at `open/contact.rs:424-429` and `:477-483`.

### Bilateral list

| # | Finding | A | B |
|---|---|---|---|
| 1 | MAJOR B residue: rod in a bore refuses (A: seams π/2 with r > 1/3; B: negative bore seam at all radii, and π/2 at r = 0.4) | MAJOR, DEM (rr11, p03) | MAJOR (item PARTLY), DEM (rr12, rr01c, p03) |
| 2 | A band face wears a source cap's key, through the same fallback | MINOR, DEM | MINOR, DEM |
| 3 | A seam at or within about 1e-9 of a foot gives a defect-class `Op{"contact rim split", …}`; unfiled | NOTE, DEM | MINOR, DEM (B adds the r = 1 quadrant seam refusing `UnsupportedGeometry`) |
| 4 | The PR's seam pin cannot go red on the bore residue (bore seams only at π/2, r ≤ 0.2) | in body | style Q3 (B adds "no `consumed()` check") |
| 5 | The module doc "support keeps its key" (`:14-16`) is false | in MINOR body | style Q5, sure |
| 6 | Flood leak: none found; the reach's pad margin is the only guard | observation | observation |
| — | MINOR 1, 2, 3, 4 and STYLE confirmed fixed; the round-1 ruling holds | agree | agree |

Severity divergence: item 3 is NOTE for A and MINOR for B.

### Unilateral A

| Finding | Severity | Tag | Class |
|---|---|---|---|
| The filed feature-in-band row's text is wrong: the notch refuses `FaceClearance`, not `WhollyInside`, and absorbing it would be wrong | NOTE, likely | BY-INSP | doc |
| The fix brings back a whole-body seeding scan (`:546`) | style, sure | BY-INSP | — |
| The orientation is held by convention, with no comment | style, likely | BY-INSP | — |

### Unilateral B

| Finding | Severity | Tag | Class |
|---|---|---|---|
| **MAJOR A residue: step 6's seam merge pushes the merged seam edge to `rec.dead.edges`, so another contact's record riding on it dies** (`open/contact.rs:838-886, :878-880`). L corner 6→2; kissing rods on a plate 9→4; orphaned VV end records. | **MAJOR** (union item PARTLY; one of the two reasons for NOT-MERGEABLE) | **DEM** (rr03, rr13 red and asserting) | code |
| NOTE: `sources.allowing(&annulus)` opens the never-kill-a-source-face door | NOTE, likely | BY-INSP | code |
| NOTE: orphaned end records (a symptom of the residue above) | NOTE | DEM | dedup into the MAJOR |
| Q4: the merged sibling edge still goes to `dead` (same root as the MAJOR) | style | BY-INSP | dedup |
| Q5: the `:40-41` "records on removed members" doc is false; `carve_ends` doc cites `UnbuiltEnd` | style | BY-INSP | doc |
| `loop_turn` divides by an unclassified length | style, unsure | BY-INSP | code |
| Mid-file `use`; a third sampling constant | style | BY-INSP | — |

### Contradictions
- **MAJOR A.** A: CONFIRMED-FIXED, DEMONSTRATED, including a three-rods probe and a fate check. B: PARTLY, DEMONSTRATED red by rr13 and rr03 (a record on a merged seam edge is consumed). A's probes never put another touch on a seam of the support's surface. This is a direct contradiction on whether the item is fixed.
- No other contradiction. Both agree the fbd40f WRONG is a probe-oracle bug.

### Tally candidates
- B's MAJOR A residue: unilateral, MAJOR, code, DEM, fair. **Counts.**
- Cross-round dedup flag: it is the same claim family as round-1 B M1 (another contact's record consumed), but a different mechanism. Round 1 was `rest_of`/`fates`; this is the step-6 seam-merge dead-edge push, code that already existed at round 1. B calls it "the same class by a second mechanism". I count it as a separate defect. If the adjudicator merges the two, B's unit total drops by 1.
- The MAJOR B residue is bilateral, so it does not count.

**Tally: +0 A / +1 B.**

Fairness: neither review was truncated. Both had both round-1 probe branches open to them, as the union states.

---

## Round 3 (head 9bd3450a7d, confirming re-review)

Verdicts: A gave MERGEABLE-WITH-NITS; B gave NOT-MERGEABLE.

**Bilateral headline.** Both confirm every fix-pass-3 claim. Both demonstrate that `Held` deadlocks three tubes or rods in a row whose seams lie on the touches, and that the recourse "blend that contact first" and the P1 row's scope are false there. Both rate it MINOR.

### Bilateral list

| # | Finding | A | B |
|---|---|---|---|
| 1 | `Held` deadlock (three in a row, seams on the touches); recourse text and P1 row understate it | MINOR α, DEM | N2 MINOR, DEM (B adds two rods in one bore) |
| 2 | `topo::union` refuses a seam 1e-9 to 1e-4 off the touch line; not this PR's code | NOTE c, DEM | N6 NOTE, DEM |
| 3 | The `Foot` refusal reaches about 1e-8, not the stated 1e-9; nothing in between is wrong | wording note, DEM | data, DEM |
| 4 | `crates/sweep/README.md:611` stale `reaches_line` sentence | style, sure | S1, sure |
| 5 | The carry treats an edge substituted onto a face as moved whole (`records.rs:983-997`) | likely, BY-INSP (used to argue `Held` is a real census gap) | N5 NOTE, BY-INSP (argues a definite "does not meet" would consume silently) |
| — | MAJOR A, MAJOR B, MINOR 1, MINOR 2, NOTE a/b fixed; ruling holds | agree | agree |

On item 5, both cite the same mechanism but draw different conclusions. Only B raises a risk from it, so as a risk finding it counts as B-unilateral (NOTE, BY-INSP).

### Unilateral A

| Finding | Severity | Tag | Class |
|---|---|---|---|
| NOTE d: `Foot` also covers "foot off the support", where its recourse is wrong | NOTE, likely | BY-INSP | contract |
| Stale doc on `a_rod_in_a_corner_keeps_its_wall_contact` | style, sure | BY-INSP | doc |
| `faces_of_vertex(..).unwrap_or_default()` swallows a failed lookup (`:681`) | style, likely | BY-INSP | code |
| The `own` doc versus step 5's kills not checking `held` | style, unsure | BY-INSP (probe rr3_p9 found nothing) | code |
| `naming.rs:458` `unreachable!` rests on `Shared` | style, unsure | BY-INSP | code |
| Withdrawn: rr3_p8 (ball entering the wall), judged correct behaviour | withdrawn | DEM | — |

### Unilateral B

| Finding | Severity | Tag | Class |
|---|---|---|---|
| **N1: a ring on the dying cap gives a defect-class `Op{"contact cap kfmrh", FaceHasRings}`, decided by union operand order or by an unrelated hole** (`open/contact.rs:594-597, :659-661`; `kfmrh` precondition at `topo/src/euler_kill.rs:1476`). Pre-existing since first build `59b8faabc6`. | **MAJOR** | **DEM** (p10 and others) | code |
| N3: false `FaceClearance` at a coplanar housing cap around the kiss | MINOR | DEM | code |
| N4: false `FaceClearance` for a hollow rod in a bore (its own inner bore) | MINOR | DEM | code |
| N5: a carried record could be consumed silently | NOTE, likely | BY-INSP | code |
| S2: README "changes nothing" is broader than the code | style | BY-INSP | doc |
| S3: copies (`merged_into` following, same-surface test, `piece_of`, dead-edge push) | style | BY-INSP | — |
| S4: the touch split fails as `BodyNotIntact`/`Op` beside the typed `Foot` | style, likely | BY-INSP | contract |
| S5: `three_mutual_touches` breaks out on a typed refusal; the corner pin never builds the kept contact | style, sure | BY-INSP | test gap |
| S6: `Held` is found only at the carry | style | BY-INSP | — |
| S7: a comment doing an assertion's work | style, unsure | BY-INSP | — |

### Contradictions
- **U channel.** A (rr3_p4: seams 0, π/2, 0.5, three orders each) reports that every step built or refused `Held` only. B (p2: 18 order-and-seam sequences) shows the third fillet refusing `Op{"contact cap ring kfmrh", FaceHasRings}` in 5 of 18. The sequence sets differ, so A's runs may have missed the failing ones. This is a soft contradiction on the U channel's behaviour.
- **Verdicts.** A says MERGEABLE-WITH-NITS and "no new failure mode" for two touches on one cap. B calls the U channel's cap-ring site "N1's second site". This is a verdict divergence driven by N1, which A never probed (A used no ringed caps and no reversed operand order).
- **Union refusal class.** A reports the 1e-9 union refusal as `Escalated` from `bool_faces_parallel`. B reports `ClassificationInvariant` and `LineWedges` "some of them". These are compatible, not contradictory.

### Tally candidates
- B N1: unilateral, MAJOR, code, DEM, fair. **Counts.**

**Tally: +0 A / +1 B.**

Fairness: neither review was truncated. A's first run panicked on a union refusal and was re-run, and A's report is complete.

---

## Round 4 (head e7e480d64c, focused re-review of fix pass 4)

Verdicts: both MERGEABLE-WITH-NITS.

**Bilateral headline.** Both confirm the N1 fix (`fuse`: bridge, `kfmrh`, `kemr`; keep chosen structurally; both sites), demonstrated on the round-3 repros and many new ringed layouts. Neither found a defect-class refusal. Both flag the new pin file as shipping reviewer probe scaffolding.

### Bilateral list

| # | Finding | A | B |
|---|---|---|---|
| 1 | N1 fixed | CONFIRMED, DEM (plus mutation runs keep0 and nobridge) | CONFIRMED, DEM |
| 2 | The pin file ships probe scaffolding: dead `try_subtract`, `contact_between`, `chain`; `RR`/`RR3` prefixes; `#![allow(dead_code)]`; orphaned doc on `where_is`; a duplicated helper library | style, sure | style, sure |
| 3 | `fuse` doc justifies the bridge by "a ring cannot move between shells", but the same-shell uses do not need that reason | style, likely | style, unsure |
| 4 | The hollow-rod `FaceClearance` row's description is imprecise | NOTE 1, likely (the Why does not fit; specific to a ring in the inner piece) | data under CONFIRMED (a margin, not "any hollow rod") — partial overlap |
| — | `Held` text and row, filed rows exist, style items, no regressions | agree | agree |

### Unilateral A

| Finding | Severity | Tag | Class |
|---|---|---|---|
| NOTE 2: the kiss-in-housing row is overstated (the kiss builds after a bore contact); its pin asserts a known-false `FaceClearance` | NOTE, sure | DEM (rr3a p7) | doc / test |
| NOTE 3: the body says 42 slow rows; the filter holds 41 | NOTE, sure | BY-INSP | claim |
| `surgery.rs:1060-1076` guard only PARTLY covers it: `Lineage::with` can still panic if an edge is substituted after another fate | style item PARTLY, likely safe | BY-INSP | code |
| The module doc still says a seam "changes nothing" (`:14-15`) and names `kfmrh` in step 4 (`:32`) | style, sure | BY-INSP | doc |
| `minted_from.insert(created.face, cap0)` is stale | style, unsure | BY-INSP | — |

### Unilateral B

| Finding | Severity | Tag | Class |
|---|---|---|---|
| A line contact refuses `ContactUnbuilt::Caps` by union association (`blend/contact.rs:246-250` demands `SurfaceKey` identity); the refusal text is false (the caps are coplanar); unfiled | MINOR, sure | DEM (rr4_l8 red) | code |
| The pins never put more than one ring on a dying cap, so the second pass of the bridge loop is unpinned | NOTE, sure | DEM (instrumented print) | test gap |
| A touch-split miss is now typed `Foot` and could mislead | NOTE, likely | BY-INSP | contract |
| rr3_p8 still builds at r = 0.175 and 0.2, where the ball may overlap the wall | NOTE, unsure | DEM (run) | code? |
| The PR body's pass-3 section still says "within 1e-9" (`Foot` item PARTLY) | doc | BY-INSP | doc |
| `fuse` hand-builds `line_between` where `mekr_chord` exists | style, likely | BY-INSP | — |
| The bridge chord crosses other loops; that it is harmless is unenforced | style, unsure | BY-INSP | — |
| Both touches on rings silently keeps `cap0` | style, likely | BY-INSP | code |
| Stale line citations in filed rows | style, sure | BY-INSP | doc |

### Contradictions
- **Slow-row count.** A says the filter holds 41 (7 + 6 + 12 + 16) and that the body's 42 is wrong. B says "the 42 line-contact rows (8 + 12 + 16 + 6 new) pass". They disagree on one file's count (7 against 8), although both run 56 tests in total.
- **Module doc step 4.** A says `contact.rs:32` still names `kfmrh` (stale text PARTLY fixed). B confirms "README and module doc step 4" as fixed. This is a factual disagreement, both BY-INSP.
- **rr3b p8.** A says the red comes from the probe's own wrong clearance guess, not a defect (and A withdrew the same probe in round 3). B leaves it open as an unsure NOTE that the ball may overlap the wall. They disagree on whether it is a product question.
- **Surgery `unreachable!` guard.** A says PARTLY (a residual panic path, likely safe). B says CONFIRMED. This is an assessment divergence.

### Tally candidates
None. No unilateral MAJOR from either side.

**Tally: +0 A / +0 B.**

Fairness: neither review was truncated. One scope oddity: A's header names the delta as `9bd3450a7d..0d4a1461f1`, not the brief's e7e480d64c. This is presumably the PR's own commits without the merge of main, as the brief allows.

---

## Unit totals (four rounds)

### Tally (unilateral MAJOR, code/test/contract, demonstrated, deduped, fair)

| Round | A | B | Candidate |
|---|---|---|---|
| 1 | 0 | +1 | B M1: another contact's record consumed (`rest_of`/fates) |
| 2 | 0 | +1 | B: MAJOR A residue (step-6 seam merge kills a record on the merged edge) |
| 3 | 0 | +1 | B N1: ring on the dying cap gives `Op{FaceHasRings}` |
| 4 | 0 | 0 | — |
| **Unit** | **+0** | **+3** | |

If the adjudicator dedups R1 M1 and R2's MAJOR A residue as one underlying defect ("another contact's record consumed"), the unit is +0 A / +2 B. I kept them apart because the mechanisms and code sites differ.

Bilateral MAJORs, which do not count: R1 seam placement (A MAJOR, B MINOR) and R2 MAJOR B residue (MAJOR from both).

### Unilateral MINORs at their own severity

**A (1):**
- R1 m3: unequal-length `Ends` refusal under-described by the filed issue. The behaviour was demonstrated; the finding is tracker/doc class.

**B (3), all DEM and code class:**
- R3 N3: false `FaceClearance` at a housing cap around a kiss.
- R3 N4: false `FaceClearance` for a hollow rod in a bore.
- R4: `ContactUnbuilt::Caps` by union association.

Bilateral MINORs, for reference:
- R1: `ContactCapRing` through the metres door; two contacts in one request; unscheduled narrowings (B MINOR, A style).
- R2: band face wears a source key; seam at the foot as `Op` (B MINOR, A NOTE).
- R3: `Held` deadlock.

## Other things seen
- R1: A's isolation disclosure (a glimpse of a cargo command line naming `review_line_contact_probes::p19…`, probably B's probe file).
- R4: A's stated scope head `0d4a1461f1` differs from the brief's frozen head; see Round 4 fairness.
- Round 4 has no union file. That is consistent with the coder brief, which mentions unions only for rounds 2 and 3.
