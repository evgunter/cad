---
id: a-corner-whose-twin-was-cut-away-has-no-short-way-to-be-selected
kind: issue
title: Selecting a corner whose twin was cut away takes a split of the part, and should take one step
status: open
opened: 2026-12-29
priority: P1
cost: H
---


A name that fits several places is a tie, however many of them the body still has (`crates/editor-core/src/names/README.md`,
"Verdicts and ties"). So a corner in plain view refuses where its twin was cut away. The way through today is to split the
part between the two places and to read one half.

Ev, on PR 12283 (2026-12-29): "as you suggested we probably want to make it convenient to select the right point, especially
when only one currently exists".

**A direction, not designed.** The pick offers a reference that says which place it means, and one click takes it: "the one on
this side of that plane", the plane being a flat face or a sketch plane that the author made. Two things to weigh:

- It is asked again at each evaluation. "There is no live query in a recipe" (PR 286, `docs/SELECT-DESIGN.md`) speaks against
  that. A read of one half of a split is asked again in the same way and is allowed, since the author wrote the plane.
- It may serve faces and edges that tie, and not corners alone. What it says in band, and where the side holds none or two, is
  to be said.

A design fork, weighed first (`docs/prompts/designer.md`), then an `[ev]` PR.

**Order.** `a-selected-corner-jumps-to-its-twin-when-a-cut-changes-sides` lands with this or after it, so that no corner starts
to refuse before there is a short way to select it.

## Done when

A corner whose twin was cut away is selected in one step from the refusal, and the selection says so when the edit takes that
corner away.
