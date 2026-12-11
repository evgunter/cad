# Blind correspondence coding: nurbs/rect-jet-quotient (PR 8913) at 029a454998, reports A and B

**Instrument:** rule 6 (pre-registered adjudication instrument) and rule 7 (blinded adjudication) of the dual-review protocol, as given in `rules.md`.

**Inputs:** `A.md`, `B.md`, `rules.md` in `/home/evan/.local/share/cad-work/sr-8913-coder/`. I did not consult the PR source. No pairing of findings needed it: the two meet citations (A `nurbs.rs:1848-1850`/`~1941-1944`, B `nurbs.rs:1943-1946`) describe the same `clip_to` substitution in the same words.

**Verdicts:**
- A: APPROVE-WITH-FIXES. MAJOR 0, MINOR 1, NOTE 5 (NOTE 2 to 6), style 10. A's closing "Fix mints a fresh instance?" line is an answer to a checklist question, not a finding, and is not counted.
- B: APPROVE-WITH-FIXES. MAJOR 0, MINOR 2, NOTE 4, style 10.

**Coding grain:** one row per underlying defect. Where one report gives several facets of a defect that the other report gives as one finding, the facets share a row. Where a single labelled finding holds two separable defects, it is split (A NOTE 3).

**Evidence codes:** DEM = demonstrated by execution; INSP = by inspection. Both reports ran hosted probes, but every probe either confirmed a claim (containment, tour, mutant) or is still running. No finding in either report rests on a red execution, so every finding below is INSP.

## BILATERAL

| # | defect | A (severity, evidence) | B (severity, evidence) | severity diverges? |
|---|---|---|---|---|
| B1 | A disjoint meet is swallowed: `clip_to` in `meet_vec` returns the old reading on an empty meet, where `Certification::meet` refuses (fail-loud traded away). `nurbs.rs:1848-1850`, `~1941-1946` | MINOR 1, INSP. Also restated in style as "Q1, `meet_vec` is a second meet", which A ties to MINOR 1 (folded here under dedup) | MINOR-2, INSP | no (MINOR / MINOR) |
| B2 | The spring's `Embedded` measurement predates the frozen head: the measured branches used `Certification::meet` in `meet_vec`, and the result was not re-measured on `029a454` | NOTE 2, INSP | NOTE-1, INSP | no (NOTE / NOTE) |
| B3 | The +37% cost figure is under-supported | NOTE 6, INSP (one shape: biquadratic only; higher degrees will cost more; memo keyed by rectangle, not cell) | NOTE-2, INSP (local, not reproduced; plausible since the old reading is still computed in full and `(2p, 2q)` grids are added) | no (NOTE / NOTE) |
| B4 | The census note's "asking" dispositions for the knot and meet-end reads rest only on function scope: `is_certified()` guards the hull, not those reads. `certified_endpoint_census.rs:772-777` | NOTE 5, INSP | NOTE-4, INSP | no (NOTE / NOTE) |
| B5 | `quotient_slopes` re-spells SSI's cell-net reader (block gather, cut, ratio hull) with no shared home in `geom_core`. `nurbs.rs:1877-1934` vs `ssi/enclose.rs:1690-1795`, `derivative.rs:375` | style Q1, INSP: one item covering block gather, cut and ratios, plus `QuotientPiece::coordinate_range` and the `inside(span, w)` vs `cut` closure | style, INSP, three items: Q1 "fourth hand-written block builder" (adds `patch_bound.rs:1038-1049` and `props/quad/cells.rs:122-137`); Q1 "cut closure repeats `ssi/enclose.rs:1879 inside`" (adds that it is the third reading of the span's knot ends in the file); Q1 "`hull_of` re-spells `coordinate_range`" | no (style / style) |
| B6 | `RECT_JET_PIECE_SPLITS = 1` is a knob with one value: the piece machinery is threaded through for a constant of 1. `nurbs.rs:1856` | style Q1/Q7, INSP (also: the doc says "how many pieces" where the value is rounded to a power of two) | style Q7, INSP | no (style / style) |
| B7 | Stand-down branches have no row. Both name the non-point span-knot path | style Q3, INSP (lists non-point knots, degree ceiling, non-positive `b_k`, non-finite hull) | NOTE-3, INSP (non-point-knot path unreachable through `NurbsSurface::new`; costs 6 census reads; no row) | yes (style / NOTE) |

## UNILATERAL A

| # | finding | severity | evidence | notes |
|---|---|---|---|---|
| A1 | No test pins the spring's `Embedded`; the PR title's "(the tour spring embeds)" has no guard | NOTE (NOTE 3, first half) | INSP | Test-gap. Distinct from B2, which is about re-measuring on the head, not about guarding the result. |
| A2 | The spring tracker row stays `parked` with `blocked_on` the narrow-sector row, while its new text says that cut is no longer needed | NOTE (NOTE 3, second half) | INSP | Tracker/claim-only. B's MINOR-1 asks for a P3 tracker edit, but for a different row and a different defect. |
| A3 | Slow-set dependents are not verified on this PR's CI: the filter misses `self_intersection_proves_injectivity::*`, and `sweep`'s slow rows were not run | NOTE 4 | INSP (A's probe run 48633524782 that would check this was still running at hand-back) | B lists "readers' verdicts beyond the cited probe" under Not checked only, not as a finding. |
| A4 | `meet_vec`'s precondition ("`b` is certified and finite") is held by a doc comment only; its two endpoint reads are dispositioned on that sentence | style Q2 | INSP | B's Claim 2 asserts the precondition holds at the caller; B does not raise its enforcement. |
| A5 | `net.rs:13-18`, `:311` call `rational_slope`/`rational_mixed` "the one home" of a rational net's derivatives; that is no longer true | style Q4/Q5 | INSP | Doc-only. Next to B's Q4 (`split_restrict` doc premise) as doc rot from the same change, but a different doc and sentence. |
| A6 | "formed once over the knot cell" in `quotient_slopes`' doc means once per call, not once per cell | style Q5 | INSP | Doc-only. Different sentence from B's Q5. |
| A7 | An older ceiling is now loose: `a_rational_walls_jet_is_tight_against_its_own_range` (`rect_enclosure.rs:731`) allows 4× where the new pin holds 1.25× | style Q3 | INSP | Test-gap. Distinct from B's Q3 (the new pin's containment half uses `meets`). |
| A8 | One axis's refusal drops both: `Some((hull_of(pu?)?, hull_of(pv?)?))` discards a good `S_u` hull | style Q7 | INSP | B's Claim 1 states the behaviour ("either axis failing drops both") and calls it conservative; B does not raise it as a finding. Coded unilateral (see Notes). |
| A9 | The sheared iso is outside the containment loop (`injective.rs:39773-39790`); the sheared reading is held by `is_zero` alone | style Q7 | INSP | B's Claim 3 states "the containment loop still covers the unsheared wall" as a pass, not a finding. Coded unilateral (see Notes). |

## UNILATERAL B

| # | finding | severity | evidence | notes |
|---|---|---|---|---|
| U1 | The class sweep missed an instance: `crates/geom-brep/src/pcurve_cache/rate.rs:464` (`net_rate`) hulls `A′`, `w′`, `w`, `C` separately, which is the swept class in a spelling the grep missed. The sweep table also understates `trimmed.rs` (`:976-981`, `:500-510`), already filed as `quad/a-rational-charts-tangent-hull-refuses-monotone-pieces` | MINOR (MINOR-1) | INSP (grep-confirmed) | A's Claim 5 ran a sweep and found only the two named siblings, the opposite reading, so this is unilateral. The fix B asks for is a tracker/sweep-table edit, and the code instance is pre-existing, outside the diff. I count the `trimmed.rs` facet with this defect (one sweep-table defect). |
| U2 | The one-piece choice (`RECT_JET_PIECE_SPLITS = 1`, `nurbs.rs:1856`) is unexplained at the site; its measurement lives only in the PR body, while its siblings carry theirs | style Q6 | INSP | Next to B6 (the same constant), but a different defect: missing rationale versus needless machinery. |
| U3 | "The width converges on `S_d`'s range as the meet shrinks" (`nurbs.rs:1867`) holds only in exact arithmetic (`blossom.rs:335-340`: up to 417× per coefficient) | style Q5 | INSP | Doc/claim-only. |
| U4 | `split_restrict`'s doc cites a premise (cut pieces meet with the whole cell's box) that this reader does not match | style Q4 | INSP | Doc-only. See A5. |
| U5 | The pin's containment half uses `meets`, not containment (the exact oracle covers it) | style Q3 | INSP | Test-gap, small. Distinct from A7. |
| U6 | The census note grows longer on every re-pin, with per-read arguments in a string nothing checks against the code (`certified_endpoint_census.rs:772`) | style Q2 | INSP | Next to B4 (same note), but about the note's unchecked growth, not the knot-read disposition. |
| U7 | Silent `?` stand-downs on impossible index misses (`control.get(k)?`, `weights.get(k)?`) cannot be told apart from legitimate stand-downs | style Q7 | INSP | Next to B7 and A8 (stand-down paths), but a different defect: it is about telling a bug apart from a stand-down, not test coverage or both-axis loss. |

## Tally

Candidates under (a), unilateral and raised as MAJOR:
- **A side:** none. A raised no MAJOR.
- **B side:** none. B raised no MAJOR.

Since no candidate passes (a), criteria (b), (c) and (d) are moot. For the record:
- No unilateral MINOR (U1 is the only one) would pass (d), since it is INSP.
- U1 would also be marginal under (b): its fix is a tracker/sweep-table edit, and its code instance lies outside the diff.

(e), fair pair, judged only from what the reports show:
- Neither report records an outage, kill or lost session.
- A handed back with one probe still running (run 48633524782, the slow set of `topo` and `sweep`), and its result is not in A. That is disclosed incomplete execution inside a finished review, not a truncation of the review. The unknown result bears only on A3, a NOTE.
- B shows nothing comparable.
- Item 4 (blinding) cannot be judged from the reports; nothing in them breaks it.
- The pair reads as fair, with A's pending probe recorded as a caveat.

**Final tally: 0 / 0.** That is A-only tallied 0 and B-only tallied 0. These are true zeros, not missing data.

Unilateral MINORs, recorded both ways:
- A-only: 0.
- B-only: 1 (U1).

## Notes

- **Claim-section restatements:** A8 and A9 are behaviours that B's Claims sections describe and judge sound. Rule 6 makes a finding UNILATERAL when "the other never mentioned it at any severity". B mentioned the facts, but not as findings at any severity, so I coded both unilateral A. A stricter reading ("mentioned at all") would make them bilateral, with B at "no finding". Either way neither is MAJOR, so the tally does not move.
- **B3 (cost):** the two NOTEs attack the same +37% claim from different angles: A says it covers one shape, B says it was not reproduced. I coded them as one claim-support defect. Splitting them would add one unilateral NOTE to each side and change nothing in the tally.
- **B5:** B gives the duplication as three style items, and A gives it as one item that names all three facets. Under dedup (c) it is one row. B's extra sites (`patch_bound.rs`, `props/quad/cells.rs`) widen it but do not make it a separate defect.
- **B7:** coded bilateral on the shared non-point-knot facet. A's other untested branches (degree ceiling, non-positive `b_k`, non-finite hull) are not raised by B. They are kept in this row rather than split out, as one "stand-downs without rows" defect.
- **A NOTE 3:** split into A1 (test-gap) and A2 (tracker row state).
- **The CI red:** both reports note the endpoint-census red on `injective.rs` (348 vs 346) as an observation outside their findings lists, so it is not coded. B adds that the reads came from PR 8904 and that the PR body's "PR 8910's to fix" names the fixer, not the source. That is a claim correction, recorded here only.
- **Duplication:** A's "Fix mints a fresh instance?" line answers that the fix mints duplication. That duplication is the content of B1 and B5, so the line is not coded separately.
