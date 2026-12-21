# Blind coding of reviews A and B, PR 9706 at head 29f5b00cba (rule 6)

Sources read: `rules-5-6.md`, `A.md`, `B.md`, `format-example.md` only. Both verdicts: APPROVE-WITH-FIXES. A: no MAJOR. B: one MAJOR (M1).

Columns: **Side** = BILATERAL / UNI-A / UNI-B. **Sev** = as each report labels it. **Demo** = exec (demonstrated by execution) or insp (inspection only).

## Findings

| # | Finding | Side | A sev | B sev | Divergence | Class | A demo | B demo |
|---|---------|------|-------|-------|------------|-------|--------|--------|
| 1 | The production chain into the composed read is pinned by no committed row: rows hand-build records with `Recorded::stated` and hand-write `end_pins`; nothing reads `Certificate::ends` → tier 3 → `Facts::of` → `Facts::pin` → `two_edges` → `planes_through`; no body row reaches the read. Shared mutant: `Facts::pin` returning the other end's pin survives (A `pin_swap`, B `R7`). B adds five more survivors A did not build: `R6` (tier 3 keeps no pins), `R8` (`Facts::of` drops pins), `R9` (`Certificate.ends` swapped), `R11` (`planes_through` vertex-alone arm returns no `Anchor::At`), `R10` (vertex anchor read ignores check 3's verdict) | BILATERAL | MINOR (M3) | MAJOR (M1) | MINOR vs MAJOR | test-gap | exec: 1 mutant survives 14 unit + 2 presentation rows + 4 probes; anchor log shows zero body-level decisions | exec: 6 mutants survive 16 unit rows and the 4390-row `topo` fast set; trace gives 0 hits on five `sweep` body rows |
| 2 | Sliver's count is one residual short: spelled from an edge's end the worst case is ψ(c) plus two pins, three residuals, not the "two residuals" of the module doc, work row and PR body/log. Form of the bound is right. Both add: on the `e1` fallback `r` is bounded by nothing in tier 3 | BILATERAL | MINOR (M1) | MINOR (m2) | none | doc-or-claim | insp | insp |
| 3 | Module doc contradicts itself: `injective.rs:253` still says "no deeper than ε off the separator" beside the new sliver paragraph conceding ψ(c) + r | UNI-A | MINOR (M2) | not raised | n/a | doc-or-claim | insp | n/a |
| 4 | Filings do not carry the measurement. A: round-hole P1 row names asks 11/13/17/19, is not edited, 13 and 19 stated nowhere. B: measured table lives in the PR body alone, closed box-body row stale, nothing says the harness is uncommitted, cited log entry is on main and not on this head | BILATERAL | MINOR (M4) | MINOR (m7) | none (different particulars) | doc-or-claim | insp | insp |
| 5 | "No f64 verdict moves" is broader than its evidence: the one-fact read now also covers `Anchor::At` and the re-spelling acts at every scalar; held where measured | BILATERAL | NOTE (N1) | MINOR (m3) | NOTE vs MINOR | doc-or-claim | exec: 6 f64 + 4 Interval body rows, read on/off, identical | exec: 3 f64 body rows, on/off/main's spelling, identical |
| 6 | `Band` counts exactly `band.zero`, but check 5 decides the distance less its rounding (`charged_distance`), so `Band + Identity` can sign with the residual above ε; `DecidedBy::Band`'s doc overstates. (A says end pins are rounded too; B says end pins carry no discount.) | BILATERAL | NOTE (N2) | MINOR (m1) | NOTE vs MINOR | code / contract-API (+ doc) | insp | exec: measured lift read On, 1.0000048 ε at 1 m to 8.8 ε at 1000 km; no `Band + Identity` case built |
| 7 | `Recorded::crossed<U>` takes any `U`, so `Recorded` is not closed to a dual by type. B adds: `Recorded::stated` sits behind `test-support`, which `verbs` and `viewer` enable on non-dev edges | BILATERAL | NOTE (N3, part) | MINOR (m4) | NOTE vs MINOR | contract-API | insp | insp |
| 8 | `Recorded::of` is pub, pairs any value with any decision and never checks `decided.sign == Zero` | BILATERAL | NOTE (N3, part) + style S7 (`likely`) | MINOR (m5) | NOTE/style vs MINOR | contract-API | insp | insp |
| 9 | `floor()` fixture states 1 mm pins that check 2 would refuse, so the naming row asserts the shared spelling in a state production cannot reach | UNI-B (A states the same fact under claim 4 as support for HELD, not as a defect) | not raised as a finding (claim note 4) | MINOR (m6) | n/a | test-gap (test quality) | n/a (insp mention) | insp |
| 10 | Sliver concedes more than ε and is absent from DESIGN, whose principle says "within ε"; predates the unit, ruled "listed" | BILATERAL | NOTE (N4; also M2's last sentence) | NOTE (n2) | none | doc-or-claim | insp | insp |
| 11 | `AnchorRefused::FrameNotARotation` is dead: no reachable trigger, `.ok()?` folds it into `None`; "refused rather than read by value" describes nothing that happens. B adds: `Parts`, `Result` and a row's doc paragraph serve the dead arm; the part-1 frame-slack value read was replaced by this constant guard, unreported | BILATERAL | style S5 (`likely`); claim 3 | NOTE (n1) + two style items (`sure`, `likely`) + spec deviation | style vs NOTE | code (structure) | insp | insp |
| 12 | `incidence_recorded_at` / `line_recorded` / `point_recorded` re-spell the three existing readers; docs promise "the same read", nothing enforces it; the record path already skips the `skip-incidence` mutant switch (A adds: and `place.shown`) | BILATERAL | style S2 (`likely`) | style (`sure`) + NOTE (n3) | style vs style+NOTE | code (structure) | insp | insp (compared line by line) |
| 13 | `ran: &mut bool` side channel for "did the certify half run", written twice (A: plus a third bridge) | BILATERAL | style S3 (`likely`) | style (`likely`) | none | code (structure) | insp | insp |
| 14 | `rest_facts.rs:651`: `keep_first` inserted under `keep_once`'s doc line | BILATERAL | style S1 (`sure`) | style (`sure`) | none | doc-or-claim | insp | insp |
| 15 | Rows-file header (`corner_on_its_edge_rows.rs:1-3`) still says "line edge … three parts". B adds the file's name and two `work/` rows naming `corner_on_its_edge` | BILATERAL | style S9 (`likely`) | style (`sure`) | none | doc-or-claim | insp | insp |
| 16 | `sign_on`'s doc (`injective.rs:20345`, `:20531`) and `corner_on_its_anchor`'s title (`:20563`) still say "three parts"; vertex anchor and composed sum missing | UNI-B | not raised | style (`sure`, two items) | n/a | doc-or-claim | n/a | insp |
| 17 | `certify.rs:2440`: `ends` kept out of `Debug` to keep the replay pins' bytes | BILATERAL | style S13 (`unsure`) | style (`unsure`) | none | code / doc | insp | insp |
| 18 | "check 3" names two different checks across the docs | UNI-A | style S4 (`sure`) | not raised | n/a | doc-or-claim | insp | n/a |
| 19 | Composed arm matches `(At(_), Through(_))` with wildcards; that the `At` vertex is the pin's vertex is checked nowhere at the site | UNI-A (B states the listing fact under claim 4 as held, raises nothing) | style S6 (`likely`) | not raised | n/a | code | insp | n/a |
| 20 | DL5.3 argument restated in prose at six sites | UNI-A | style S8 (`unsure`) | not raised | n/a | doc-or-claim | insp | n/a |
| 21 | `injective.rs:82` "within the band … of a corner's other edge": `r` can now be 2·band.zero | UNI-A | style S10 (`unsure`) | not raised | n/a | doc-or-claim | insp | n/a |
| 22 | Quadrant arm: near π/2 the sliver can fall outside the quadrant; points dropped, and the sliver paragraph speaks only of crossing | UNI-A | style S11 (`unsure`) | not raised | n/a | code / doc | insp | n/a |
| 23 | `Tier3Facts`: `end_pins` uses `insert` (last wins), its neighbours `keep_first` | UNI-A | style S12 (`unsure`) | not raised | n/a | code | insp | n/a |
| 24 | `certify.rs:5067` `end_residual`: a third copy of the Zero / exceeded / escalated match | UNI-B | not raised | style (`sure`) | n/a | code (structure) | n/a | insp |
| 25 | `recorded.rs:36-41`: `value` read only for `Value`, carried unused for `Identity` and `Band` | UNI-B | not raised | style (`likely`) | n/a | code (structure) | n/a | insp |
| 26 | `charge` (`recorded.rs:75`) against `charged_distance`: one word, two meanings | UNI-B | not raised | style (`likely`) | n/a | code (naming) | n/a | insp |
| 27 | `keep_first` / `keep_once` and `vertex_on_plane` / `edge_on_plane`: parallel pairs differing by a payload | UNI-B | not raised | style (`unsure`) | n/a | code (structure) | n/a | insp |
| 28 | `injective.rs:8917-8921`: spelling condition mixes `\|\|` and `&&` unparenthesised | UNI-B | not raised | style (`likely`) | n/a | code | n/a | insp |
| 29 | Sliver's argument written twice in full and pointed at three more times; the miscount (#2) lives in the copies | UNI-B | not raised | style (`likely`) | n/a | doc-or-claim | n/a | insp |
| 30 | `docs/DESIGN.md:1133-1135`: "as before" is history inside present-tense ratified text | UNI-B | not raised | style (`unsure`) | n/a | doc-or-claim | n/a | insp |
| 31 | Rows set `pin: None` / `on_plane: true` by hand, so no row holds a record and a verdict one check produced together (same defect as #1; listed for B's style entry, not counted apart) | BILATERAL (dedup into #1) | within M3 | style (`likely`) | n/a | test-gap | insp | insp |
| 32 | Sum folded without outward rounding: mutant survives, declared equivalent at row resolution (A `sum_nearest`, B `R5`) | BILATERAL | claim note (9) | claim note (9) | none | test-gap (declared not a gap) | exec: mutant | exec: mutant |
| 33 | Dual-holding-a-record mutant not built; answered by reading | BILATERAL | claim note (9) | claim note (9) | none | observation | insp | insp |
| 34 | Author's measured table (body-level composed read, round hole 11/17) not reproduced from committed rows; harness uncommitted | BILATERAL | unlabelled (execution log) | within M1 / m7 | n/a | observation | exec | exec |
| 35 | Hosted runs not resolved or verified | BILATERAL | unlabelled (execution log) | NOTE (n4) | unlabelled vs NOTE | observation | n/a | n/a |
| 36 | Foreign pin under a reused key: A "cannot be read" (keyed per EdgeKey); B "could not tell" | BILATERAL (claim 4, opposite readings) | claim note (4), held | claim note (4), could not tell | held vs could-not-tell | observation | insp | insp |
| 37 | DESIGN sentence leaves unstated that `e1` wins where both edges are shared | UNI-B | not raised | claim note (10) | n/a | doc-or-claim | n/a | insp |
| 38 | `a_straight_corner_sharing_one_edge…` takes 0.20–0.22 s, near the 0.25 s bar (A: every unit row under 0.02 s) | UNI-B | not raised | claim note (11) | n/a | observation | n/a | exec: timed |
| 39 | A decisive "not zero" from the value read and an undecided one both return `false`, so the composed read can run after either; cannot then sign at Interval | UNI-A (B: "Order checked") | claim note (2) | not raised | n/a | observation | insp | n/a |

## Tally (rule 6)

**Tally: 0.**

- (a) Unilateral MAJOR: none. A raises no MAJOR. B's one MAJOR (#1) is BILATERAL: A raises the same defect as MINOR M3, with the same shared mutant (the swapped end pin) and the same stated cause (no row goes through the presentation chain, pins are `Recorded::stated`, no body reaches the read).
- (c) Dedup, the one judgement call: B's M1 holds six surviving mutants, A's M3 one. I count them as one underlying defect, as B itself does. Of B's six, `R10` (the vertex anchor read ignoring check 3's verdict, "a must-refuse guard with no row") is the furthest from what A wrote: A never mentions that guard being unpinned. Coded as its own defect it would be UNI-B, MAJOR by membership in M1, test-gap, demonstrated by execution, and the tally would be 1 (B over A).
- (e) Fair pair: neither report shows an interruption or truncation. Item 4 was not among the files I was given, so I did not check it.

Severity divergence on bilateral findings:
- #1: MINOR (A) vs MAJOR (B).
- #5, #6, #7, #8: NOTE (A) vs MINOR (B).
- #11: style (A) vs NOTE (B).

Unilateral MINORs, recorded both directions:
- A only: 1 (#3, doc-or-claim, inspection).
- B only: 1 (#9, test-gap, inspection; A states the fact without calling it a defect).

Other counts: 39 rows, of which #31 is a dedup of #1. BILATERAL 20, UNI-A 8, UNI-B 11. Unilateral below MINOR: A 7 (6 style, 1 claim note), B 10 (8 style, 2 claim notes).
