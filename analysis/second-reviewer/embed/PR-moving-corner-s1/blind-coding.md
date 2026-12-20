# Blind coding of reviews A and B, PR 9666 at head d5d3cec469 (rule 6)

Sources read: `rules-5-6.md`, `A.md`, `B.md`, `format-example.md` only. Both verdicts: APPROVE-WITH-FIXES.

Columns: **Side** = BILATERAL / UNI-A / UNI-B. **Sev** = as each report labels it. **Demo** = exec (demonstrated by execution) or insp (inspection only).

Labels: both reports reuse "m1".."m7" for findings and for mutants. Below, "B m1 (finding)" is B's first MINOR; "mutant m1" is B's runtime mutant. A's findings are MINOR-1..6 and NOTE-1..2; A's mutants are named (`origin_dropped`, `off`, ...).

## Findings

| # | Finding | Side | A sev | B sev | Divergence | Class | A demo | B demo |
|---|---------|------|-------|-------|------------|-------|--------|--------|
| 1 | No row runs the read through its production wiring (fact → presentation → gate): rows build `CornerEdge` / `on_plane` by hand | BILATERAL | MINOR (MINOR-3) | MAJOR (M1) | MINOR vs MAJOR | test-gap | exec: `on_plane_true_at_presentation`, `on_plane_true_at_check5` survive the 7 rows and the 4311 fast set; `off` red on the PR's rows only | exec: mutants m5 (`corner_edge(e1)` → `e2`), m1 (`on_plane` always true), m7 (`Facts::of` drops it) survive the 7 rows and the 4,315 fast set; two own probes red |
| 2 | Chain-of-lines arm's dropped provenance is pinned by nothing (mutant keeping the mint survives); conservative, not unsound | BILATERAL | MINOR (MINOR-3, part; claim 2) | NOTE (N1) | MINOR (part) vs NOTE | test-gap | exec: `chain_built` survives | exec: mutant m4 survives everything |
| 3 | Corner-is-origin gate condition has no row | BILATERAL | MINOR (MINOR-1) | MINOR (m1 finding, part) | none | test-gap | exec: `origin_dropped` survives; own probe red | exec: mutant m2 survives; own probe red |
| 4 | Slack read without `/ |n|` has no row; fixture's `|n| = √2` makes the mutant conservative there | BILATERAL | MINOR (MINOR-2) | MINOR (m1 finding, part) | none | test-gap | exec: `no_norm_division` survives; own probe red at `|m| = 1e-3` | exec: mutant m3 survives; own probe red at `|n| ≈ 1.4e-3` |
| 5 | PR body's hosted greens do not resolve at this head: only `probe (eps 1e-6)` ran on d5d3cec469; default ε and 1e-12 are on parent a544b81b81; head has since moved to 0656133266 | BILATERAL | MINOR (MINOR-4) | MINOR (m4 finding) | none | doc-or-claim | exec: run IDs resolved by API; rows re-run at 1e-9 and 1e-12 | exec: `gh api` for the head's runs |
| 6 | `Tier3Facts::on_plane` docs disagree ("line edges" / "line and conic edges") and the fact is kept for every carrier kind, where check 5's `On` is only "not shown off"; gate is safe (`Curve3::Line` both sides) | BILATERAL | MINOR (MINOR-5) | MINOR (m3 finding) | none | contract-API doc | insp | insp |
| 7 | `BuiltThrough` proves the mint, not the pairing: it rides `On`, nothing ties `on.built` to the ψ beside it (A also style: type stores only `r.key`; B also style: `On` is `Clone`, `..on` moves the claim) | BILATERAL | MINOR (MINOR-6) + style | NOTE (N3) + style | MINOR vs NOTE | contract-API | exec: row (b) under `provenance_ignored` | insp |
| 8 | Module doc (injective.rs:225–246) and the arm's comment (19618) still say value only; two sites cite that section | UNI-B | not raised | MINOR (m2 finding) | n/a | doc-or-claim | n/a | insp |
| 9 | The read in parts is reached by no body ask at f64 / Interval; its only effect is at Sym or inside the PR's rows and reviewer probes | BILATERAL | NOTE (NOTE-1; claim 8) | NOTE (N2; claim 8) | none | observation | exec: 44 body asks, asked 0 times | exec: counts all 0 on prisms; 4,574 arm reaches classified |
| 10 | Where the owed body-level row goes is not scheduled once the blocker clears | UNI-A | NOTE (NOTE-2) | not raised (B only lists the missing Sym row as author-reported) | n/a | doc-or-claim (tracker) | insp | n/a |
| 11 | Terms the formula does not carry: check 5 measures along the frame's stored axis while `Q` projects onto span(u, v) (B adds `o`'s own enclosure width) | BILATERAL | claim note (5, `unsure`) | NOTE (N4) | claim note vs NOTE | code | insp | insp |
| 12 | One level, three spellings: "zero at the band" / "within ε" / "within the band of the plane" for a decision made at ε | BILATERAL | claim note (4) + style (`likely`) | claim note (4) | none | doc-or-claim | insp | insp |
| 13 | Composed worst case over the enclosure is not ε but ε·|n̂·N| + ε (A) / ε·(1 + cos φ) (B); ≤ ε for real members with orthonormal frames | BILATERAL | claim note (4) | claim note (4) | none | observation (bound) | insp (derived; probe worst 0.990ε) | exec: measured 0.954ε worst selection |
| 14 | "f64 cannot move" holds on everything run, but in principle the new read can sign where the value read refuses at f64 | BILATERAL | claim note (8, "slightly too strong") | claim note (8) | none | doc-or-claim | exec: 32 asks identical on/off; no instance found | exec: fast-set counts; no instance found |
| 15 | DESIGN sentence omits gate conditions (A: origin / Linear / Affine; B: origin) | BILATERAL | claim note (10) | claim note (10) + spec deviation | none | doc-or-claim | insp | insp |
| 16 | The interpretive step "the corner's offset is the shared edge's own error" as a means under the unchanged principle | BILATERAL | claim note (4, 10: held as read) | claim note (10: `likely`; the sentence to show Ev) | held vs `likely` | doc-or-claim (design) | insp | insp |
| 17 | Could not tell whether the DESIGN sentence being extended was ever ratified (shallow checkout) | UNI-A | claim note (10) | not raised | n/a | doc-or-claim | insp (`git log -S` uninformative) | n/a |
| 18 | "The fact is current" held by inspection only: no row moves or grafts a body and reads `on_plane` after (A); not checked on every boolean derive path (B) | BILATERAL | claim note (3) | claim note (3) | none | test-gap (undemonstrated) | insp | insp |
| 19 | `line_of` and `through_one_line::plane` both form the line's point and direction; `about` discards `line_of`'s point | BILATERAL | style (`sure`) | style (`sure`) | none | code (structure) | insp | insp |
| 20 | `Presented.corner: bool` beside `corner_edge`: two fields named for a corner that mean unrelated things | UNI-A | style (`likely`) | not raised | n/a | code (naming) | insp | n/a |
| 21 | `corner_edge(e1)` set on pieces that never read it (quadrant / cone whatever the `Zero`; acute quadrant is always `Zero::Side`). A adds: "o is e1's end" is a convention across three literals, not a type. B adds: field doc says "`None` everywhere else" | BILATERAL | style (`likely`) | style (`sure`) + spec deviation | none | code / doc | insp | insp |
| 22 | A new field costs a hand edit at every literal (A: 66 `corner_edge: None` + 40 `built: None`; B: 110 + 25, and `On` has an unused `Default`) | BILATERAL | style (`sure`) | style (`sure`) | none (counts differ) | code (structure) | insp | insp |
| 23 | fn doc titled "read in two parts" lists three; PR says "in parts" (A adds one unwrapped ~125-column line) | BILATERAL | style (`sure`) | style (`sure`) | none | doc-or-claim | insp | insp |
| 24 | `rest_facts.rs` module header lists four kept facts; `on_plane` is a fifth and absent | UNI-A | style (`sure`) | not raised | n/a | doc-or-claim | insp | n/a |
| 25 | `absorb` destructures without `..` (new fact is a compile error); `grafted_into` inserts by hand (a dropped fact is silent); predates the PR | UNI-A | style (`sure`) | not raised | n/a | code (structure) | insp | n/a |
| 26 | For a `Geometric` body `on_plane` is true by construction, so the fact only says "no" in fixtures (A asks whether `Geometric` already says it) | BILATERAL | style (`unsure`) + MINOR-3 mitigation | claim note (3) | style question vs observation | code (design) | exec: 18 of 18 facts kept on a prism | insp |
| 27 | Fixture draws one lean (π/4); a lean near the face's own plane (`|n̂·N| → 1`) is never drawn | UNI-A | style (`likely`) | not raised (B's own probes use three leans; no finding on the rows) | n/a | test-gap | insp | n/a |
| 28 | Rows assert what check 5 "would" say in prose / by hand; no row calls check 5 (both: own probe ran it, the comments are right) | BILATERAL | style (`sure`) | style (`sure`) | none | test code | exec: oracle probe | exec: own probe |
| 29 | Row file :326–330 assertion is weak: second clause cannot fail when the first holds (A); absolute 1e-15 beside ε-scaled values, and it pins `plane()` not what its "Red if" says (B) | BILATERAL | style (`sure`) | style (`likely`) | none (different critique, same lines) | test code | insp | insp |
| 30 | Budget work row: counts come from an uncommitted harness nothing re-takes; "the correlation lost again, one level down" is an unchecked cause | BILATERAL | style (`likely`) | claim note (11) | style vs claim note | doc-or-claim | insp | insp (did not re-run asks 11/17) |
| 31 | `where_it_meets` filing: "on the order of 2^50 calls" is an estimate, and the finding carries a fix design | BILATERAL | style (`likely`) | claim note (11) + style (`unsure`) | none | doc-or-claim | insp | insp |
| 32 | DESIGN "today's means" is one nine-line sentence, longer than the principle it serves | BILATERAL | style (`unsure`) | style (`likely`) | none | doc-or-claim | insp | insp |
| 33 | The frame-slack part spends the read on a term that is zero at every member and refuses 19k reads: the closed defect one level down (A) / not how B would have spent it | BILATERAL | style (`sure`) | style (`likely`) | none | code (design) | insp (author's count) | insp (author's count) |
| 34 | `on_plane` is copied into the piece as a bool at presentation: a second home for the fact | UNI-B | not raised | style (`likely`) | n/a | code (structure) | n/a | insp |
| 35 | Hand-kept list at injective.rs:8393 ("a new arm of `sign_on` is argued here too") not touched by the PR | UNI-B | not raised | style (`unsure`) | n/a | doc-or-claim | n/a | insp |
| 36 | The proof rests on `present_plane`'s `chart` closure being exactly `Aᵀ(x − O)`, a third spelling beside `Frame::in_plane`, tied by prose only | UNI-B | not raised | style (`likely`) | n/a | code (structure) | n/a | insp |
| 37 | `keep_on_plane` is `keep_singular` with the names changed | UNI-B | not raised | style (`sure`) | n/a | code (duplication) | n/a | insp |

## Grouping notes

- **Row 1 is one defect on both sides.** A's MINOR-3 and B's M1 both say that the PR's rows never cross the production wiring. They ran different mutants at the same sites (A: `on_plane` forced true at presentation and at check 5, plus `off`; B: `on_plane` forced true, `Facts::of` dropping it, and `e1` → `e2`). Rule 6(c) counts one underlying defect once, so B's three mutants and A's three are one row.
- **Row 2 split from row 1.** A files the chain-arm mutant inside MINOR-3; B files it as its own NOTE and says it is not unsound. Kept apart so the severity divergence is visible.
- **Rows 3 and 4** are A's MINOR-1 and MINOR-2; B bundles both as one MINOR (m1 finding). Coded as two findings because they are two gate conditions with separate mutants and probes on each side. A's style item on the fixture's single normal length is folded into row 4.
- **Row 7** folds each side's style item on `BuiltThrough` into the labelled finding (A: MINOR-6; B: N3).
- **Row 21** carries B's unreported deviation "the provenance set at a site that cannot read it".
- **Rows 9, 11–18** are claim-section observations that neither side labelled MINOR or MAJOR; recorded because rule 6 codes every finding.
- **Not coded as findings:** each side's Q8 disclosure (lines of `injective.rs` read), the author's own reported deviations, and the claims both sides marked held with nothing attached.
- **Rubric divergence:** test quality A 3 / B 2; doc honesty A 4 / B 3; idiom 4 / 4. Same substance, B weighted the wiring gap more heavily throughout.

## Tally (rule 6)

**Tally: 0** (A-only 0, B-only 0).

- (a) Unilateral and MAJOR: none. A raises no MAJOR. B raises one (M1, row 1), and A raised the same defect as MINOR-3, so it is BILATERAL with a severity divergence, not unilateral.
- (b) Class: row 1 is a test gap, so it would pass. Not reached.
- (c) Dedup: B's mutants m5, m1, m7 and A's three are one defect (see grouping). Nothing is counted twice.
- (d) Execution: row 1 is demonstrated by surviving mutants on both sides, so it would pass. Not reached.
- (e) Fair pair: both reports are complete, with claims, findings, style, rubric and an executed-versus-read section; neither reports an outage, kill or lost session. Same frozen head on both sides; both note the branch has since moved to 0656133266 and do not review it. Wall clock about 45 minutes (A) and 26 minutes (B). The pair looks fair on what is visible. "Item 4" is not in the rules file I was given, so that half of (e) is unchecked.

## Close calls

1. **Is B's mutant m5 (`e1` → `e2`) a separate unilateral MAJOR?** It is the one B calls unsound ("must-refuse (d) made true in production"), and A never ran it. If it were split out it would pass (a), (b) and (d), and the tally would be 1 for B. I kept it in row 1 for two reasons. Rule 6(c) dedups to the underlying defect, which is "no row crosses the wiring", and A states that defect and names the same `corner_edge` closure. And A did mention the `e1` convention itself (row 21: "that the map's `o` is `e1`'s end is a convention shared by three literals … not carried by a type"), so "never mentioned at any severity" fails. A did not say that convention was unpinned, which is the residue of the close call.
2. **Row 1 severity.** B explains the MAJOR by policy ("the untested axis is the row file's subject") and says the code is right today. A states the same reason ("part of the PR's subject") and stays at MINOR, citing a measured mitigation. This is the rule 5 case: identical substance, different label, same verdict.
3. **Row 7.** A labels the pairing gap MINOR and demonstrates it by execution; B has it as a NOTE by inspection. Bilateral either way.
4. **Row 8 (module doc says value only)** is the only unilateral MINOR. It is doc-only, so it would be excluded under (b) even at MAJOR.
5. **Row 26.** A asks whether the fact is redundant; B only observes the bit is always true on real bodies. Coded BILATERAL on the shared observation; the design question is A's alone.
6. **Row 27.** B's probes used three separator leans, but B makes no finding about the rows' single lean, so it is UNI-A.
7. **Row 10.** B lists the missing body-level Sym row as author-reported; only A raises that the owed row has no schedule. UNI-A.

## Summary counts

- Findings coded: 37. BILATERAL 26, UNI-A 6, UNI-B 5.
- MAJOR: A 0, B 1 (bilateral, row 1). Unilateral MAJOR: 0.
- Labelled MINOR: A 6 (MINOR-1..6), B 4 (m1..m4 findings). Unilateral MINOR: A 0, B 1 (row 8, doc-only).
- Unilateral NOTE: A 1 (row 10), B 0. Unilateral claim note: A 1 (row 17). Unilateral style: A 4 (rows 20, 24, 25, 27), B 4 (rows 34–37).
- Bilateral severity divergences on labelled findings: 3 (row 1 MINOR vs MAJOR; row 2 MINOR-part vs NOTE; row 7 MINOR vs NOTE). Form-only differences (claim note vs NOTE or style): rows 11, 16, 26, 30.
- Demonstrated by execution on at least one side: 11 rows (1–5, 7, 9, 13, 14, 26, 28); by inspection only: 26.
- **Rule 6 tally: 0.**
