# Blind coding, 10503

## 1. Bilateral

| # | A's label | B's label | Finding | Class | Severity A / B | Demonstrated A / B |
|---|---|---|---|---|---|---|
| 1 | M1 (claims 5, 8) | M1 (claims 5, 8), S7 | A leaf certifies over members that build another body: a glued pair stands at witness and leaf, members' boxes miss; the change widens it and the filed rows miss this direction | code | MAJOR / MAJOR | exec / exec |
| 2 | m2 (claim 3), Design | m2 (claim 3) | Clear is answered where a section refused or nothing was decided (`glue.rs`, `node.rs`) | code | MINOR / MINOR | insp / exec |
| 3 | Style 3 | S5 | Clear inferred by testing lists for emptiness (`nary::judged_read` and others) | code | style / style | insp / insp |
| 4 | m3 | Ratings, "What I ran" | Many of the searches have no test pinning their standing answers | test-gap | MINOR / NOTE | exec / exec |
| 5 | m4 | n3 | `Kept` passes an always-true `agree`, so held values are never compared | code | MINOR / NOTE | insp / insp |
| 6 | n1 | n4 | Hosted CI skipped every job on this head (draft) | none fits | NOTE / NOTE | insp / insp |
| 7 | n2 | n2 | `OperandAxes` gives an escalation to the first asker only | code | NOTE / NOTE | insp / insp |
| 8 | n4 | claim 7 | 23 draws still part, all `SplitOrderRead::OrderU` sign turns | doc | NOTE / NOTE | exec / exec |
| 9 | Style 1 | S1 | `sweep_direction`'s body is a 700-line closure inside `read_candidate` | none fits | style / style | insp / insp |
| 10 | Style 2 | S2 | The "a refusal stands" adapter is written out seven or eight times | contract-API | style / style | insp / insp |
| 11 | Style 4, Design | S3, Design | `Kept`, `ChartCache` and `SelectionInfinity` are three holders of one idea; nothing enforces `Kept` | contract-API | style / style | insp / insp |
| 12 | Style 7 | S8 | `fragments.next().unwrap_or(usize::MAX)`: odd counter, colliding fallback | code | style / style | insp / insp |
| 13 | Style 9 | n1, S4 | Why a clear pair (B: its kept `LineSides`) is harmless is argued in prose and enforced by nothing | contract-API | style / NOTE | insp / insp |
| 14 | Departures | S11 | The door-shut 49 of 64 was measured once and is not pinned | test-gap | NOTE / style | insp / insp |
| 15 | claim 7 | claim 7 | The escalation rule in the draw comparison is still the harness's copy | test-gap | NOTE / NOTE | insp / insp |

## 2. Unilateral

### A only

| # | A's label | B's label | Finding | Class | Severity A / B | Demonstrated A / B |
|---|---|---|---|---|---|---|
| 16 | m1 (claim 1), Departures | - | N-ary intersect of members standing apart still parts; neither stated nor filed | code | MINOR / - | exec / - |
| 17 | n3 | - | Other leaves still part, mostly at `topo::LinkRead`, with no tracker row | code | NOTE / - | exec / - |
| 18 | Style 5 | - | `Kept::get` takes the reading again on every ask from the other scope and keeps nothing | code | style / - | insp / - |
| 19 | Style 6 | - | `section_table.rs:31` says every ask leaves its decisions, but `germ_foot` does not | doc | style / - | insp / - |
| 20 | Style 8 | - | Tuples made to stay under an argument count; place threaded by hand | none fits | style / - | insp / - |
| 21 | Style 10 | - | The glue row says "an empty slot", but a clear pair pushes none | doc | style / - | insp / - |
| 22 | Style 11 | - | `face_boundary_meets` skips isolated vertices (older than the change) | code | style / - | insp / - |

### B only

| # | A's label | B's label | Finding | Class | Severity A / B | Demonstrated A / B |
|---|---|---|---|---|---|---|
| 23 | - | m1 | Node record grows up to 40 times: a pair's whole march is replayed on every ask; not stated | code | - / MINOR | - / exec |
| 24 | - | m3 | The body's "same record" check covers prisms only; curved operands do change an outcome | doc | - / MINOR | - / exec |
| 25 | - | Departures | ±0.4 leaves an acceptance line unmet and the body does not call it a departure | doc | - / NOTE | - / insp |
| 26 | - | S6 | `a_unions_slide_sweep_…` now accepts either of two searches at all places | test-gap | - / style | - / insp |
| 27 | - | S9 | `CandidateRead::of` is new, yet three sites spell it by hand | none fits | - / style | - / insp |
| 28 | - | S10 | `walk_pairs` returns passing pairs that only test reports use | contract-API | - / style | - / insp |

## 3. Counts

- Bilateral: 15. By severity A / B: MAJOR/MAJOR 1, MINOR/MINOR 1, MINOR/NOTE 2, NOTE/NOTE 4, NOTE/style 1, style/NOTE 1, style/style 5.
- Unilateral to A: 7. MAJOR 0, MINOR 1, NOTE 1, style 5.
- Unilateral to B: 6. MAJOR 0, MINOR 2, NOTE 1, style 3.
- Total: 28 distinct findings.

## 4. Tally candidates

None. The only MAJOR in either report is #1, which is bilateral.

## 5. Doubtful calls

- #1: A's inspection-only guess that `bool_section_pairs` has the same hole is folded in, not counted alone.
- #3: overlaps #2 at `glue.rs`; kept apart because both reports separately raise the `nary` emptiness test.
- #4: B says it only in passing (ratings and run list), so its severity is read as NOTE.
- #8: B states the fact in a claim without calling it a fault; A asks for a sentence in the body.
- #11: "nothing enforces `Kept`" (both Design sections) is folded into the three-holders point.
- #13: A's point is about 16 sites in general and B's about `LineSides`; A mentions `LineSides` only as held. Splitting would give one style unilateral to A and one NOTE unilateral to B.
- #14, #15: remarks in A's departures or both claims sections with no stated severity, read as NOTE.
- #18 / #23: both concern `Kept::get`'s cost per ask, but one is retaking the reading across scopes and the other is replayed record growth. Merging would give one bilateral, style / MINOR.
- #25: B's departures section gives no severity; read as NOTE.
