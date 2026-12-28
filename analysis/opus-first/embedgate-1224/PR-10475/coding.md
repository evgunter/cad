# Blind coding of A.md and B.md (PR 10475)

Coding basis:

- One row per numbered finding, at the reviewer's own severity.
- protocol.md does not say style answers are findings, so none is coded. It
  defers the BILATERAL / UNILATERAL coding rules to
  `docs/DUAL-REVIEW-PROTOCOL.md`, which was not supplied; the match rule used
  is the brief's (same defect, same place).
- "Run" means the reviewer reports a run that shows the finding itself.

## Findings table

| Id | Finding | A | B | Class | Shown by a run |
|---|---|---|---|---|---|
| F1 | A narrow reflex corner between nearly tangent plane edges, once refused at once, is now split at every depth tried because the turned chart answers `Local` (`turned.rs` *stuck* rule, about `:209-222`) | MINOR (A1) | MINOR (B1) | both | A yes, B yes |
| F2 | Five guards can each be broken alone with no row going red (`turned.rs:165`, `:219`, `:269`, `:271`, `:319`) | MINOR (A2) | — | A only | A yes |
| F3 | The PR body's axis lines (5° reddens nothing; 45° reddens five rows) are not true of this head | MINOR (A3) | — | A only | A yes |
| F4 | `present`'s doc says the cell holds one vertex, but the function is also called with several (`turned.rs:178`) | NOTE (A4) | — | A only | no |
| F5 | A sweep test's doc still says a corner of two spline edges "is not presented" (`a_plane_across_a_spline_wall…rs:168`) | NOTE (A5) | — | A only | no |
| F6 | `shared_normal` evaluates the stored surface at a turned chart point, harmless only because a plane's normal is constant (`injective.rs:6588`) | NOTE (A6) | NOTE (B7) | both | no |
| F7 | A cell stuck at two vertices, only one still stuck when turned, becomes `Local` as a whole, while the doc states the rule per vertex | NOTE (A7) | — | A only | no |
| F8 | The slow list misses new rows over the 0.25 s rule (`.config/nextest.toml:965`) | — | MINOR (B2) | B only | B yes (timed on a contended debug build; "likely") |
| F9 | Each turned ask clones and scans the whole boundary, and the per-rim image list grows with every turned vertex | — | MINOR (B3) | B only | no |
| F10 | In a cell of several vertices, a turned reading that succeeds is computed and thrown away (`turned.rs:215`) | — | MINOR (B4) | B only | no |
| F11 | *Stuck* still stands at a horn where a smaller cell reads, so the body's "a wide cell no longer says…" holds only where there is a turn (`turned.rs:216`) | — | NOTE (B5) | B only | B yes |
| F12 | `near_edges` and `near_vertices` stay the stored cell's, so a shared edge only the turned rectangle reaches is read as unshared (thought only to withhold) | — | NOTE (B6) | B only | no |
| F13 | Dispatch claims are off: "asked only where there are no such visits" is looser in the tree, and the non-orthonormal-axes case cannot arise | — | NOTE (B8) | B only | no |
| F14 | The body's "Needs #10603" is stale: it is merged | — | NOTE (B9) | B only | no |

Matching calls that could be argued:

- **F1**: the examples differ (A a line and an arc, B two arcs); the defect, rule and effect are the same.
- **F7 / F10**: same branch and same `Local` outcome, but A's complaint is an unstated rule and B's is discarded work. Kept apart. If matched, they would be one "both" at NOTE in A and MINOR in B.
- **F2**: B's table has a related surviving mutant ("only the `walls` list from the stored cell, `Local` the turned one"), but it is a different mutant and B raises no finding on it.
- **B6 to B8** also hold confirmations. Only the defect or correction in each is coded. B7's remark that `plane_part_corners` can now receive a turned presentation is also in A, under claim 7, not as a finding.

Style points made by both, not coded: the two hand-written lists (`unread_in_chart`, `posed_boundary`) and the duplicated `on_floor_by_its_chart` helper.

## Contradictions

No flat contradiction between coded findings. One partial contradiction, outside them:

1. **Whether the compiler guards new fields.**
   - A (idiom rating): "`unread_in_chart` names every field, so the compiler asks about new ones."
   - B (style Q2): "'the compiler asks' covers top-level fields only. `walk` and `facts` are cloned whole, so a chart-bound field added inside `Facts` would pass."

Tension, not contradiction (the geometry differs):

2. **Where F1 stops.**
   - A: "At 0.02 rad the turned axis reads both faces from 1e-5 down" (a line and an arc of about 0.11 m).
   - B: "For δ from 3e-9 to 3e-2 … every depth says `Local`: the turned chart … never reads or types it" (two unit arcs).

## Ratings

| | Idiom | Tests | Honesty | Verdict |
|---|---|---|---|---|
| A | 4 | 4 | 3 | APPROVE-WITH-FIXES |
| B | 3 | 4 | 4 | APPROVE-WITH-FIXES |

## Counts

| Severity | Both | A only | B only | Distinct |
|---|---|---|---|---|
| MAJOR | 0 | 0 | 0 | 0 |
| MINOR | 1 | 2 | 3 | 6 |
| NOTE | 1 | 3 | 4 | 8 |
| Total | 2 | 5 | 7 | 14 |

Both matched findings carry the same severity in each review.

- **A**: 7 findings (3 MINOR, 4 NOTE); 3 demonstrated by a run (F1, F2, F3), all MINOR.
- **B**: 9 findings (4 MINOR, 5 NOTE); 3 demonstrated by a run (F1, F8 MINOR; F11 NOTE).
- **Demonstrated and unilateral**: A 2 (F2, F3, both MINOR); B 2 (F8 MINOR, F11 NOTE).
