# Correspondence of reviews A and B

| # | Defect | In A | In B | Match | Severity A | Severity B | Class | Evidence A | Evidence B | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Evaluating a loft of three or more sections from a document panics in the namer (`walk_corner`, and the joint seams' walk): a missing seam edge is read as a pinned corner, but now also means that a neighbouring strut holds the edge. Hits `wrap`, and `struts` as a regression | M1; claims 3, 5, 7, 9; s1 | MAJOR 1; claims 3, 5, 9; S1 | BILATERAL | MAJOR | MAJOR | code | DEMONSTRATED | DEMONSTRATED | Same function, cause and `struts` regression. The two-meanings-of-`None` style points (A s1, B S1) and the untrue PR-body sentence are its cause and consequence, so folded in. Only A notes that Python's `except Exception` misses it. The merge-base half (typed refusal before) is by inspection in both. |
| 2 | A part's name is held by the strut that starts it alone, so after an edit a surviving name can silently mean a different or very differently sized part; `names/README.md` says otherwise | M2; claim 5 | MINOR 4; claim 5 | BILATERAL | MAJOR | MINOR | contract-API | DEMONSTRATED | DEMONSTRATED | SEVERITY DIVERGENCE. A: a side turns past another side (two rounded squares under a circle), leaving disjoint edges. B: a side turns past a circle's joint (two sections), and a waist side reaches the foot's direction (three sections, patched build only). Different inputs, one mechanism. Both allow that it may be intended, and then the README must say so. |
| 3 | Where the first outline starts changes the answer: on an arc, the last strut laid is never compared with the first across the walk's seam (`Walk::struts`, `on_arc`). One start gives 12 walls and a refusal in assembly, the others 11 walls and a build | not raised | MAJOR 2; claims 1, 2; Deviations (silent) | UNILATERAL (B) | — | MAJOR | code | — | DEMONSTRATED | Fails loud, no wrong body, by B's own account. A's neighbours are rows 4 and 6; see Tally candidates. |
| 4 | A side or section that agrees with two others that disagree is refused only in some arrangements: `directions` compares an item with the open group only | m1; claim 2 | MINOR 1; claim 2 | BILATERAL | MINOR | MINOR | code | DEMONSTRATED | DEMONSTRATED | A varies the short side's angle, B mirrors the input. Same function, cause and README sentence. |
| 5 | The length used for the band (`lever`, and `on_arc` taking its point from `here[0]`) is not how far a strut's end moves on a third section's large arc; the README rule is untrue | m2; claim 2 | MINOR 2; claim 2 | BILATERAL | MINOR | MINOR | code | DEMONSTRATED | DEMONSTRATED | 5000 bands off in A, 1000 eps in B. PARTIAL CONTRADICTION on the consequence, unmeasured by both: A argues the surface can reach eps for a small enough side under a large enough arc; B argues it moves by no more than the band. |
| 6 | The number of struts along a straight run depends on the order of the sections (`across` compares with the first section at the station, not each) | m3; claim 2 | not raised | UNILATERAL (A) | MINOR | — | code | DEMONSTRATED | — | B tried section orders only for row 4's case. Neighbour of row 3, but a different function, trigger and invariance. |
| 7 | Holes well apart are refused as `HolesUndecided`: an in-band length between two candidate corners stops the search, and the message quotes the wrong margin | m4; claim 4 | MINOR 3; claims 4, 7 | BILATERAL | MINOR | MINOR | code | DEMONSTRATED | DEMONSTRATED | Near-identical inputs (two 10 x 1 slots, one moved a few eps). |
| 8 | `in_order`'s refusal offers only `struts`, though `wrap` would build | m5, first bullet | not raised | UNILATERAL (A) | MINOR | — | contract-API | DEMONSTRATED | — | Split from m5. |
| 9 | `NotConvex` offers `in_order` where `in_order` refuses (L of 6 vertices against a square of 4) | m5, second bullet | not raised | UNILATERAL (A) | MINOR | — | contract-API | DEMONSTRATED | — | Split from m5. A's DEMONSTRATED label covers all of m5. |
| 10 | No document-level test has three wrapped sections | M1, bullet 7; Ratings | MAJOR 1, last bullet; Deviations; Ratings | BILATERAL | unnumbered | unnumbered | test-gap | BY-INSPECTION | BY-INSPECTION | Stated inside each MAJOR, so not graded alone. It is why row 1 was missed. |
| 11 | Test gap: the longer side used as the lever survives | m6 | MINOR 6 | BILATERAL | MINOR | MINOR | test-gap | DEMONSTRATED | DEMONSTRATED |  |
| 12 | Test gap: the arc's lever replaced by 1 survives | m6 | MINOR 6 | BILATERAL | MINOR | MINOR | test-gap | DEMONSTRATED | DEMONSTRATED | B also planted the smaller radius. |
| 13 | Test gap: removing the refusal of three that disagree survives | m6 | MINOR 6 | BILATERAL | MINOR | MINOR | test-gap | DEMONSTRATED | DEMONSTRATED |  |
| 14 | Test gap: removing `on_arc`'s comparison with an earlier strut survives | m6 | MINOR 6 | BILATERAL | MINOR | MINOR | test-gap | DEMONSTRATED | DEMONSTRATED | Same function as row 3. A saw that the check is untested, not that it is incomplete at the seam. |
| 15 | Test gap: checking holes in the first slab only survives | m6 | MINOR 6 | BILATERAL | MINOR | MINOR | test-gap | DEMONSTRATED | DEMONSTRATED |  |
| 16 | Test gap: an arc's reach not cut off at its ends survives | m6 | MINOR 6 | BILATERAL | MINOR | MINOR | test-gap | DEMONSTRATED | DEMONSTRATED | Each reviewer's own random row catches it. |
| 17 | Test gap: side normals or corner directions dropped in `clearance` survives | m6 | MINOR 6 | BILATERAL | MINOR | MINOR | test-gap | DEMONSTRATED | DEMONSTRATED | Both say these may be redundant. |
| 18 | Test gap: candidates dropped when `clearance` pairs pieces survives (A: half the pairs and half the steps in `Pair::of`; B: the "next piece" candidates) | m6 | MINOR 6 | BILATERAL | MINOR | MINOR | test-gap | DEMONSTRATED | DEMONSTRATED | UNSURE: the wordings differ, and overlap is inferred. Both say it may be redundant. |
| 19 | Test gap: a vertex not matched to the one already there (`within`) survives | m6 | not raised | UNILATERAL (A) | MINOR | — | test-gap | DEMONSTRATED | — | UNSURE: may touch B's straight-run faults (rows 20, 21), but neither text says so. |
| 20 | Test gap: the run's length taken as the longer of the two survives | not raised | MINOR 6 | UNILATERAL (B) | — | MINOR | test-gap | — | DEMONSTRATED |  |
| 21 | Test gap: a flat wall never ending at a vertex survives | not raised | MINOR 6 | UNILATERAL (B) | — | MINOR | test-gap | — | DEMONSTRATED |  |
| 22 | Test gap: checking only holes with consecutive numbers survives | not raised | MINOR 6 | UNILATERAL (B) | — | MINOR | test-gap | — | DEMONSTRATED |  |
| 23 | Test gap: a station strut named by the run's first vertex survives | not raised | MINOR 6 | UNILATERAL (B) | — | MINOR | test-gap | — | DEMONSTRATED |  |
| 24 | Test gap: an arc's start and end swapped in a name survives (the `start == reversed` flip is uncovered) | not raised | MINOR 6; S5, second half | UNILATERAL (B) | — | MINOR | test-gap | — | DEMONSTRATED | A built faults for the name rules but could not run them, and names none. |
| 25 | Test gap: an end ranked with a start in a name survives | not raised | MINOR 6 | UNILATERAL (B) | — | MINOR | test-gap | — | DEMONSTRATED |  |
| 26 | Test gap: `one_piece_names_a_direction_that_several_face` claims any listing order but lists one, so the choice of section by id is untested | m6, last bullet | MINOR 6 (section by list place); S2 | BILATERAL | MINOR | MINOR | test-gap | BY-INSPECTION | DEMONSTRATED | A by reading, B by a surviving fault. |
| 27 | Ledger row id F78 is already taken by another pass | not raised | MINOR 5 | UNILATERAL (B) | — | MINOR | doc or claim only | — | DEMONSTRATED | By grep. A cites F78 in s7 without noticing the collision. |
| 28 | Ledger row F78 says the order is decided again "for every pair that meets", which is untrue | not raised | MINOR 5, last sentence | UNILATERAL (B) | — | MINOR | doc or claim only | — | DEMONSTRATED | The false sentence is a separate edit from the id. It is shown false by B's probes for rows 3 and 4. |
| 29 | No gate ran at the frozen head (draft PR), and the body does not say so | n1 | NOTE 3; claim 9 | BILATERAL | NOTE | NOTE | doc or claim only | BY-INSPECTION | BY-INSPECTION | Process point. Only B says the body omits it and dates the last probe run. |
| 30 | PR body: "Listing sections in another order renames nothing" is untrue, since `LoftWall` holds pairs in section order | n2; claim 9 | not raised | UNILATERAL (A) | NOTE | — | doc or claim only | BY-INSPECTION | — | Tension: B claim 5 reports side facings held under a reorder of parallel sections. That is the strut's part, which A also says is true; B does not discuss wall names. |
| 31 | At v-degree 2, holes that change places build with no word to the person; the guide and the Python docstring do not mention holes | n3 | NOTE 1; S10, first half | BILATERAL | NOTE | NOTE | contract-API | DEMONSTRATED | DEMONSTRATED | Both say the README and PR body disclose it. B adds that the refusals do not. |
| 32 | The `LoftMatch::Wrap` doc and the `.pyi` do not say that a corner needs v-degree 1 | not raised | S10, second half | UNILATERAL (B) | — | style | doc or claim only | — | BY-INSPECTION |  |
| 33 | Bent stacks of three or more usually refuse for turning tangent between slabs | n4 | NOTE 2 | BILATERAL | NOTE | NOTE | contract-API | DEMONSTRATED | DEMONSTRATED | Both attribute it to the general rule and not to `wrap`. |
| 34 | Shelling a wrapped body refuses | What using it showed | Using it | BILATERAL | unnumbered | unnumbered | contract-API | DEMONSTRATED | DEMONSTRATED | A calls it another unit's limit. |
| 35 | The shell refusal misleads: it says to split the face clear of a pole and "may indicate a kernel bug", and nothing points to a hole loft | not raised | Using it | UNILATERAL (B) | — | unnumbered | contract-API | — | DEMONSTRATED |  |
| 36 | Fillets mostly refuse on a wrapped body | What using it showed | Using it | BILATERAL | unnumbered | unnumbered | contract-API | DEMONSTRATED | DEMONSTRATED | A: 2 of 28 edges took one. B: the foot refused on all four parts, the plain frustum included. |
| 37 | The text for a wrapped part's name is hard to read | What using it showed | not raised | UNILATERAL (A) | unnumbered | — | taste | BY-INSPECTION | — |  |
| 38 | `keep_clear` walks the holes again and logs the same decisions twice | s2 | not raised | UNILATERAL (A) | style | — | code | BY-INSPECTION | — |  |
| 39 | `Pair::of` borrows a `Walk` with dummy fields just for its merge | s3 | S4, last sentence | BILATERAL | style | style | taste | BY-INSPECTION | BY-INSPECTION |  |
| 40 | `wrap.rs` holds separate subjects (the walk and a hole-clearance test) in about 1300 lines | s10; Ratings | S4 | BILATERAL | style | style | taste | BY-INSPECTION | BY-INSPECTION |  |
| 41 | `FacedBy` and `LoftFacing` are the same enum twice | s4, last sentence | S5, first half | BILATERAL | style | style | taste | BY-INSPECTION | BY-INSPECTION |  |
| 42 | Eight names near one idea (`Facing`, `Faced`, `Laid`, `Run`, `Met` and others) | s4 | not raised | UNILATERAL (A) | style | — | taste | BY-INSPECTION | — |  |
| 43 | Name clashes: `type Walk` and `struct Walk`; `enum Apart` and `fn apart` | s5 | not raised | UNILATERAL (A) | style | — | taste | BY-INSPECTION | — |  |
| 44 | `Run::past` and `Run::station` return 0 for a point instead of failing loud | s6, part | S7 | BILATERAL | style | style | code | BY-INSPECTION | BY-INSPECTION | No wrong call shown by either. |
| 45 | Silent `unwrap_or(0)` and `map_or(0, …)` fallbacks in `start`, `on_arc`, `run`, `across`, `struts` | s6, rest; Ratings | not raised | UNILATERAL (A) | style | — | code | BY-INSPECTION | — | Same habit as the row above, but other sites, which B does not mention. |
| 46 | Bare constants `0.7` (`start`) and `1e-3` (`clearance`) | s7 | S9 | BILATERAL | style | style | taste | BY-INSPECTION | BY-INSPECTION | A adds that F78 leaves the second unstated; B that the first rests on `ARC_STEPS` being 8. |
| 47 | `ARC_STEPS` and the quarter-turn argument repeated in four comments could be one comparison | s8 | not raised | UNILATERAL (A) | style | — | taste | BY-INSPECTION | — |  |
| 48 | `clearance` is cubic in the holes' sides and may be slow | s9 | not raised | UNILATERAL (A) | style | — | code | BY-INSPECTION | — | A did not time it. |
| 49 | `a_circle_anywhere_…` costs 96 s for one property | s11 | not raised | UNILATERAL (A) | style | — | test-gap | BY-INSPECTION | — | Cost and not coverage; nearest class. The figure is the PR's own. |
| 50 | `section_slab` writes a placeholder wall that is "on no face" | s12 | S8 | BILATERAL | style | style | taste | BY-INSPECTION | BY-INSPECTION |  |
| 51 | The invariant at `Item::before` is held by prose and not enforced | not raised | S3 | UNILATERAL (B) | — | style | taste | — | BY-INSPECTION | B ties it to rows 3 and 4. Kept apart as a point about structure. |
| 52 | Positional tuples and arrays carry meaning (`[side, step]`, `Met`) | not raised | S6 | UNILATERAL (B) | — | style | taste | — | BY-INSPECTION |  |

## 1. Totals

- Rows: 52
- Bilateral: 26
- Unilateral (A): 13 (MAJOR 0, MINOR 4, NOTE 1, style 7, unnumbered 1)
- Unilateral (B): 13 (MAJOR 1, MINOR 8, NOTE 0, style 3, unnumbered 1)

Each surviving planted fault that a report lists is its own row, which raises the MINOR counts. The faults that A
calls equivalent (stations never merged, a degraded bisector) are not rows.

## 2. MAJORs

- **A M1 / B MAJOR 1 (row 1):** bilateral, MAJOR in both. No divergence.
- **A M2 / B MINOR 4 (row 2):** bilateral, MAJOR in A and MINOR in B.
- **B MAJOR 2 (row 3):** unilateral (B). A does not raise it at any severity.

## 3. Tally candidates

**One: row 3, B MAJOR 2** (where the first outline starts changes the answer).

- (a) Unilateral and MAJOR. (b) Class code. (c) One defect: the last strut on an arc is never compared with the first
  across the walk's seam. The 12-wall refusal and the `FacingUndecided` starts are two symptoms of it.
- (d) Demonstrated: a red test, `a_start_between_two_sides_near_in_line_moves_nothing`, with results for each start.
- (e) Both reports are complete, with a verdict, all nine claims, ratings, style and a list of tests. Neither shows an
  interruption. Each lists things it did not try, which I read as scope and not truncation.

Neighbouring points in A, and how they differ:

- **A m1 (row 4)** is also a missing comparison with a neighbour, "never with the group before or after". It is in
  `directions`, about three sides grouped by direction, and shows as the short side's angle changes. B raises that
  defect separately as its MINOR 1. Row 3 is in `struts` and `on_arc`, about strut places on an arc across the seam,
  and shows as the start vertex changes.
- **A m3 (row 6)** is also an answer that depends on how the input is written. It is in `across`, on straight runs, and
  depends on section order. The body keeps its shape, where row 3's input refuses.
- **A m6 (row 14)** has `on_arc`'s check against the earlier strut surviving its removal. That is a test gap for a check
  that exists. A does not say that the check misses the seam. B lists the same fault in its MINOR 6.

None of these names the start vertex or the walk's seam, so I coded row 3 UNILATERAL (B). A reader who takes "missing
comparisons of near neighbours in the walk" as one defect would merge rows 3, 4 and 6, and there would be no candidate.
B itself keeps rows 3 and 4 apart, though its S3 puts one broken invariant behind both.

MAJORs that are not candidates:

- **Row 1:** bilateral, so (a) fails.
- **Row 2:** bilateral, so (a) fails. B raised it as MINOR 4 on other inputs: a side passing a circle's joint, where A has
  a side passing another side. In both, a name is held by the strut that starts the part, the part changes under it, and
  the same README passage is untrue. This is a severity divergence and not a miss.
