---
id: site-census-attributes-a-parents-decisions-to-its-nested-fn
kind: issue
title: every_site_names_the_decision_it_raises reads a nested fn as top level, so a nested fn steals its parent's later decision rows
status: closed
opened: 2026-10-04
priority: P4
cost: E
closed: 2026-12-14
---

Found by both reviews of PR 4008 (r1 NOTE 6, r2 Q4) and passed on by
the JOIN orchestrator.

## What

`crates/topo/src/boolean/offer_rows.rs`'s
`every_site_names_the_decision_it_raises` attributes each decision
mention to the last line that `top_level_fn` reads as a `fn`.
`top_level_fn` accepts any `fn` indented four spaces or less. A fn
nested inside a top-level fn body (four spaces) therefore counts as top
level, and every decision written after it in the parent is filed under
the nested fn.

Witness: before PR 4008, `boolean/join.rs`' `find_match` held the
nested `fn slots` before its `escalate` closure, and the table carried
`("join.rs", "slots", "Coincide::Join", 1)` for a decision `find_match`
raises. PR 4008 moved that closure into `nearer` and the row went away.
The census followed text position, not the decision, so moving the
decision is what removed the row.

## The shape of a fix

Track brace depth (or the enclosing `fn` item through `syn`), so a
nested fn's span ends with its own body, and decisions after it belong
to the parent again.

## Slate triage (2026-10-26, CLEAVE)

- Moved to CLEAVETAIL (`work/cleavetail/`) by `git mv`, id and body unchanged: the track opened for CLEAVE's P3 and P4 tail: refusal stories, guards that cannot go red, latent soundness and hygiene. CLEAVE measured 270.5 budget points against 30 and split on its priority seam (Ev, in chat, 2026-10-26).

2026-12-14 (PR 8992): closed. The snapshot test and its `top_level_fn`
reader are deleted with the offer-site snapshot (Ev, PR 8965 Q6), so
there is no reader left to mis-attribute a nested fn.
