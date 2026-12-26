---
id: main-red-boss-unions-two-revalue-rows-read-a-laundered-contact-crossing
kind: issue
title: Main red: boss_union's two revalue rows read ContactRead::Crossing as laundered, and its apart row's count has moved
status: open
opened: 2026-12-24
priority: P1
refs: [10503, 10267]
---

Read by the ATTEMPTS pair-walk lane at `6cf1e6e438` (PR 10267, main
`cc226939dc` merged; ε 1e-9), before any change of its own. Both rows are in
the slow set. Not run on main itself, and what moved them is not traced.

- `editor-core` `revalue_corpus::revalue_boss_union`: the laundered
  predicates are `geom_brep::ContactRead::Crossing`, where the row wants
  none.
- `revalue_corpus::revalue_boss_union_apart_to_its_parting`: the same
  predicate, and `(2949, 2544)` decisions and checks before the parting,
  where the pin is `(2955, 2540)`.

`work/embedsmooth/revalue-declared-tangency-reads-a-contacts-touch-that-does-not-re-value.md`
has the same predicate on `declared_tangency`, so the cause may be one.

PR 10503 moves the second row's count to `(3029, 2158)`: a reading that
several pairs share leaves its decisions with each of them. Whoever re-pins
it reads the count after that PR.

**Nothing is laundered in either row any more** (2026-12-25, SCALAR): on main at
`aff0a06fae8` the first is green, and from PR 10503's merge on (`a2fb4141477`)
the document runs in step to its end under the apart move, with no laundered
predicate. What is left is the pins:
`main-red-two-revalue-rows-count-other-steps-since-10657s-pins`, its last
section.
