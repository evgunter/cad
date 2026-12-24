# Blind coding of the pair on PR 10462

Instrument: rule 6 of `DUAL-REVIEW-PROTOCOL.md`. Read: `A.md`, `B.md` and the protocol, and nothing else. Nothing was re-run, so "demonstrated" means that the report says what it ran and what came out.

Labels: A's are its own (M1, m1-m5, n1-n4). B's are BM1 (its MAJOR), Bm1-Bm5 (MINOR) and Bn1-Bn5 (NOTE).

## 1. Correspondence

### Findings of A

| A | severity | code | counterpart in B | severity in B | remark |
|---|---|---|---|---|---|
| M1, the root's gap compares a point with itself | MAJOR | BILATERAL | Bm3 | MINOR | Same line and cause (`read_placed`, `c.point` is the second span's). A names two arms (line-conic, circle-ellipse), B only line-conic. A demonstrates definite answers past K·ε at large radius and small ε. B demonstrates the wrong margin, and found no wrong place. |
| m1, charting a tilted short arc moves it past the zero | MINOR | BILATERAL | BM1 | MAJOR | Same place (`Chart`) and same mechanism. A shows a wrong place and the panic, and has the silent miss by inspection. B shows the silent miss and the invented meeting with debug assertions off. |
| m2, a caller's end reaches `Span::joined`'s assertion | MINOR | BILATERAL in part | Bm5, second bullet | MINOR | Shared: the end given to `SketchSpan::of` is checked by that assertion alone. A reports the panic, B the wrong read without it. A only: exact arcs of radius 1e5 and up panic by rounding at ε 1e-12. |
| m3, callers can assert coplanarity | MINOR | BILATERAL | Bm5, first bullet, and Bn5 | MINOR, NOTE | Two sketches' spans is Bm5, `Charted::held` is Bn5. A only: `on_record`'s key and span are not tied. |
| m4, an edge definitely off its face is read as in it | MINOR | BILATERAL | Bn1 | NOTE | Same defect, same missing notice to a caller. |
| m5, rows do not pin the holder's ends, nor a place in the gap | MINOR | BILATERAL in part | Bm2 and Bn3 | MINOR, NOTE | Shared: holder's ends (A's mutants 11, 14, 17) and `endless` (16). A only: a root in the band's gap (2), the second edge's end in `given` (13), concentric circles' slant (9). |
| n1, a touch's arc on another turn than its meeting | NOTE | UNILATERAL | none | | |
| n2, an edge square to the plane refuses on `Tilt` | NOTE | BILATERAL | Bn1, last sentence | NOTE | |
| n3, some touches refuse, typed | NOTE | UNILATERAL | none | | Bm4 is near it, see section 5. |
| n4, `Tilt` now means two things | NOTE | UNILATERAL | none | | |

### Findings of B

| B | severity | code | counterpart in A | severity in A |
|---|---|---|---|---|
| BM1, a tilted short arc is met silently wrong | MAJOR | BILATERAL | m1 | MINOR |
| Bm1, no row pins a root's place on the first span | MINOR | UNILATERAL | none (m5's mutant 2 is near it, see section 5) | |
| Bm2, no row pins the holder's ends or `endless` | MINOR | BILATERAL | m5 | MINOR |
| Bm3, no gap is read with a line first and a conic second | MINOR | BILATERAL | M1 | MAJOR |
| Bm4, line crossings refuse at `Interval`, ε 1e-12 | MINOR | UNILATERAL | none (n3 is near it) | |
| Bm5, "no caller asserts it" is not so for a sketch | MINOR | BILATERAL in part | m3, and m2 for the end | MINOR, MINOR |
| Bn1, an edge off its face; the square edge's `Tilt` | NOTE | BILATERAL | m4 and n2 | MINOR, NOTE |
| Bn2, `parted` changes no row | NOTE | BILATERAL | claim 12, mutant 10 | none given |
| Bn3, an end's precedence in `given` is unpinned | NOTE | BILATERAL | m5 | MINOR |
| Bn4, near a touch the two orders can name different ends | NOTE | UNILATERAL | none | |
| Bn5, `Charted::held` puts any plane under any key | NOTE | BILATERAL | m3, third bullet | MINOR |

B only within Bm5: an arc has two sources for its far vertex (`b` and `end`), and nothing compares them.

The bilateral findings come to **8 distinct defects**: the gap, the tilted short arc, the end checked by an assertion, asserted coplanarity, the edge off its face, the unpinned holder's ends, the square edge's `Tilt`, and the redundant `parted`. Severity differs on five: the gap (A MAJOR, B MINOR), the arc (A MINOR, B MAJOR), the edge off its face (A MINOR, B NOTE), `Charted::held` inside asserted coplanarity (A MINOR, B NOTE), and `parted` (A none, B NOTE).

### Style

| A | B | code |
|---|---|---|
| 1, `read_placed` is a second `pair_both` | 1 | BILATERAL |
| 2, the candidate's `point` has no stated owner | | UNILATERAL |
| 3, module docs did not follow the code | 2 and 3 | BILATERAL |
| 4, `Given` and `Slant::h` say one thing twice | 4 | BILATERAL |
| 5, tuples group arguments | 6 | BILATERAL |
| 6, `SketchSpan` and `InPlane` are one struct but for `edge` | | UNILATERAL |
| 7, the `Desync` arm states an invariant a type could hold | 9 | BILATERAL |
| 8, `turn_of` reads the sense off the number | | UNILATERAL |
| 9, two lowerings of a sketch segment | | UNILATERAL |
| 10, `given` matches a pair of options that always agree | 8 | BILATERAL |
| 11, `line_conic`'s sentence on `Given` | | UNILATERAL |
| 12, `a_root_whose_places_part_is_refused` tries one order | | UNILATERAL (the test side of M1; Bm3 does not mention the row) |
| | 5, a walk's row recorded by a door that never walks | UNILATERAL |
| | 7, `Chart::vector` repeats `Frame::in_plane` | UNILATERAL |
| | 10, `no_tilt_or_height_is_read` watches two names | UNILATERAL |
| | 11, `every_way` never varies a parameter's start | UNILATERAL |

B's twelfth style line says that nothing is owed, so it is not coded.

## 2. The unilateral findings

| finding | severity | class | demonstrated by execution |
|---|---|---|---|
| A n1 | NOTE | code (the base's, by A's own account) | yes, `arc_turns` |
| A n3 | NOTE | code (a loud refusal) | yes, counts from A's touch fuzz |
| A n4 | NOTE | doc | no |
| B Bm1 | MINOR | test-gap | yes, surviving mutant 2 |
| B Bm4 | MINOR | code (a loud refusal), and a claim in the PR body | yes, counted refusals against `meet` |
| B Bn4 | NOTE | code (B calls it the ends-first rule) | yes |

Unilateral parts of bilateral findings, not counted above:

| part | class | demonstrated |
|---|---|---|
| A M1, the circle-ellipse arm | code | yes |
| A m2, exact large arcs panic by rounding | code | yes |
| A m3, `on_record`'s key and span are not tied | contract-API | no |
| A m5, mutants 2, 9 and 13 | test-gap | yes |
| B Bm5, an arc's two far vertices | contract-API | no |

## 3. The tally

**No finding enters. Tally: A 0, B 0.**

| rule 6 | A M1 | B BM1 |
|---|---|---|
| (a) unilateral and MAJOR | **fails**: B raised it as Bm3, MINOR | **fails**: A raised it as m1, MINOR |
| (b) class | code | code |
| (c) dedup | one defect | one defect |
| (d) demonstrated | yes, measured wrong values | yes, measured wrong answers |
| (e) fair pair | nothing against it in the reports | the same |

Each MAJOR is left out by (a) alone. Rule 6 counts a finding as bilateral "at any severity", so neither defect would have gone unreported with one review. Each review did rate below MAJOR the defect that the other blocked on: that is a severity divergence, and it is recorded and not tallied.

On (e): both reports say that they saw nothing of the other, and neither reports an interruption. Whether the briefs were the same cannot be seen from here.

## 4. Counts

| | A | B |
|---|---|---|
| findings | 10 (1 MAJOR, 5 MINOR, 4 NOTE) | 11 (1 MAJOR, 5 MINOR, 5 NOTE) |
| bilateral | 7 (1 MAJOR, 5 MINOR, 1 NOTE) | 8 (1 MAJOR, 3 MINOR, 4 NOTE) |
| unilateral MAJOR | 0 | 0 |
| unilateral MINOR | 0 | 2 |
| unilateral NOTE | 3 | 1 |
| unilateral, demonstrated | 2 | 3 |
| unilateral, not demonstrated | 1 | 0 |
| style, bilateral | 6 of 12 | 7 of 11 |
| style, unilateral | 6 | 4 |

The bilateral counts differ because one finding can answer to two in the other report.

## 5. Where I was unsure

- **A m2 and Bm5**: I matched them on the end that only an assertion checks. If m2 is read as the rounding panic first, it is a unilateral MINOR of A, demonstrated.
- **Bm1 and A m5's mutant 2**: both say that a root's place is unpinned. A's is a place in the band's gap, on either span. B's is any place on the first span. I kept Bm1 unilateral.
- **Bm4 and A n3**: both are refusals at `Interval` and ε 1e-12, but of crossings on `PairGap` against touches on `TouchSpread` and `CoplanarSubTouch`. I took them as two defects.
- **Bn2**: A has it only in its claims table, with no severity. I read "never mentioned it at any severity" as not met, so it is bilateral.
- **Bn3**: matched to m5 as the same cause, though A's mutants are not the same edit.
- **Bn4**: A's claim 7 reports the same reading in both orders over 2,700 pairs near the band. That bears on it but does not raise it.
- **A n4's class**: doc, though it could be contract-API. It changes no count that matters.
- **A disagreement of fact, not settled here**: A says that the workspace keeps debug assertions in release, and B says that a release build is not loud. It bears on the severity of m1/BM1, and not on the coding.
