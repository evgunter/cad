# Blind coding: PR 9527 pair at `3a0cca50db`

Coder: Fable 5.2 (subagent), 2026-12-17, 69 s. It read `A.md`, `B.md` and rule 6 of `docs/DUAL-REVIEW-PROTOCOL.md` only. A/B byte **19** (odd: A = R2, B = R1), drawn 2026-12-17T12:20Z before the coding; the reports were stripped of slot labels and probe-branch names before the coder saw them. What follows is the coder's report, lightly condensed by the orchestrator (the group table and the tally verbatim in substance).

Numbering: A1–A6 A's findings, A7–A9 its deviations, A10–A16 its style bullets; B1–B11 B's findings, B12–B14 its deviations, B15–B19 its style bullets (the sixth restates B3).

| Id | Defect | A | B | Coding |
|---|---|---|---|---|
| G1 | `NODE_PAD_SHARE_R3` doc justification not reproduced at share 1.0 | A1 MAJOR | B3 MAJOR | BILATERAL |
| G2 | Node carry refuses on every generically oriented cone axis | — | B1, B12 MAJOR | UNILATERAL-B |
| G3 | A node whose claim fails refuses `TubeProbeSilent`, naming nothing about the node; fixed cube size | — | B2, B13 MAJOR | UNILATERAL-B |
| G4 | New mechanisms pinned by no row | A2, A3 MINOR | B4 MINOR | BILATERAL |
| G5 | Certificate cube ×4 red at ε 1e-6 | in A3 MINOR | B5 MINOR | BILATERAL |
| G6 | March cube and certificate cube differ, nothing ties them | A4, A7 MINOR | B6 MINOR | BILATERAL |
| G7 | `apex_ends` decides a node from geometry alone (no Zero at the apex, not tied to the march's end) | A6a, A8 NOTE | B7, B14 MINOR | BILATERAL, severity diverges |
| G8 | `NodeExit::unsettled` delegates to the inner exit | A6c NOTE | B8b MINOR | BILATERAL, severity diverges |
| G9 | `Tube` doc too strong in a node cube | A5b MINOR | B11 NOTE, B19 part | BILATERAL |
| G10 | ℝ³ node claim extends ratified C2 | A9 | claim 7 text | BILATERAL |
| G11 | `NodeCube::entry` copies `RectExit::entry` | A10 | B15b | BILATERAL (style) |
| G12 | `finish_r3` climb copies `Ends::finish` | A11 | B16a | BILATERAL (style) |
| G13 | Witness asserts `ends >= 2` where fixtures have 4 | A15a | B18a | BILATERAL (style) |

**Tally candidates (unilateral MAJOR):**
- G2 (B1): enters, subject to (e). Code class; B12 dedups to it; demonstrated by red probes with no-node controls.
- G3 (B2): enters, subject to (e). Contract-API (the refusal's cause) with a code element; demonstrated for the refusal and its printed readings. Caution: if G2 and G3 prove one defect, the tally is 1. (Orchestrator, from the fix passes: they were two causes. G2 was the apex cube not absorbing the links it held before the clearance was read; G3 was the fixed cube with no halving and an unnamed refusal. They took separate fixes.)
- G1 is bilateral, and doc/claim-only on its face: not tallied.

**Tally under (a)–(d): B-only 2, A-only 0.**

**Bearing on (e):** no interruption or truncation in either report; both set non-default ε through the band only; B disclosed seeing the name of a probe branch of a different PR's review and opening nothing.

**Unilateral MINORs.** A only: A1c (the pad share matters on a near-critical pose no row holds), A5a (stale "march ends no branch at a node" reasons), A6b (`one_arc_r3` accepts a lone `[Node, Node]` box), A3/A14 (superseded `node_cube_half` doc; unguarded measured claims), A12 (carrier-end cube built twice), A13 (`BranchEnd::Node{Cut, Cut}` representable), A15b (fixed `1e-7` residual bound), A16 (README argues more than `apex_ends` enforces). B only: B6c (`NODE_SETTLE_FLOOR` reused in metres), B8a (fabricated `SeedOffDomain { margin: 0.0 }`), B9 (silent empty-meet fallback), B10 (ε evidence overstated), B15a (undisclosed settle-loop copy), B16b/c, B17, B18b/c (vacuous apex check; brittle refusal-string pin), B19 (old-contract headers).

**Hard to call:** G3 against G2 and against A1c; G5 (same measurement, only B frames it as a margin); G4 (the reports differ on absorption, likely different mutants); G7 merges the missing Zero decision with B14.
