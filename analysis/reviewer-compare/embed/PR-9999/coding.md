# Blind coding, pair 9999 (A against B)

"Ungraded" = raised in a mutant list, claim line or aside with no severity of its own. DEMO = demonstrated by execution; INSP = by inspection.

| # | Finding | Coding | Class | A | B | Evidence |
|---|---|---|---|---|---|---|
| 1 | Chart rate read at the path's two ends alone survives every row | BILATERAL | test-gap | MINOR (m1) | ungraded (green mutant) | DEMO both |
| 2 | No row holds that a path is given every stop (arcs, vertices dropped survive) | BILATERAL | test-gap | MINOR (m2) | ungraded (green mutants) | DEMO both |
| 3 | "What ships now is the station of a spline face" is false: no shipped path reaches it | BILATERAL | claim | MINOR (m4) | MINOR (F5) | INSP both (B's planted panic was a partial run) |
| 4 | `path_on_face` rests on an unstated premise: an apex or pole in a face is a vertex of it | BILATERAL | contract-API / doc / test-gap | MINOR (m5, style ★) | MINOR (F2; "by the letter a MAJOR") | A INSP, B DEMO |
| 5 | Spline heads stop inside the band beyond the steep corner edge that is named | BILATERAL | claim | MINOR (m6) | MINOR (F4, 2nd half) | DEMO both |
| 6 | Each spline station rebuilds the trim and its cells | BILATERAL | code | inside m3, MINOR | style, unsure | INSP both |
| 7 | Debug assertion `on_surface.rs:968` near a cone's apex (pre-existing) | BILATERAL | code | NOTE (n1) | ungraded (in F3) | DEMO both |
| 8 | `Region::Whole` answers yes with nothing cleared (both: sound) | BILATERAL | code, no defect | NOTE (n3) | ungraded (claim 3) | INSP both |
| 9 | No hosted test run on the head; the body's counts are local | BILATERAL | claim | ungraded (gate) | NOTE | INSP both |
| 10 | The mean-value bound is spelled three times | BILATERAL | code | style ★, sure | style, likely | INSP both |
| 11 | `near_region_lifted` is test-only, a composition nothing ships | BILATERAL | code | style, likely | style, likely | INSP both |
| 12 | Heads of 4 to 16 s (dense net; analytic face beside a corner), not covered by the body's cost line | UNILATERAL A | code / claim | MINOR (m3) | - | DEMO |
| 13 | Seam row's lift moved 0.5 to 0.3, off the case that stops short; no row holds it | UNILATERAL A | test-gap | MINOR (m6) | - | case DEMO, missing row INSP |
| 14 | A window read through a motion gets no surface reading, is unfiled, and searches feet first | UNILATERAL A | code / claim | NOTE (n2) + style | - | INSP |
| 15 | The whole head is dead code off tests (twelve `expect`s) | UNILATERAL A | code | style, sure | - | INSP |
| 16 | `FOOT_STEPS` documented for one search, used by two | UNILATERAL A | doc | style, sure | - | INSP |
| 17 | `LEADS = 8`: no row tells 8 from 3 | UNILATERAL A | test-gap | style, likely | - | INSP |
| 18 | `chart_place` holds a torus fact that belongs to `angle_periods` | UNILATERAL A | code | style, likely | - | INSP |
| 19 | `Feet::across` tries one axis at a time, never the corner twin | UNILATERAL A | code | style, unsure | - | INSP |
| 20 | `path_on_face` doc longer than its body, last sentence repeated | UNILATERAL A | doc | style, likely | - | INSP |
| 21 | Head from a closed spline's seam vertex toward the high end stops at the vertex; comment promises otherwise, seam row crosses one way only | UNILATERAL B | code / test-gap / claim | - | MINOR (F1, two style items, green twin mutant) | DEMO |
| 22 | `placement_band`'s cone argument says "both callers"; there is a third | UNILATERAL B | doc | - | MINOR (F3) + style | INSP |
| 23 | Spindle-sheet heads also stop inside the band, undisclosed | UNILATERAL B | claim | - | MINOR (F4) | DEMO |
| 24 | Body says no spindle face row could be had; one was built | UNILATERAL B | claim / test-gap | - | NOTE | DEMO |
| 25 | `spline_region.rs:151` caller premise out of date | UNILATERAL B | doc | - | style, sure | INSP |
| 26 | `foot_station` and `chart_place` do one job, neither names the other | UNILATERAL B | code | - | style, likely | INSP |
| 27 | `turns` is a public field, so the bound lives in two files | UNILATERAL B | code | - | style, unsure | INSP |
| 28 | `NearPiece::chord`'s factor rests on a measurement nothing retakes | UNILATERAL B | claim | - | style, unsure | INSP |
| 29 | Unwrapped doc lines | UNILATERAL B | doc | - | style, sure | INSP |

Judgement calls: m3 is split into 6 and 12 (A did not measure the cause, and the analytic heads build no spline cells). m6 is split into 5 and 13, F4 into 5 and 23. If m3 and m6 were kept whole, both would be bilateral. 15 is unilateral although B takes it as known that the rest ask is not wired. 19 and 21 are both in `Feet::across` but are different defects.

## Counts

| | Total | MAJOR | MINOR | NOTE | style |
|---|---|---|---|---|---|
| Bilateral | 11 | 0 | 6 | 3 | 2 |
| Unilateral to A | 9 | 0 | 2 | 1 | 6 |
| Unilateral to B | 9 | 0 | 3 | 1 | 5 |

29 findings. Bilaterals are counted at the higher severity given. Rows 3, 4 and 5 are MINOR on both sides; 1 and 2 are MINOR against ungraded; 6 is MINOR against style.

## Tally candidates

**None qualifies.** Neither review raised a MAJOR, so every finding fails (a). Narrow misses:
- **21 (B's F1)**: unilateral, code, one defect, demonstrated. Fails (a) on severity alone.
- **12 (A's m3)**: unilateral, code in part, measured. Fails (a) on severity.
- **13 (A's m6)**: unilateral, test-gap. Fails (a) on severity; (d) is met only for the case, not for the missing row.
- **4 (B's F2)**: B says it is a MAJOR by the letter of the brief but grades it MINOR. Even regraded it fails (a), being bilateral (A's m5).
- **23 (B's F4)**: demonstrated and unilateral, but fails (a) on severity and (b) as claim-only.

(e): neither report records an interruption or truncation (B had one partial test run). Item 4 is not in the instrument file, so that half of (e) is unchecked.

## Contradictions of fact

1. **Twin taken without its distance**: A has the mutant red, B has it green and says the filter guards nothing. A ran 46 rows, B 16; the mutants may also differ.
2. **Last arc dropped from the stops**: A has k = 3 of 0 to 3 red (24 rows), B has "first or last arc dropped" green (16 rows). They agree on the first arc.
3. **Size of the unit's suite**: "the unit's 46 rows" (A), "the unit's 16 rows" (B). May explain 1 and 2.
4. **Cost, claim 13**: A found dear heads (4.1 to 15.9 s, debug build); B holds the claim, dearest 0.1 to 0.8 s (opt level 1). Builds and bodies differ.
5. **A piece across a seam, claim 7**: A holds it without exception; B shows heads that stop at the seam vertex (21). A reports no run from there.
6. **The assertion at `on_surface.rs:968`**: A met it once on the head tree (case lost); B never in the new reading, only in its port of the parent's. B says it is filed; A does not say.
7. **Spline trim against its pcurve, claim 3**: A "could not tell" how far they differ; B says at most ε. A gap in A, not a denial.
8. **Apparent only**: A has no analytic head ending inside the band, two "fat torus" patches included; B has 5 of 80 on spindle patches. A does not say whether its fat torus is a spindle.
9. **Apparent only**: A "no head runs past the face"; B's F2 does, on a body tier 3 refuses.
