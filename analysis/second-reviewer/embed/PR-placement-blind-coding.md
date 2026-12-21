# Blind coding of reviews A and B, PR 9713 at head 2b81a56124 (rule 6)

Sources read: `rules-5-6.md`, `A.md`, `B.md`, `format-example.md` only. Both verdicts: APPROVE-WITH-FIXES. A raises one MAJOR (M1); B raises none ("No MAJOR"). Rubrics agree: 3 / 2 / 3 on both sides.

Columns: **Side** = BILATERAL / UNI-A / UNI-B. **Sev** = as each report labels it. **Demo** = exec (demonstrated by execution) or insp (inspection only).

## Findings

| # | Finding | Side | A sev | B sev | Divergence | Class | A demo | B demo |
|---|---------|------|-------|-------|------------|-------|--------|--------|
| 1 | `run.high()` for `run.low()` in step 1 of `near_region_lifted` survives every committed row | BILATERAL | MAJOR (M1, `high`) | MINOR (3, `M_HIGH`) | **MAJOR vs MINOR** | test-gap | exec: mutant survives unit rows, lib ci and `tests/all` ci; own fuzz then reads 20 wrong `Clear`s | exec: mutant survives; own `probe_placement_shapes` red on it (three rows) |
| 2 | The three gates of `by_projection` (plane gate, `as_line()?`, the two motion gates) are held by no row: `noplane`, `noline`, `posed` survive | UNI-A | MAJOR (M1, part) | not raised (claim 5 reads the gates as held; never says they are unpinned) | n/a | test-gap | exec for survival only; A states the gates are "load-bearing BY-INSPECTION", with no probe red on any of the three | n/a |
| 3 | `Near` / `near_region_lifted` places a set that lies on both sides of the trim; the doc's connectivity claim needs a premise nothing checks. Unreachable from the one caller | BILATERAL | MINOR (m1); claim 3 falsified for the type | MINOR (1); claim 3 falsified for `Near` | none | contract-API | exec: red probe (half circle, `Inside` from one station, `Outside` from the other) | exec: red probe (arc answers `Outside`; a straight piece row too) |
| 4 | `off` dropped (`within = near.within`) survives every committed row | BILATERAL | MINOR (m2, `nooff`) | MINOR (3, `M_NOOFF`) | none (A: survives its fuzz too; B: own probe goes red) | test-gap | exec: mutant survives, fuzz included | exec: mutant survives; own probe red |
| 5 | No hull branch survives; no committed row reaches the hull branch or a `PartAt::Point` | BILATERAL | MINOR (m2, `nohull`) | MINOR (3, `M_NOHULL`) | none | test-gap | exec: mutant survives; clears fall 683→401 in fuzz | exec: mutant survives; trace shows 0 asks reach the branch |
| 6 | `Outside` on `OnEdge`/`OnVertex` survives; the arm is unreachable after step 1 | BILATERAL | MINOR (m2, `onedge`) | MINOR (3, `M_ONEDGE`) | none | test-gap | exec: mutant survives everything | exec: mutant survives, own probe too |
| 7 | `by_projection` asked without the `past_the_band(trim_low)` gate survives (`M_NOGATE`) | UNI-B | not raised as a mutant (style item on the doc only, row 24) | MINOR (3) | n/a | test-gap | n/a | exec: mutant survives |
| 8 | The neck row's "Red where" names a projection failure the row cannot see | BILATERAL | MINOR (m3) | MINOR (3, last bullet) + style | none | doc-or-claim (test-gap behind it) | exec: four mutants leave neck and pyramid rows green | exec: trace shows zero projection asks at f64 |
| 9 | The stand-down is wider than its cause: f64 passes at 1e-12 and is stood down too | BILATERAL | MINOR (m4) | MINOR (2, part) | none | test-gap | exec: f64 row passes with the stand-down lifted | exec: f64 green at 1e-12, 1e-11, 1e-10 |
| 10 | The stand-down's bound is wrong: the pyramid row is red at ε = 1e-10 on the frozen binary (Interval, s = 1e-6); the limit is s·ε ≲ 1e-16, not the one point filed; the CI sweep does not see it | UNI-B | not raised (claim 8: "Held, measured … the P3 row says what I measured") | MINOR (2, part); claim 8 "bound FALSIFIED" | n/a (A holds the claim B falsifies) | test-gap + claim | n/a (A measured one point only) | exec: red row at head; trace of the normal's width |
| 11 | The author's mutants M4, P1, P2 are defined nowhere and were not re-run | BILATERAL | MINOR (m5) | MINOR (4) | none | doc-or-claim | insp | insp |
| 12 | Three sets of timings for the same rows (nextest comment, PR body, measured) | BILATERAL | MINOR (m6) | MINOR (5) | none | doc-or-claim | exec: measured | exec: measured |
| 13 | The P3 row's pointers: line numbers off, and two patches on the implementer's box nobody else can open | UNI-A | MINOR (m7) | not raised | n/a | doc-or-claim | insp | n/a |
| 14 | `by_projection`'s `Clear` is strictly `trim_low` less the stop's error, not "at least `trim_low`"; same as `by_placement` on main | BILATERAL | NOTE (n1, `unsure`) | NOTE (under claim 1) | none | code / doc | insp | insp |
| 15 | Two stubs answer `Near` with `Inside`, not one as the brief says | BILATERAL | NOTE (n2) | claim note (5) | none | observation | insp | insp |
| 16 | `tests/all` + lib ci counts 5504 against the PR body's 5539 | UNI-A | NOTE (n3) | not raised | n/a | doc-or-claim | exec: measured | n/a |
| 17 | The stored normal is taken as exactly unit; computed feet stand `h·δ` off the plane | BILATERAL | claim note (2), stated as a kernel-wide assumption | NOTE (claim 2), could not turn it into a verdict | none | code | insp | insp |
| 18 | "Reads the sentence directly" is overstated: the unit is a new means beside the sentence | UNI-B | not raised (claim 7: "Held, likely … the sentence read directly") | NOTE (claim 7) | n/a (A holds the claim B disputes) | doc-or-claim | n/a | insp |
| 19 | The closed row says 4 rests "at s = 1e-6"; with the projection off it is 4 at s = 1e-5 too | UNI-B | not raised | NOTE | n/a | doc-or-claim | n/a | exec: `M_NOPROJ` run |
| 20 | Production part asks and the wholeness search now take this path; cost on `Inside`/`Undecided` unmeasured | BILATERAL | style (`unsure`) | style (`unsure`) + claim note (6) | none | code (cost) | insp | insp |
| 21 | Foot-to-station idiom written three times in `part_distance.rs` | BILATERAL | style | style | none | code (structure) | insp | insp |
| 22 | The quarter-of-the-reach rule has two homes | BILATERAL | style | style | none | code (structure) | insp | insp |
| 23 | The tail of `near_region_lifted` copies `cell_region_lifted`'s | BILATERAL | style | style | none | code (structure) | insp | insp |
| 24 | `by_projection`'s doc opens on `trim_low`, not a parameter; its premise lives in the caller | BILATERAL | style | style | none | doc-or-claim | insp | insp |
| 25 | A `Ball` is built whose centre nothing reads, to carry a reach | BILATERAL | style | style | none | code (structure) | insp | insp |
| 26 | The square row's stub re-derives a crossing test, so the row never runs `near_region_lifted` | BILATERAL | style (`sure`) | style (`likely`) | none | test-gap | insp | insp |
| 27 | Stubs answer `Near` with `Undecided` and say nothing at the arm | BILATERAL | style | style | none | test code | insp | insp |
| 28 | `RegionAsk` lost `Copy` for a boxed arm | BILATERAL | style (`unsure`) | style (`unsure`) | none | code | insp | insp |
| 29 | `NEAR_CUTS = 64` has no row varying it and no reason | BILATERAL | style (`unsure`) | style (`unsure`) | none | code | insp | insp |
| 30 | Two placements tried one after the other with different margins; unclear what `by_placement` still decides | UNI-A | style (`likely`) | not raised | n/a | code (structure) | insp | n/a |
| 31 | `cell_region.rs` module doc describes cells only | UNI-A | style | not raised | n/a | doc-or-claim | insp | n/a |
| 32 | Chart coordinates of a top-face point written twice in one test module | UNI-A | style | not raised | n/a | test code | insp | n/a |
| 33 | `near_region_lifted` is general over curved carriers and pieces; the `Bounded` arm has no row | UNI-B | not raised | style (`likely`) | n/a | test-gap / code | n/a | insp |
| 34 | `docs/predicate-dimension-audit.md` has no line for `cell_region_near_gap` | UNI-B | not raised | style (`unsure`) | n/a | doc-or-claim | n/a | insp |
| 35 | Recourse roster red only on PR 9654's two names | BILATERAL | claim note (10) | NOTE | none | observation | exec | exec |

## Tally (criteria a–e)

**Tally count: 0.**

Only rows 1 and 2 are raised as MAJOR by either side, so they are the only candidates. Every other row fails (a) on severity.

- **Row 1 (`high` for `low`) does not enter: it fails (a).** It is the only M1 mutant A shows yielding wrong `Clear`s, and B raises the same mutant on the same line, also showing wrong answers with its own probe. B files it MINOR and names it in its rubric ("among them `high` for `low` in the soundness step"). The defect is bilateral with a MAJOR-vs-MINOR divergence, which rule 6 records but does not tally.
- **Row 2 (the three gate mutants) does not enter: it fails (d).** B never mentions these pins at any severity, so the row passes (a) if it is a separate defect, and it passes (b). But A demonstrates only that the mutants survive. A says in terms that the gates are "load-bearing BY-INSPECTION", and no probe, fuzz case or measured value goes red under any of the three. Rule (d) asks for a surviving mutant gone red.
- **Dedup (c).** A files rows 1 and 2 as one finding and calls M1 and m2 "one class". Read as one underlying defect (the unit's soundness lines lack pins), all of M1 is bilateral, since B reports the same gap at MINOR through `M_HIGH`, `M_NOOFF`, `M_NOHULL`, `M_ONEDGE` and `M_NOGATE`. Read as separate defects, row 2 is unilateral but undemonstrated. The count is 0 on either reading.
- **Rows 7 and 10 are the nearest B-side candidates and fail (a): B labels both MINOR.** Row 10 is a red row at the frozen head, demonstrated by execution, that A's claim 8 holds as measured. It is recorded as the strongest unilateral finding of the pair.
- **Fair pair (e).** Neither report shows an interruption or truncation; both end with their execution logs. Item 4 is not in the files I was given, so I could not check it. It does not change a count of 0.

Unilateral MINORs recorded: A→B one (row 13); B→A two (rows 7, 10). Unilateral NOTE and style items: A four (16, 30, 31, 32); B four (18, 19, 33, 34).

One adjacency I coded as separate: B's rows 3 and 33 say the callee is unsound or unexercised for curved and off-carrier pieces, "unreachable today" because the caller hands a segment of a plane. That leans on the gates of row 2, but B never says those gates are unpinned.
