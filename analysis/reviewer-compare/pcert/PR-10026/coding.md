# Blind coding of reviews A and B

Read: A.md, B.md, and rule 6 of the protocol. Nothing else, so no claim of either report was checked against the code.

Conventions
- One row per underlying defect. A finding with several parts is split where the parts are separate defects, and repeats inside one report are merged.
- "Unrated" means the reviewer stated the point outside its rated findings (Claims, Executed).
- Evidence: DEM = demonstrated by execution, INSP = by inspection, read = stated from reading with no evidence label.
- Class `code` includes code-structure remarks from the Style sections.

## All findings

| # | Finding | A: severity, evidence | B: severity, evidence | Class | Coding |
|---|---|---|---|---|---|
| 1 | A span lying along a seam, where the moved break is inexact, is charged the other side's row only at its ends, so the closure gap is dropped (`tensor.rs`, seam-end block and its comment) | MINOR 1, Style Q2 (comment). DEM at the composite; masked in its certificate probe | MAJOR M1, S1 (comment). DEM at the composite and through `certify_stated_image` | code | BILATERAL |
| 2 | The sweep of pointwise readers is incomplete: readers take a placed row's raw coordinates off the domain, neither fixed nor filed. Both: `chart_station_jets` via the edge wedge, `sector_face.rs`. A only: `offset_meters.rs` `window_normal_turn`. B only: `mint.rs` `seam_face`, which it calls safe | MAJOR 1, Style Q4 and Q6. INSP | MINOR m1. DEM for `chart_station_jets`; INSP for the others | code | BILATERAL |
| 3 | `spline_net_closes` ignores weights (existing, already filed) | NOTE 3. read; says no such wall was run | Inside MAJOR M1 ("Reach") and claim 3. DEM, as the source of M1's large miss | code | BILATERAL |
| 4 | Seam mechanism unpinned: moved break read as a point, either arm of `across_seam` alone, ends' hull with the other side | MINOR 2. DEM (surviving mutants) | MINOR m2. DEM (surviving mutants) | test-gap | BILATERAL |
| 5 | Both-sides read at `Interval` astride a seam unpinned (`eval_in_cover` / `Past::wrapped`) | MINOR 2. DEM | MINOR m2. DEM | test-gap | BILATERAL |
| 6 | The wide-window branch is unpinned (A: `COVER_TURNS` guard; B: NaN answered for +∞). Different mutants, same branch by description | MINOR 2. DEM | MINOR m2. DEM | test-gap | BILATERAL |
| 7 | The description door's placement (`stated.rs`) is unpinned in geom-brep | MINOR 2. DEM | Unrated, claim 8. DEM in geom-brep; adds by reading that topo's rows cover it | test-gap | BILATERAL |
| 8 | No row pins the volume pad `env + 2·past` in `quad_lane.rs` | MINOR 2, last paragraph. INSP | MINOR m3. INSP | test-gap | BILATERAL |
| 9 | The PR's suites predate the last merge with main, so none ran on the head | Unrated, Executed. read | NOTE n1. read | claim | BILATERAL |
| 10 | Several spellings of "take a coordinate back into the domain" | Style Q1 (four spellings). read | Style S2 (two, plus the inverse). read | code | BILATERAL |
| 11 | `cover_cells` restates `cells_touched`'s open-else-closed rule, and row 1 lives in the difference | Style Q1. read | Style S3. read | code | BILATERAL |
| 12 | `the_bound_dominates_a_dense_scan_in_the_cover` is too weak. A: far chord, a missing cell can pass by luck. B: five fixed images, none on a seam | Style Q3. DEM in part (not red under five mutants) | Style S7. read | test-gap | BILATERAL |
| 13 | The extra turn each side in `cover_cells` is unpinned | MINOR 2. DEM | none | test-gap | UNILATERAL A |
| 14 | `placed_on_net`'s astride branch is unpinned; the "tie on the seam" cases never reach it | MINOR 2, Style Q3. DEM | none | test-gap | UNILATERAL A |
| 15 | Seven of the PR's rows sit in the default-excluded slow set | MINOR 3. INSP | none | test-gap | UNILATERAL A |
| 16 | The volume lane now refuses a case main answered rightly | NOTE 1, Style Q6. INSP, unsure, not run | none as a finding; claim 6 says the opposite | code | UNILATERAL A |
| 17 | The wide-window +∞ is a cost guard, but the module doc reads as soundness | NOTE 2. DEM (guard removed) | none | doc | UNILATERAL A |
| 18 | New loud refusals: a `Fitted` row off its placed copy; a `PinMiss` in `split_cache` now refuses the split | NOTE 4. read, not run | none | contract-API | UNILATERAL A |
| 19 | Two metres of one escape, and two domain readings | Style Q1. read | none | code | UNILATERAL A |
| 20 | The closed ring net fixture is written three times | Style Q1. read | none | code | UNILATERAL A |
| 21 | `a_split_across_the_seam…` tolerates a finding its doc does not explain | Style Q3. read | none | test-gap | UNILATERAL A |
| 22 | A sup arm is passed as `InfSpeed` (`chart_cover.rs:84`) | Style Q7. read | none | code | UNILATERAL A |
| 23 | Escalation labelled `PropsCheck::Inventory` (`trimmed.rs:769`) | Style Q7. read | none | code | UNILATERAL A |
| 24 | `closed_in` is a caller-computed flag not tied to `spline_net_closes` | Style Q7. read | none | contract-API | UNILATERAL A |
| 25 | "A coordinate that is no number" also covers a turn count past `i32` | Style Q5. read | none | doc | UNILATERAL A |
| 26 | Uneven visibility of `off_placement` and `placed_on_net` in `lib.rs` | Style Q5. read | none | contract-API | UNILATERAL A |
| 27 | README C4 does not state the knot-domain period, principal window or midpoint placement it is cited for | none | MINOR m4. read | doc | UNILATERAL B |
| 28 | An image touching u = hi from inside is charged no gap; the module doc reads wider | none (A faults the same sentence, for row 1's case) | NOTE n2. INSP | doc | UNILATERAL B |
| 29 | `chart_station_jets` decides closure itself (existing) | none | Style S4. read | code | UNILATERAL B |
| 30 | `Result<Vec<CoverCell>, f64>` uses NaN and +∞ as its error | none | Style S5. read | code | UNILATERAL B |
| 31 | `chart_escape` looks inside a `LazyCell`, merging "not asked" with "open" | none | Style S6. read | code | UNILATERAL B |

## Counts

31 distinct findings: 12 bilateral, 14 unilateral to A, 5 unilateral to B.

| Severity | Unilateral A | Unilateral B |
|---|---|---|
| MAJOR | 0 | 0 |
| MINOR | 3 (13, 14, 15) | 1 (27) |
| NOTE | 3 (16, 17, 18) | 1 (28) |
| Style | 8 (19 to 26) | 3 (29, 30, 31) |

| Bilateral, A / B | Rows |
|---|---|
| MINOR / MAJOR | 1 |
| MAJOR / MINOR | 2 |
| NOTE / inside a MAJOR | 3 |
| MINOR / MINOR | 4, 5, 6, 8 |
| MINOR / unrated | 7 |
| unrated / NOTE | 9 |
| Style / Style | 10, 11, 12 |

Rows 4 to 8, 13 and 14 all come from A's one MINOR 2, so A's three unilateral MINOR rows are parts of two of its findings.

## Tally candidates (rule 6)

**None.** Each report raised one MAJOR.

| MAJOR | (a) unilateral | (b) class | (d) executed | Result |
|---|---|---|---|---|
| A MAJOR 1 (row 2) | No: B raised it as MINOR m1 | code, passes | Not by A; B demonstrated one reader | Not a candidate |
| B M1 (row 1) | No: A raised it as MINOR 1 | code, passes | Yes | Not a candidate |

- (c) Dedup: splitting either MAJOR would not make a candidate. A's extra reader in row 2 (`offset_meters.rs`) is by inspection, so it fails (d). B's weights-only case is rows 1 and 3, both of which A raised.
- (e) Fair pair: both reports read as complete. Whether the pair meets item 4 was not checked, since item 4 is outside what this coder was given. It does not affect an empty list.

## Severity divergences

1. **Row 1: A MINOR, B MAJOR.** A sizes the miss at no more than the band's zero and found it masked at the certificate. B has a row accepted at the certificate with an 8.0e-2 m miss.
2. **Row 2: A MAJOR, B MINOR.** A rests on "fix or file each" and on the readers going live silently. B saw only results that fail safe, and had no wrong verdict to show.
3. **Row 3: A NOTE, B part of its MAJOR.**
4. **Row 7: A MINOR, B unrated**, with topo rows said to cover it.
5. **Row 9: A unrated, B NOTE.**
6. **Overall verdicts:** A APPROVE-WITH-FIXES, B NOT-MERGEABLE-AS-IS.

## Contradictions of fact

1. **Largest false accept.** A: none larger than the band's zero was found, and the size is at most that zero. B: `certify_stated_image` accepts a row 8.0e-2 m off, at envelope 2.4e-14, on a net whose rows differ in one weight.
2. **Weights-only gap.** A (NOTE 3): the composite stays an enclosure because both sides' cells are read; A says it did not run such a wall. B ran one along a seam: the truth is 0.22, and the bound is 8.7e-15 with one span and 0.214 with eight cuts.
3. **Right answers lost in the volume lane.** A (NOTE 1, unsure, not run): one trimmed case main answered rightly is now refused. B (claim 6, by reading): main clamped every case now refused, and no right answer is lost.

Tensions, short of contradiction:
- **Enclosure on extreme domains.** A's fuzz held on domains including `1e6`, `1e-3` and `7e3` long. B saw a few under-bounds outside the seam families on domains near 1e6 and of length 1e-4 and 1.3e5, put them down to its reference scan, and calls those domains not cleared.
- **The wedge on a placed row.** A infers that check 4's wedge passed on the PR's topo fixture, because only `VolumeUncomputable` came back. B measured `InBand` from the wedge on a rim over [0.95, 1.3]. The rims differ.
- **Closure asked alike.** A (claim 3): all readers ask `spline_net_closes`. B also holds the claim, but S4 names `chart_station_jets` as deciding closure itself. A may mean only the PR's own readers.
