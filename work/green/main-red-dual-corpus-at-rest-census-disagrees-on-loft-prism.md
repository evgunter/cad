---
id: main-red-dual-corpus-at-rest-census-disagrees-on-loft-prism
kind: issue
title: m10_di_dual_corpus at_rest_census_verdicts_match_f64_at_interval is red on main's nightly: loft_prism's census reads Some(false) at f64 and Some(true) at Interval
status: open
opened: 2026-12-04
priority: P1
cost: M
---


Found by the CHROME lane on PR 8180, in its hosted probe run 47300193084 (editor-core at-rest, coincidence and mate rows, with the slow set). One row failed: `crates/editor-core/tests/m10_di_dual_corpus.rs` `at_rest_census_verdicts_match_f64_at_interval`. On `loft_prism`, the at-rest census reads `Some(false)` at f64 and `Some(true)` at Interval.

**It is main's red, not the PR's.** The same row is red on main's last two nightlies, runs 47043173611 and 47273645186. Earlier reds of this row were on other documents, `reshaped_rod` and `die_composed_tour` (`work/scalar/main-red-dual-corpus-reshaped-rod-census-disagrees-at-1e-12.md` and `work/onecopy/the-angle-reads-cleared-two-cross-scalar-census-disagreements-untraced.md`, both closed). That row's own note says a future red at 1e-12 "is most likely this meter again. Read `w` at `Polish::closest` first."

Not traced: neither the merge that turned it red nor the ε rows it is red at has been found. Owed: bisect the nightly, read the disagreement at its source per the note above, and fix whichever scalar reads it wrongly. (CHROME orchestrator)
