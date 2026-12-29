# Blind coding, PR 12086

Conventions: severities are each review's own. Only numbered findings are coded. protocol.md does not say that style answers are findings, so they are not coded; overlaps between one review's style section and the other's findings are listed under the table. protocol.md points to `docs/DUAL-REVIEW-PROTOCOL.md` for the detailed bilateral/unilateral rules, which I did not read.

## Findings table

| Id | Finding | Severity in A | Severity in B | Class | Demonstrated by a run |
|---|---|---|---|---|---|
| F1 | The run-on to a pole concedes a strip up to ε long, though the PR says "nothing" and "the chart has no place past the pole" does not justify it (`injective.rs:11090-11094`, body's table). | MINOR (2) | MINOR (2) | both | A yes, B yes |
| F2 | `gives_up` accepts a cut in the outward copy of a joint's box, and that copy is never measured across the side, so it can be 7.8 to 10.7 ε wide, contrary to the body and module docs (`injective/joint.rs:69`, `:98-107`). | MINOR (1) | — | A only | A yes |
| F3 | The test case "another line behind it" does not test `Behind`: it stays green with `Behind` granted to every clip (`cover_end_rows.rs:366-377`). | MINOR (3) | — | A only | A yes |
| F4 | "8 ulps" and "9 ulps" in the body and the closed tracker row are not counts of floats. | NOTE (4) | — | A only | A yes |
| F5 | At radius 1000 and the least ε, 1.6% of the random cells the base presented are now split, and no tracker row holds that class. | NOTE (5) | — | A only | A yes |
| F6 | The PR body is out of date: its "still to run" lines can be filled in, and other checks are still owed. | NOTE (6) | — | A only | no |
| F7 | A second copy of the concessions list still grants the "few ulps" item this PR removed (`crates/topo/src/clearance.rs:123-124`). | — | MINOR (1) | B only | no |
| F8 | The module docs' cover item omits the hull of every edge's reading and the join by key across turns, and `Along::on_edges` still says "no run-on past a vertex" (`injective.rs:141-150`, `:6627`). | — | MINOR (3) | B only | no |
| F9 | Two of `bounds_at`'s guards (convexity, half-edge count) were never decisive, though its doc gives them as the soundness argument (`injective.rs:13041`). | — (style only) | NOTE (4) | B only | B yes |
| F10 | `bounds_at`'s doc says both edges begin at one vertex "wherever in its enclosure", but for a pose a clip may drop a strip up to 4 ε high. | — | NOTE (5) | B only | no |

Notes on matching:
- **F1**: B adds that the sentence contradicts `joint.rs:217` for a cone's apex; A does not. A adds that the module's concessions list does not name the strip.
- **F9**: A makes the same observation, also from a run, as its first style item (`injective.rs:13021-13041`). If style answers were coded, F9 would be "both".
- **F5**: B's claim 6 reports about ten random faces per ε unread on the head and not main-like, which it puts down to invalid bodies. That is a different measurement and not a numbered finding, so it is not matched.
- **Confirmations**: no numbered finding in either review only confirms a claim, so there are 0. Both confirm claims in their claim-by-claim sections.

## Contradictions

1. **The ulp count at which the base's strip is certified** (F4).
   - A: "The base certified the strip at every count I tried at azimuth 1 (up to 13 floats), and up to 12 at 6.2, splitting at 13."
   - B: "Numbers: confirmed. With the slack back, the crossing is certified at 0 to 8 ulps and split at 9, at azimuths 1 and 6.2."
   - A says the slack is 16 floats just below 1, so the two may count in different units; B does not state its unit. They also ran different builds: A cites the base, B the head with the slack put back.
2. **"One joint, once"** (F2; partial).
   - A: "holds along the side. Across it, see MINOR 1."
   - B: "holds. In the polygon run, no gap on an `on_edges` side was wider than one joint."
   - B's evidence is about gaps on a side and does not address the across-side width A measured. The conflict is with B's unqualified "holds".

## Ratings

| | A | B |
|---|---|---|
| Idiom and structure | 4 | 4 |
| Test quality | 4 | 4 |
| Honesty of docs and comments | 3 | 3 |
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |

## Counts

| Severity | both | A only | B only | Total |
|---|---|---|---|---|
| MAJOR | 0 | 0 | 0 | 0 |
| MINOR | 1 | 2 | 2 | 5 |
| NOTE | 0 | 3 | 2 | 5 |
| Total | 1 | 5 | 4 | 10 |

- **A**: 6 findings (3 MINOR, 3 NOTE). 5 are demonstrated by a run: F1 to F5. A labels F1 to F4 "demonstrated"; F5 is labelled only "sure for cells" but rests on measured cell counts.
- **B**: 5 findings (3 MINOR, 2 NOTE). 2 are demonstrated by a run: F1 and F9 (F9 "on my polygons only").
- **Demonstrated, one review only**: A 2 MINOR and 2 NOTE; B 0 MINOR and 1 NOTE.
- **Confirmations**: 0 in each.
