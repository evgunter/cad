# Blind coding, PR 11236 (frozen head `1c0b37f1383`)

Coder: the Fable family (version not reported), subagent, 2026-12-27, 47 s, 123,857 tokens. It read `A.md`, `B.md` and rule 6 of the dual-review protocol only. A/B byte **3** (odd: A = R2, B = R1), committed to this branch before the coding. The coder's report, condensed by the orchestrator:

| Id | Defect | A | B | Coding |
|---|---|---|---|---|
| D1 | Unfiled second readings of the pair in the Boolean | F1 MINOR (`fan.rs` only) | F1 MINOR (`fan.rs`, `vtxfac.rs`) | BILATERAL (`vtxfac.rs` B only) |
| D2 | Conics and open arcs listed over the cover's ball; doc overclaims | F2 MINOR | — | UNILATERAL A |
| D3 | Filed items' stale facts | F3 MINOR | F2 MINOR | BILATERAL |
| D4 | Mutant table measured at default ε only | F4 NOTE, demonstrated | — | UNILATERAL A |
| D5 | Mechanism pinned only by the glue unit row | F5 NOTE, demonstrated | rubric remark | BILATERAL, severity diverges |
| D6 | Sweep compare unsettled | F6 NOTE | unrated | BILATERAL (status) |
| D7 | No test pins the hull over face pairs | — | F3 MINOR, demonstrated | UNILATERAL B |
| D8 | `covers_meet` a second meet; `meet_within` doc false | style | F4 MINOR | BILATERAL, severity diverges |
| D9 | `apex_line_pair` doc stale | — | F4 MINOR | UNILATERAL B (doc) |
| D10 | `span_in` across the apex; zero-length span | — | F5 NOTE | UNILATERAL B |
| D11 | Open question 2 on no item | style | F6 NOTE | BILATERAL, severity diverges |
| D12 | Operands' region rebuilt beside `BodyBoxes` | style | style | BILATERAL |
| D13 | Two fields equal by convention | style | style | BILATERAL |
| D14–D17, D19, D20 | `match match`; `Option<Cover>` map; `held_off_the_value` name; glue row's window ends; domain gated twice; duplicate comment | style | — | UNILATERAL A |
| D18 | `Cover::within` row's untested arms | style | style | BILATERAL |
| D21, D22 | No mutant drops the operands-meet step; long annotations | — | style | UNILATERAL B |

**Tally: 0** (no MAJOR either side). Nearest: D7, unilateral B, test gap, demonstrated, raised as MINOR. Unilateral MINORs: A D2; B D7, D9. Sub-MINOR unilaterals: A D4 and six style; B D10 and two style. Bearing on (e): neither report discloses an interruption; both left the sweep compare unsettled for the same pending runs.
