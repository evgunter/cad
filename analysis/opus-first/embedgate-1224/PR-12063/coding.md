# Blind coding, PR 12063 (reviews A and B)

Coding rules used: protocol.md rules 2, 6 and 7. protocol.md defers the detailed BILATERAL / UNILATERAL and tally criteria to `docs/DUAL-REVIEW-PROTOCOL.md`, which was not among the files read. protocol.md does not say style answers are findings, so none is coded; overlaps between a style item and a finding are noted below the table. Both = bilateral; A only / B only = unilateral.

## Findings table

| Id | Finding | Severity in A | Severity in B | Class | Basis |
|---|---|---|---|---|---|
| F1 | The two-corner refusal newly refuses a valid body that main passes (the pit with two spline seams 6° off), and no tracker row schedules the repair (`link/rest/apex.rs:383`, `link/README.md:348`). | MINOR (A1) | MINOR (B1) | both | demonstrated in A and B |
| F2 | No topo row covers a cone face on the mirror nappe: `apex_nappe` returning `Opening` always stays green (`census.rs:15081`). | MINOR (A2) | — | A only | demonstrated |
| F3 | The drawn ruling's own check has no row: dropping `.chain([ahead(ruling)])` stays green (`apex.rs:413`). | MINOR (A3) | — | A only | demonstrated |
| F4 | The PR's table and P1 row miss readers of the half, namely `ConeApex::normal_along` and its callers in `splitting/rules.rs:407` and `:617`, and `turn` through `sweep`. | MINOR (A4) | MINOR (B3) | both | inspection in A and B |
| F5 | The docs overstate the in-band refusal: only the two extreme stations are decided, so an in-band corner between them does not refuse (`link/README.md:318`, `census.rs:15078`, PR body item 2). | MINOR (A5) | MINOR (B4) | both | inspection in A and B |
| F6 | No row reaches `apex_nappe`'s refusals: reading only one extreme station stays green (`census.rs:15081`). | — | MINOR (B2) | B only | demonstrated |
| F7 | `offset_nappe.rs:40` wrongly says a corner whose station decides Zero "is the apex itself". | NOTE (A6) | — | A only | inspection |
| F8 | `sector_face.rs:196–207` still calls `like` a ruling the face leaves the apex along, with no *Not yet* or P1 link. | NOTE (A7, first part) | — | A only | inspection |
| F9 | `apex.rs` sends the reader to `crates/topo/README.md` for an argument that is in `link/README.md` (older than the PR). | NOTE (A7, second part) | NOTE (B6) | both | A: inspection; B: basis not stated |
| F10 | `apex_seam_rows.rs:2` points to a README that `census/` does not have. | — | NOTE (B5) | B only | not stated |
| F11 | `along` claims more than is certified for non-splines, and `is_spline` leaves out `Spiric` (`link.rs:3583`, `census.rs:15095`). | — | NOTE (B7) | B only | inspection |
| F12 | The `clearance::embedded` row accepts any `Crosses(_)`, so the faces and 40 pairs the PR cites are held by nothing (`apex_seam_rows.rs:278`). | — | NOTE (B8) | B only | not stated |

Matching notes:
- A7 holds two defects at two places, so it is split into F8 and F9. A's 7 numbered findings give 8 rows; B's 8 give 8.
- F2 and F6 are at the same function but are different gaps (mirror nappe uncovered; refusal arms uncovered), so they are not matched.
- F11: A makes substantially this point about `is_spline` and `along`, but only under Style, so it is coded B only. If style items counted, it would be both.
- F12: A has a style item on the same row, but its complaint is the row's placement, not its loose assertion.
- Raised under Style by both, and not coded: `ApexLobe::of_rulings` takes the half from an edge; `offset_nappe`'s header still presents it as the offset lane's.

## Contradictions

1. **The least-station-only mutant.**
   - A (claim 8): "Also red: least station only".
   - B (mutant table, MINOR 2): "only the least, or only the greatest, station read | **survives**".
   - The two may have run different rows (A names 125 `apex_` rows plus other filters; B names 25 `apex_rows` and `apex_seam_rows`) or written the mutant differently; the reports do not settle it. It bears directly on F6.
2. **Where the clearance row belongs** (`apex_seam_rows.rs`).
   - A (Style): it "has no apex and asks nothing of tier 3′. It is a `clearance` row, here because `hanging` is."
   - B (NOTE 8): it "is acceptable here as the chamber's control."

Tension, not a direct denial: on two cones apex to apex, A says "Two of ten refuse on an edge pair" (ε not stated); B says they "(1e-9) pass whatever the seam". The bodies may differ.

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 3 | 4 |
| Honesty of docs and comments | 4 | 4 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

| Severity | both | A only | B only | total |
|---|---|---|---|---|
| MAJOR | 0 | 0 | 0 | 0 |
| MINOR | 3 (F1, F4, F5) | 2 (F2, F3) | 1 (F6) | 6 |
| NOTE | 1 (F9) | 2 (F7, F8) | 3 (F10, F11, F12) | 6 |
| Total | 4 | 4 | 4 | 12 |

No matched finding differs in severity.

Demonstrated by a run: A 3 of 8 (F1, F2, F3); B 2 of 8 (F1, F6). Unilateral and demonstrated: A 2 (F2, F3), B 1 (F6), all MINOR.
