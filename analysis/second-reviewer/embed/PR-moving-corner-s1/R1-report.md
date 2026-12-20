9666 REVIEW R1
Verdict: **APPROVE-WITH-FIXES**. Frozen head `d5d3cec469`. Probe branch `embed/moving-corner-s1-review-96935b` (commit `9beeb56fd3`), no PR opened.
The read is sound by inspection and by every probe I ran; no corner off its separator past ε was signed. What is owed is pins: the PR's rows build `CornerEdge` and `on_plane` by hand, so the production wiring that makes "its own edge" true is pinned by nothing.

## MAJOR
**M1. The corner's provenance as production sets it is unpinned. Test gap. DEMONSTRATED (surviving mutants).**
- All 7 new rows construct `Presented { corner_edge }` literally; none goes through `present_plane`, `Facts::of`, `planes_through` or check 5.
- Mutants run against the PR's 7 rows AND the whole topo lib fast set (`cargo nextest run --profile ci -p topo --lib`, 4,315 tests):
  - m5, the three `corner_edge(e1)` sites name `e2` instead (injective.rs:8228, 8438, 8532): no PR row and no pre-existing test red. This is the unsound one: it is must-refuse (d) made true in production.
  - m1, `on_plane` taken as always true (8184): nothing red.
  - m7, `Facts::of` drops `on_plane` (the read never fires): nothing red.
- My probe `review_the_corner_names_the_edge_its_origin_is_the_end_of` (two edges' ends 1e-3 apart at the vertex, through `present_plane`) is red under m5 and green on the head; `review_the_read_is_reached_through_the_presentation` reaches the read through `present_plane` → `planes_through` → `sign_on` and is red under a1/a4/off. Both are candidates for the permanent suite.
- Why MAJOR and not MINOR: the untested axis is the row file's subject (review-and-dependency-policy, "a stated gap is a blocker when…"). The code is right today.

## MINOR
**m1. Two gate conditions have no row. Test gap. Demonstrated.**
- m2, the corner-is-origin check dropped: no PR row red. My `review_a_corner_that_is_not_the_origin_is_read_by_value` is red.
- m3, the slack read without `/ |n|`: no PR row red (the fixture's |n| is √2, so the mutant is stricter there). My `review_the_frame_slack_is_read_over_the_normals_length` (|n| ≈ 1.4e-3) is red.
**m2. The module doc and the arm's comment still say value only. Doc or claim.**
- injective.rs:225–246 ("read zero by ψ's value … never by membership … a slab no deeper than ε off the separator") and the arm's comment at 19618. Lines 21037 and 22913 cite that section. The PR changed the premise and not the sentence.
**m3. `Tier3Facts::on_plane` says three things about what it holds. Contract or API doc.**
- rest_facts.rs:184 "line edges"; :526 "line and conic edges"; validate.rs:9127 keeps every carrier kind whose read is Ok. A spline carrier's Ok is `read_incidence`'s sampled test, "not shown off", not "within ε over its span" (pcurve_cache.rs:15190–15201). The reader gates on `Curve3::Line` on both sides, so no wrong sign follows; the pub accessor's doc overstates.
**m4. The PR body's hosted checks do not resolve at this head. Claim only.**
- At `d5d3cec469` there are two runs: `merge ref` and one `probe` (run 50645893363), whose only job is "topo sweep, eps 1e-6", success. No run at the default ε or 1e-12 exists on this sha. The earlier head `a544b81b81` has probe runs, one failed (50641128127). The PR head has since moved to `0656133266` (a merge of main), CI in progress. I conditioned nothing on hosted CI.

## NOTE
- N1. m4 (chain-of-lines keeps the provenance) survives everything, but it is not unsound: the chain's ψ is still through `r0`'s line. The exclusion is conservative and unpinned.
- N2. My body probes are vacuous: prisms (rect, triangle, ell; built and turned; f64 and point Interval) never reach `Zero::Point` under a listed separator (counts all 0). Sym body level not attempted (the author's stated OOM).
- N3. `BuiltThrough` proves the mint, not the pairing: ψ and `On` travel as a tuple and nothing ties `on.built` to the ψ beside it (see Style).
- N4. Terms the three-part formula does not carry, each a rounding times |L − O|, sub-ε below about 1e6 m: check 5 measures along `frame.axis()` while `Q` projects onto span(u, v); and `o`'s own enclosure width.

## Claims
1. **Held.** `o = chart(carrier.eval(t0|t1))` of `b.edges[e1].arc`; the plane's `q`, `d` come from the same `Rim.arc` (clearance.rs:6218, one build per body, same enclosure for both faces). The lane is always Interval, so the exact plane `n·d = 0, q ∈ L` lies inside the enclosures; nothing is dropped by "not read". Over a family the plane is built from the same enclosure per ask, not once. `t_e` is an end of the span check 5 read (`curve.params()` both sides). No member past ε found.
2. **Held at the mint; the pairing is convention.** `plane(r, m)` is the only constructor and uses `r`'s own line and key. Chain arm: `through(&exact)` has `built: None`, exact. Keys: `Shared::of` already equates cells by key, one body per question; grafts re-key `on_plane` like the other facts.
3. **Held by inspection.** Carried only through isometries (`turned`/`moved` clone it) and disjoint grafts. Same face (`adjacent` per half-edge side), same edge, same body, same `Band::linear(tol)`; check 5's `On` is `Sign::Zero`, i.e. within ε (at f64 plus its rounding charge). Empty cases: `facts: None`, a face not in `kept`, an edge tier 3 skipped before check 5. Could not tell for every boolean derive path. Note: a finished body cannot hold a line edge that failed check 5, so on real bodies the bit is true wherever it is asked.
4. **A means under the rule, with one thing to say plainly.** For any member whose frame is orthonormal the frame part is identically 0 and |ψ(c)|/|n| = d·|n̂·N| ≤ check 5's d ≤ ε: the same bound the value read gives. Read over the enclosure's selections the two ε decisions are not summed, so the bound is ε·(1 + cos φ). Measured at both parts near their ends (lift 0.95ε, widest frame the read still signs): worst selection 0.954ε, the edge's part alone 0.672ε. What this PR adds to the open row: one more "decided zero at the band" in DESIGN for a decision the code makes at `band.zero()` = ε, and three "within the band of the plane" for check 5's Zero (injective.rs:836, 19669; rest_facts.rs:185).
5. **Held.** Derived: P(x) = O + AAᵀ(x−O), Q(x) = O + AG⁻¹Aᵀ(x−O), (P−Q)(x) = A(I−G⁻¹)o; the code's m11, m12, m22 are I−G⁻¹, formed before `o`. A `det` or `|n|` holding zero is uncertified and reads not-zero. Dropped terms: N4 only.
6. **Held.** Built my own: sub-rectangles off the origin, the three far corners, a far corner named as the zero, a sector through the plane at every member; all read by value or unsigned. Other-edge case seen through `present_plane` (shared rim 1: value only).
7. **Held.** Check 5 itself (`read_edge_incidence`, Interval) on the fixtures: on at lift 0, 0.5ε, 0.95ε and on the far slack frame; refused at 3ε, at the family lift ∈ [0, 3ε], at a 5ε rise and a 1e-3 rise. With check 5's own answer as `on_plane`, no case with its value past ε was signed, under three separator leans.
8. **Held, measured.** The value read is first in the OR. Over the topo lib fast set the arm is reached 4,574 times in 62 tests: value-only 4,297, neither 235, both 11, parts-only 31; every parts-only is inside the PR's rows or my probes. The one pre-existing test where parts is true at all: `tongue_rows::at_interval::…a_thin_wedge_whose_hinge_ends_at_an_obtuse_corner_is_embedded` (value also true). In principle f64 can move only where d is within a rounding of ε.
9. **Author's four reproduce as claimed**: a1 → (b), must-hold, (d); a2 → (c); a3 → the slack row; a4 → (d). **Mine**: m1, m2, m3, m4, m5, m7 → no PR row red (M1, m1, N1).
10. **States what the code does**, less one condition (the corner asked is the rectangle's origin). I read it as a means: the principle's words before it are unchanged. The interpretive step is "its offset off the face is the edge's own error": it files the corner's whole geometric offset under the shared edge's error, which the rule holds beside the concession. I think that is within the rule (tier 3 did decide it within ε); `likely`, and it is the sentence I would show Ev if anything is shown.
11. **Cost held**: each new row 0.006–0.007 s at the gate profile. **Filings**: `work.py lint` clean. The budget row's section says what was measured plus one account I could not check ("the correlation lost again, one level down"); the `where_it_meets` row's "on the order of 2^50 calls" is an inference, not a count. I did not re-run asks 11/17 (harness on another branch).

## Style
Exercised: Q1 (prose and constants greps), Q3, Q4, Q5, Q6, Q7. Q2 partly (no blame; all comments are new). Q8 not met for injective.rs: about 2,600 of 70,106 lines read; the row file and the DESIGN section in full; rest_facts.rs 150–545.
- injective.rs:22400 and 22546–22548. `line_of` and `through_one_line::plane` each compute the line's mid-span point and direction; `about` takes `(_, d)` and throws `line_of`'s point away. Two spellings of one read, the older kept for the other arms. `sure`.
- injective.rs:22524 and 22416–22426. The type guards who may mint; the claim it carries is about a ψ it does not hold. `On` is `Clone`, and any `..on` struct update moves the claim to another separator silently. `sure` it is convention; `unsure` it matters.
- injective.rs:8184–8188 and 3358. `on_plane` is copied into the piece as a bool at presentation; the fact has a second home on every corner piece. `likely`.
- injective.rs:8438. The acute quadrant carries `corner_edge(e1)` though its zero is always a `Zero::Side`, which the read never sees; `Presented::corner_edge`'s doc says "`None` everywhere else". `sure`.
- injective.rs:8393. "This list is kept by hand: … a new arm of `sign_on` is argued here too." The PR adds a read inside an arm and that list is not touched. Probably nothing to add (the piece is a `Zero::Side`), but the sentence asked. `unsure`.
- injective.rs:19650 against 19661–19676. Titled "read in two parts"; three parts follow; the PR body says "in parts". `sure`.
- injective.rs:19672–19676. The frame part guards against a frame that is not orthonormal at a member, which the frame's type says cannot be (`planes_through`'s own doc: "a frame's axis is unit by its type"). The PR's count has it refusing 19k of 56k eligible reads on a term that is zero at every member. Not how I would have spent the read. `likely`.
- injective.rs:19653–19658. The proof rests on `present_plane`'s `chart` closure being exactly `Aᵀ(x − O)` (7937–7940), a third spelling beside `Frame::in_plane`; only prose ties the gate to it. `likely`.
- injective.rs: 110 `corner_edge: None` and 25 `built: None` lines. `On` has `Default` and most literals do not use it. A field costs 135 sites. `sure`.
- injective_corner_on_its_edge_rows.rs:326–329. `offset.hi() <= lift + 1e-15` is an absolute rounding beside ε-scaled quantities; the member loop checks the fixture's geometry through `plane()` only, so it can go red only if `plane()` is wrong. That is a real pin, but not what its "Red if" says. `likely`.
- injective_corner_on_its_edge_rows.rs:134–139, 224–227. Check 5's answer is typed in by hand in every row; a comment says what check 5 "would" say. My probe ran it and the comments are right; nothing in the file holds them so. `sure`.
- rest_facts.rs:306–314. `keep_on_plane` is `keep_singular` again with the names changed. `sure`. Class: the other `keep_*` on a `SecondaryMap<_, Vec<_>>`.
- docs/DESIGN.md:1131–1137. One means sentence now runs nine lines and names a frame's departure from orthonormal; it is longer than the principle it serves. `likely`.
- work/embed/shown-to-cross-…md. The filing carries a fix design ("What a fix needs"). `unsure` whether a filing should.

## Spec deviations
- Reported by the author: no body-level Sym row (filed P1); S1 alone certifies neither ask.
- Not reported: the module doc left stating value-only (m2); `on_plane` kept for non-line carriers (m3); the provenance set at a site that cannot read it; the DESIGN sentence omits the origin condition; hosted runs cited for a head they were not on (m4).

## Rubric
- Idiom and structure: 4. One gate, one minter in its own module; the claim is not tied to its ψ, and a field costs 135 sites.
- Test quality: 2. Four of ten mutants caught; the wiring and two gate conditions pass empty.
- Doc and comment honesty: 3. The site proof checks against the code; the module doc, the fact's docs and the hosted-run claim do not.

## Executed, as against read
- Executed (gate profile: opt 1, LTO off, `-p topo --lib`, one target dir): the PR's 7 rows; 9 probes of mine in 3 files; 10 runtime mutants (`CAD_REVIEW_MUT` = a1 a2 a3 a4 m1 m2 m3 m4 m5 m7, plus `off`) against rows and probes; the whole topo lib fast set under `count`, m5, m1, m2, m4, m7; `work.py lint`; `gh api` for the head's runs.
- Read only: Sym's decide, the boolean derive paths, the sweep crate and the topo integration binary (not built), asks 11/17.
- Wall clock: about 26 minutes by the container's clock.
