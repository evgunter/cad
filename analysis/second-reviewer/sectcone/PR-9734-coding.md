# Blind coding, PR 9734 (frozen head `09e32c6cf17`)

Coder: Fable 5.2 (subagent), 2026-12-21, 56 s, 133,645 tokens. It read `A.md`, `B.md` and rule 6 of the dual-review protocol only. A/B byte **251** (odd: A = R2, B = R1), drawn 2026-12-21T17:31Z and committed to this branch before the coding. What follows is the coder's report in substance, condensed by the orchestrator.

| Id | Defect | A | B | Coding |
|---|---|---|---|---|
| G1 | No row pins `bool_join_edge_heading`'s meter | A1 MINOR, demonstrated | B1 MINOR, demonstrated | BILATERAL |
| G2 | The conic block of `an_in_band_order_is_free…` cannot fail | A2 MINOR | B2 MINOR | BILATERAL |
| G3 | The desync guard went with `SectionLoop` | A3 MINOR | B4 MINOR | BILATERAL |
| G4 | Open question 3: pair order in a non-mutual round differs from the base | A4 NOTE | B3 MINOR, demonstrated (unit) | BILATERAL, severity diverges |
| G5 | A semi-major ≥ 1e3 m ellipse refuses `curve_carrier_straddle` | A5 NOTE | B5b NOTE | BILATERAL |
| G6 | Tight ellipses refuse `section_site_foot_bend`; unfiled | — | B5a NOTE | UNILATERAL B |
| G7 | Stale prose citing the retired premise | A12, A14 style | B6 NOTE | BILATERAL |
| G8 | The diff carries the orchestrator's tracker commit | A6 NOTE | — | UNILATERAL A |
| G9 | The antipode rows pin "not the site", not "half a period" | A7 NOTE | — | UNILATERAL A |
| G10 | Wide evidence on an earlier head | A8 NOTE | — | UNILATERAL A |
| G11 | Operand order not exercised by the new unit rows | A9 spec deviation | remark | BILATERAL |
| G12 | An in-band heading moved from self-check to coincidence, unstated | — | B7 spec deviation | UNILATERAL B |
| G13–G15 | Refusal map twice; frame names; unread placeholders | style | style | BILATERAL |
| G16 | Two heading readers on two scales | A10 style | — | UNILATERAL A |
| G17 | `Margin::of(dir · C′)` untyped meter | — | B12 style | UNILATERAL B |
| G18 | `not-a-search` marker's cache order | A16 style | — | UNILATERAL A |
| G19 | `Ahead::Line` for the held-off pair | A17 style | — | UNILATERAL A |
| G20 | `foot_rows` fixtures production cannot produce | remark | remark | BILATERAL |

**Tally: 0.** Neither review raised a MAJOR, so (a) fails for every finding. The nearest case, G4, is bilateral (a severity divergence, NOTE against MINOR).

**Unilateral MINORs:** none either way. Sub-MINOR unilaterals: A (R2) G8, G9, G10, G16, G18, G19; B (R1) G6, G12, G17.

**Bearing on (e):** neither report says it was interrupted. A notes the `sweep` evidence logs came back truncated from the API, a limit on one check. Both worked by hosted probes with runtime mutants.

**Hard calls:** G1 against G16/G17 (the heading's scale, kept apart as a test gap against two style complaints); B5 split into two domains on different predicates (unsplit it is bilateral with A5).
