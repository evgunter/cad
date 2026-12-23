# Correspondence coding: reviews A and B of PR 10015 at 2ce089beac

Instrument: RULES.md, items (a) to (e). "Passing" means the other review states the same point only in its claims, spec-deviation or run section. The coder checked cited code by reading and re-ran nothing; DEMONSTRATED records what the review reports having executed.

## 1. Findings

### Review A

| id | what it says | correspondence | class | evidence |
| --- | --- | --- | --- | --- |
| A-MAJOR-1 | Most marked sites have no row that fails when the mark is removed; removing the kept-plane mark gives a false proof | BILATERAL: B-MINOR-4 (MAJOR vs MINOR) | test-gap | DEMONSTRATED |
| A-MINOR-2 | `settle`'s two guards cover for each other; neither is pinned alone | BILATERAL: B-MINOR-3 (same severity), also B-S3 | test-gap | DEMONSTRATED |
| A-MINOR-3 | The two fast wall rows are red at head, so they cannot show a wall regression; a MarginIdentity bypass survives the fast rows | UNILATERAL (close, see 4) | test-gap | DEMONSTRATED |
| A-MINOR-4 | Claim 1 holds only at marked sites; the PR's own filed unmarked forms (offset edge/corner, loft corner, revolve vertex) are ranked P3 | BILATERAL, passing: B "Spec deviations" names loft corner and offset held edge as reported gaps (MINOR vs unrated) | code | inspection |
| A-MINOR-5 | Marks are lost at lane exits (`opaque`, `from_f64` start at `NONE`); no work row | BILATERAL: B-NOTE-7 (MINOR vs NOTE); also B claim 5 | code | inspection |
| A-MINOR-6 | Nothing makes a new construction mark; the site list is a hand census | BILATERAL: B-S1 (MINOR vs style); also B claim 11 | contract-API | inspection |
| A-NOTE-7 | Claim 2 holds where pushed | BILATERAL, passing: B claim 2 | claim | DEMONSTRATED |
| A-NOTE-8 | Rung 1 holds on the mated annulus; no PR row pins it | BILATERAL, passing: B claim 4 (same scene and refusal; B does not note the missing row) | claim | DEMONSTRATED |
| A-NOTE-9 | Margin-rung rows reach the marks | BILATERAL, passing: B-MINOR-2 (fillet row unproven "through its margin"), B claim 8 | claim | DEMONSTRATED |
| A-NOTE-10 | Sizes of `Sym` and `Rests`; the field sits in padding; no comparison or hash changes | UNILATERAL | claim | DEMONSTRATED |
| A-NOTE-11 | `ApexEnd`'s Zero is not in the horn mark; `meeting` keeps one operand's rests; `intern` keeps an arbitrary enclosure | UNILATERAL | code | inspection |
| A-NOTE-12 | PR body's "a half turn marks both caps" is true only where the profile touches the axis | UNILATERAL | doc | inspection |
| A-S-Q6 | Lane-exit loss is disclosed but has no tracked row | BILATERAL: B-NOTE-7 (duplicate of A-MINOR-5) | doc | inspection |
| A-S-Q3 | `resting_on` is spelled four ways | UNILATERAL | code | inspection |
| A-S-Q2 | Plane and sphere marked whole, cylinder on radius only; argued in the body, not at the sites | UNILATERAL (close, see 4) | doc | inspection |
| A-S-Q7 | Four new door rows take about 100 s on the default tier | UNILATERAL | test-gap (nearest; it is test cost) | DEMONSTRATED (measured) |
| A-S-Q1/Q4/Q8 | Prose greps clean | not a finding; not counted | - | - |

### Review B

| id | what it says | correspondence | class | evidence |
| --- | --- | --- | --- | --- |
| B-MAJOR-1 | `cosurface` (`sweep/src/swept.rs:1243`) merges two arcs into one wall on a Zero it neither marks nor returns; false proof at a = b, 2 solids at b = 0.49 | UNILATERAL | code | DEMONSTRATED (measured wrong value) |
| B-MINOR-2 | `Standing::of` reads carriers for two relations and face cells only, narrower than DESIGN | UNILATERAL | contract-API | inspection |
| B-MINOR-3 | Neither half of `settle`'s conjunction is pinned | BILATERAL: A-MINOR-2 (same severity) | test-gap | DEMONSTRATED |
| B-MINOR-4 | Most marked sites have no row | BILATERAL: A-MAJOR-1 (MINOR vs MAJOR) | test-gap | DEMONSTRATED |
| B-MINOR-5 | EX3 exempts refusing gates, narrowing the ratified sentence; needs Ev | BILATERAL, passing: A "Spec deviations" (MINOR vs unrated) | doc | inspection |
| B-NOTE-6 | `wire.rs:2539` takes `Revolution::Full` on an unmarked, unlisted Zero | UNILATERAL | code | inspection |
| B-NOTE-7 | `extrude.rs` `spelled` replaces a proved zero with `T::zero()`, dropping its marks | BILATERAL: A-MINOR-5 (NOTE vs MINOR) | code | inspection |
| B-S1 | A `bool` from a decided Zero loses the mark; a new construction learns to mark only from prose | BILATERAL: A-MINOR-6 (style vs MINOR) | contract-API | inspection |
| B-S2 | PR body overstates the sweep's completeness; `cosurface` is absent | UNILATERAL (traces to B-MAJOR-1) | claim | inspection |
| B-S3 | `settle`'s doc claims one conjunction that no test separates | BILATERAL: A-MINOR-2 (duplicate of B-MINOR-3) | test-gap | DEMONSTRATED (by B-MINOR-3's mutants) |
| B-S4 | `scalar_lift.rs:348`: `Radius` impl took `Frame`'s doc line | UNILATERAL | doc | inspection |
| B-S5 | `leg.rs:129`: grafted sentence fragment | UNILATERAL | doc | inspection |
| B-S6 | `(sign == Zero).then_some(margin)` repeated by hand, unnamed | UNILATERAL (close, see 4) | code | inspection |
| B-S7 | `cosurface` doc says "identical-by-construction"; the test is by value | UNILATERAL (traces to B-MAJOR-1's site) | doc | inspection |
| B-S8 | Unmarked refusing gates are disclosed but not scheduled for a ruling | BILATERAL, passing: A "Spec deviations" (duplicate of B-MINOR-5) | doc | inspection |

## 2. Tally

**One finding enters: B-MAJOR-1.**
(a) unilateral MAJOR: yes, A never mentions `cosurface`, the arc merge or the site. (b) class code: yes. (c) one defect; the revolve scene, B-S2 and B-S7 fold into it. (d) demonstrated by a measured wrong value: yes. (e) fair pair: yes, as given.

**MAJOR not entering: A-MAJOR-1.** Fails (a): bilateral with B-MINOR-4. It meets (b) to (e).

By direction: raised by B and missed by A, 1. Raised by A and missed by B, 0.

## 3. Counts

Bilateral pairs, after folding duplicates: **9**.
- Finding to finding, 4: A-MAJOR-1/B-MINOR-4; A-MINOR-2/B-MINOR-3 (+B-S3); A-MINOR-5 (+A-S-Q6)/B-NOTE-7; A-MINOR-6/B-S1.
- Finding to passing mention, 5: A-MINOR-4, A-NOTE-7, A-NOTE-8, A-NOTE-9 (in B); B-MINOR-5 (+B-S8) (in A).

| unilateral | MAJOR | MINOR | NOTE | style | total |
| --- | --- | --- | --- | --- | --- |
| A only | 0 | 1 (A-MINOR-3) | 3 (10, 11, 12) | 3 (Q2, Q3, Q7) | 7 |
| B only | 1 (B-MAJOR-1) | 1 (B-MINOR-2) | 1 (B-NOTE-6) | 5 (S2, S4, S5, S6, S7) | 8 |

## 4. Close calls

Rule used throughout: a passing mention counts when it states the same defect or point, not when it only names the same object.

- **B-MAJOR-1 unilateral.** A-MINOR-4 says claim 1 fails at unmarked sites, but lists only the forms the PR files; `cosurface` is not among them. A's claim 3 says it sampled extrude's Zero arms and found them "refusing gates or marked", which is the opposite of this finding.
- **B-MAJOR-1 inherited.** B says `swept.rs` is outside the PR's diff. The instrument has no in-diff condition, so it still counts. B did not check that marking the site turns its row green; (d) needs only the measured wrong value.
- **A-MAJOR-1 bilateral.** A alone shows the kept-plane mark is load-bearing. B lists that same site as never reached, so it is one defect with a severity divergence.
- **A-MINOR-3 unilateral.** B reports the two rows as red and skips them, but never says they therefore pin nothing. Coded on redness alone it would be bilateral, and A-only MINORs would be 0.
- **A-MINOR-4 bilateral.** B names the same gaps as reported by the PR, but does not dispute their priority.
- **A-MINOR-5 / B-NOTE-7 bilateral.** B-NOTE-7 is one instance of A's general lane exit. A says it found no such exit in sweep; B names a candidate there, without a false proof.
- **A-NOTE-9 bilateral.** The weakest match: the scenes differ and only the point (a margin carries its marks) is shared.
- **A-S-Q2 unilateral.** B mentions the unmarked cylinder axis as a reported deviation, not that the sites fail to explain it.
- **A-S-Q3 / B-S6 unilateral each.** Both concern repeated spellings, but of different operations (attaching a mark; keeping the margin of a Zero).
- **B-NOTE-6 unilateral.** A's general statement that its Zero-arm audit was partial names no such arm.
- **Differing mutant results, not a coding matter.** `settle` always Ok reddens nothing in A's fast set and 5 of 63 rows in B's run; B's set also holds the rows A ran separately as slow.
