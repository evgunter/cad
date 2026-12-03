---
id: a-germs-second-order-sign-is-spelled-twice
kind: issue
title: A germ's second-order sign is spelled twice: geom_brep::tied_germ_turn and link::second_order::cusp
status: open
opened: 2026-12-03
priority: P2
cost: M
refs: [tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact, 8059]
---

## What

Named on PR 8059 (Decided on PR 8059 (Ev, 2026-12-03)). The second-order sign of two tied germs is read
by `geom_brep::tied_germ_turn` (`crates/geom-brep/src/enters.rs:697`)
and by `link::second_order::cusp` (`crates/topo/src/link/second_order.rs:66`).
The latter's doc says it reads the same sign but not through
`tied_germ_turn`, because that decides through `dihedral::decide`, a
levered reading the link's doors keep out (S4), and charges no
first-order residue.

## What is wanted

Decide whether they are one rule with two decision policies, or two
rules:
- If one rule, give the sign one home with the policy a parameter.
- If two rules, say what each accepts that the other does not, in one
  line at each site.

Tier 3's tied-vertex fact
(`tier-3-decides-a-tied-vertex-and-keeps-it-as-a-fact`) is about to
become a third reader of the same sign, so this row is best settled
with it or just before it.

