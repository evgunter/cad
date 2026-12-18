# Blind coding, PR 9560 (frozen head `0422a04154`)

Coder: Fable 5.2 (subagent), 2026-12-18, 53 s, 133,117 tokens. It read `A.md`, `B.md` and rule 6 of the dual-review protocol only. A/B byte **202** (even: A = R1, B = R2), drawn 2026-12-18T02:42Z before the coding and recorded then; committed here after the coding (see the row). What follows is the coder's report in substance, condensed by the orchestrator.

| Id | Defect | A | B | Coding |
|---|---|---|---|---|
| G1 | `apex_node` turns a pair the section table does not hold into a desync | A17 style, unsure, by inspection | B1 MAJOR, demonstrated | BILATERAL, severity diverges |
| G2 | The wall also ends on escalated `pcurve_projected_sector` | A2 MINOR | B4 NOTE | BILATERAL |
| G3 | Row doc's outward normal sign | A6 part, NOTE | B2 MINOR | BILATERAL |
| G4 | `apex_node` doc false for `OnArc` | A7 NOTE | B5 NOTE | BILATERAL |
| G5 | Stale docs (`zip.rs`, `SeamSense`, `node.rs` module) | A4 part, MINOR | B8, B9 style | BILATERAL |
| G6–G8 | Ray rule twice; `apex_node` twice; `ray_index` turbofish | style | style | BILATERAL |
| G9 | Main's 1e-12 red unfiled | A10 | B11 | BILATERAL |
| G10 | "Every general pose stops at the finish" over-wide | A1 MINOR | — | UNILATERAL A |
| G11 | Cusp comment: `Zero` maps to `SeamOrientation` | A3 MINOR | — | UNILATERAL A |
| G12 | Four new functions have no direct row | A5 MINOR | — | UNILATERAL A |
| G13 | `leaving_ray` doc misdescribes `None` | — | B3 MINOR | UNILATERAL B |
| G14 | Lower-severity leftovers | A4, A6 parts, A8, A9, A12–A14, A18, A19 | — | UNILATERAL A |
| G15 | Lower-severity leftovers | — | B7 part, B10, B12 part | UNILATERAL B |

**Tally: 0.** No unilateral MAJOR. The one hard call is G1: A17 cites the same line and behaviour, rated style and unsure, and argues production never reaches it; B demonstrated it in production through the closed-form door. Coded by shared defect under 6(c), so B1 fails (a). Read the other way, B1 would pass (b) code, (c) one defect and (d) demonstrated (10 runs, M1 control). The orchestrator keeps the coder's call.

**Bearing on (e):** no interruption or truncation in either report. Methods differ (A: `sweep`, slow set, ε 1e-9, three runs; B: `topo` + `sweep`, default ε, no slow set, about 40 poses × 6). A9's table records "apex touch, ball above → `CurvedBooleanUnsupported { Sphere }`", B the desync on a coaxial ball; the reports do not say whether A's pose was off-axis.
