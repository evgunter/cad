# Coding of reports A and B, PR 11330

Neither report has a MAJOR. "style" = listed in the Style section, no severity; "prose" = unlabelled.
DEM = demonstrated by a run; INS = by inspection.

## 1. Findings

| # | Finding | A | B | Coding | Class | A evidence | B evidence |
|---|---|---|---|---|---|---|---|
| 1 | One overlap said twice when both pieces are drafted in one request | M2 MINOR | F1 MINOR | BILATERAL | code | DEM | DEM |
| 2 | One-solid `RecordedTouch` / `SharedPoint` refusals have no row left | M3 MINOR, S3 style | F2 MINOR | BILATERAL | test gap | INS | DEM (mutants) |
| 3 | Cost cliff: many-walled drafted part inside a cavity | M1 MINOR | F4 MINOR | BILATERAL | code | DEM | DEM |
| 4 | "Never silent" / undecided guards in `added.rs` pinned by no row | M4 MINOR, S2 style | F6 NOTE | BILATERAL, severity differs | test gap | DEM | DEM |
| 5 | Walls of two solids on one surface record turn as one wall: `draft(p ⊔ q)` serves what `draft(p)` refuses; new header contradicts it; code unchanged from base | - | F3 MINOR | UNILATERAL B | contract/API | - | DEM |
| 6 | Curved edge on a changed cap gives undecided noise (A: flat seat on a bored cap; B: round pins, 7 unread pairs) | N3 NOTE | prose ("What using it showed") | BILATERAL, NOTE vs unlabelled | code | DEM | DEM |
| 7 | Decided round touch loses its record though nothing at it moved | - | F5 NOTE, Q6 style | UNILATERAL B | code | - | DEM |
| 8 | Renumbering in `carried_through_only` unpinned | - | F7 NOTE | UNILATERAL B | test gap | - | DEM |
| 9 | `crates/topo/README.md` stale on which doors use made cells | - | F8 NOTE | UNILATERAL B | doc | - | INS |
| 10 | Which face of the other solid a finding names (`reached`) is unpinned | - | F6 NOTE (last mutant) | UNILATERAL B | test gap | - | DEM |
| 11 | Hosted checks at the head ran no tests | N1 NOTE | prose (verdict) | BILATERAL, NOTE vs unlabelled | doc/claim | INS (check-run query) | INS (check status) |
| 12 | Body did not run other ε (reviewer's runs pass) | N2 NOTE | - | UNILATERAL A | doc/claim | INS (omission); passes run | - |
| 13 | Draft cost grows with untouched geometry, same at base | N4 NOTE | prose (claim 9 figures) | BILATERAL, NOTE vs unlabelled | code | DEM | DEM |
| 14 | `before` half of the changed-face hull may be unneeded (equivalent mutant) | N5 NOTE | - | UNILATERAL A | code | DEM ("by-inspection plus run") | - |
| 15 | DRAFT-DESIGN says nothing on a body of several solids | N6 NOTE | - | UNILATERAL A | doc | INS | - |
| 16 | `AddedPair` / the finding gives no place or depth of overlap | prose (ergonomics) | - | UNILATERAL A | contract/API | INS | - |
| 17 | An old overlap made larger yields two findings (both: right by the rule) | prose (claim 4) | prose (claim 4) | BILATERAL | contract/API | INS (author's row) | INS (author's row) |
| 18 | Duplicate point-in-both search and helpers (`ALONG`, `places_of`, `middle`, `place`) against the blend | S1 style | Q1 style | BILATERAL | style | INS | INS |
| 19 | Half-tautological assert at the end of the random row | S4 style | Q3 style | BILATERAL | test gap | INS | INS |
| 20 | `a_point_that_two_solids_share_parts` asserts only a volume | S5 style | Q3 style | BILATERAL | test gap | INS | INS |
| 21 | Flatness of every changed face held only by a distant `unreachable!`; header argues from it | S6, S12 style | - | UNILATERAL A | style | INS | - |
| 22 | Fail-loud softened: unresolved half-edge was `BodyNotIntact`, now `false` | S7 style, claim 7 | - | UNILATERAL A | contract/API | INS | - |
| 23 | `HALVINGS` / `ALONG` are measured dials nothing re-measures | S8 style | - | UNILATERAL A | style | INS | - |
| 24 | `wall_at` falls back to an arbitrary wall | S9 style | - | UNILATERAL A | code | INS | - |
| 25 | `Pair::part` (A: also `found`) long and dense | S10 style | Q7 style | BILATERAL | style | INS | INS |
| 26 | `MadeCells::of` computed twice per draft | S11 style | Q8 style | BILATERAL | style | INS (cost figure given) | INS |
| 27 | Test helpers duplicated between `draft_beside` and `draft_plane_walls` | - | Q1 style | UNILATERAL B | style | - | INS |
| 28 | `tests/common/beside.rs` still says "What a blend says" | - | Q5 style | UNILATERAL B | doc | - | INS |
| 29 | `flat_region.rs` header says "the tube"; the limit past one hollow is only in code | - | Q5 style | UNILATERAL B | doc | - | INS |
| 30 | Header's "a cell is whole once no face enters it" is relied on but unchecked | - | Q2 style | UNILATERAL B | style | - | INS |
| 31 | `carried_through_only` renumbering could be a filter inside the carry | - | Q7 style | UNILATERAL B | style | - | INS |

Merged: A's M3+S3, M4+S2, S6+S12, and the two ergonomics bullets on place and depth (16). The suite's blindness to finding 1 is in 1 (both). B's Q6 is in 3 and 7. B's F6 is split into 4 and 10, since its last mutant is about the face named and not about silence.

## 2. Tally candidates

None. Neither report raised a MAJOR.

## 3. Counts

- Distinct: 31.
- Bilateral: 13 (1, 2, 3, 4, 6, 11, 13, 17, 18, 19, 20, 25, 26).
- Unilateral A: 8. MAJOR 0, MINOR 0, NOTE 3, style 4, prose 1.
- Unilateral B: 10. MAJOR 0, MINOR 1, NOTE 4, style 5.
- Bilateral with a different severity: 1 (finding 4, MINOR vs NOTE). Three more are NOTE vs unlabelled (6, 11, 13).

## 4. Unsure

None of these changes the tally, which needs a MAJOR.

- 4: the mutant sets overlap only in part. Shared: `Unread` read as clear, and the on-the-skin/`off` guard. A only: silence at the cap, flat undecided to Clear, on-the-boundary to overlap. B only: unselected faces, skipped curved vertex. B says a low cap made silent is caught; A says silence at the cap survives. Coded as one class; splitting would add unilaterals at MINOR (A) and NOTE (B).
- 6: A's scene (flat seat, bored cap) is not B's (round pin). Coding them apart gives one more unilateral each way. 7 could also be folded into 6, removing a unilateral B.
- 13: B only gives the figures and does not remark on the growth. Alternative: UNILATERAL A NOTE.
- 17: neither calls it a defect; could be dropped (30 distinct, 12 bilateral).
- 21 and 30: both say the header's argument is unchecked, but on different premises. Merging gives one bilateral in place of two unilaterals.
- 5: could be class code, or pre-existing. It is the only unilateral MINOR, and would be a candidate only if it were MAJOR.
