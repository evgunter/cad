---
id: two-solved-corners-agreeing-is-compared-at-their-stored-places
kind: issue
title: Two solved corners agreeing is compared at their stored places, which at f64 say which root and not how near
status: open
opened: 2026-12-14
priority: P2
refs: [9181]
---


Filed by the SCALAR orchestrator from `[ev]` PR 9181's ruling (2026-12-14).

DL5.2 (`crates/geom-core/README.md:226`) reads "two solved corners agreeing" as "a decision read at the admitted value with its bound". After 9181 an `f64` crossing's stored number says which root it is, not how near. Past the rounding reach, two independently computed copies of one root can miss it by u·L ÷ sine each, so they can read apart where the model's roots agree.

The designers left this sentence unchanged on purpose. One would append a re-posing clause; two said not to invent the comparison in ratified text before it is designed. PR 9147's guard keeps the comparison sound in the meantime, since past the reach the crossing is held in its stretch.

**Owed.**
- Find every reader that compares two solved corners or two stored roots, and decide how each is compared under 9181. A likely form is the run between the two read against the band.
- Then bring the sentence's wording in line.
