---
id: gate-readers-walk-brackets-by-hand
kind: issue
title: Ten gate readers find where a bracket closes with a loop of their own, beside rust_strip.matching
status: open
opened: 2026-12-24
priority: P4
cost: E
---

From the review of PR 10840, which gave the gates one bracket walk,
`rust_strip.matching`, and one scan of the production files, `site_scan.py`.
These still find where a bracket closes with a loop of their own over the
characters, in `scripts/gates/`:

- any of the three kinds of bracket at once: `closing`
  (`certify_half_refusals.py`), `close` (`reader_door_catches.py`),
  `balanced_end` (`production_sites.py`, and again in `mutation_doors.py`);
- one kind: `close_of` (`prose_no_debug.py`), `matching_paren`
  (`argmin-folds.sh`), `matching` (`told-quantity-fields.sh`, whose `<` skips
  an arrow's);
- up to a comma or a `;` at depth 0: `arm_body` (`reader_door_catches.py`),
  `first_argument` (`span-end-gap-sites.sh`), `end_of`
  (`escalation_rungs.py`), `statement_end` (`argmin-folds.sh`,
  `viewer-rosters.sh`).

They differ in what they return where nothing closes (`None`, the text's
length, its last index) and in whether the index is the bracket's or the one
past it, so a shared walk takes those as arguments and each caller's
self-test holds its own answer. `rust_strip.matching` counts one kind;
The deleted `cover_kind_match.scan_to` walked all three by a regex, up to a set
of stops, and is the shape to lift
(`git show ea64486b4f9:scripts/gates/cover_kind_match.py`).

What it is worth is one definition in place of twelve: none of the gates
above costs more than 7 CPU seconds
(`the-lint-jobs-gates-step-is-back-at-three-minutes`).
