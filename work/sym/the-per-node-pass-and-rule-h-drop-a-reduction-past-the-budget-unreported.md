---
id: the-per-node-pass-and-rule-h-drop-a-reduction-past-the-budget-unreported
kind: issue
title: The per-node A/B pass, its EARLY_AB_TERMS wall and rule H's rewrite drop a reduction past the budget without the decision reading Budget
status: open
opened: 2026-12-10
priority: P3
cost: E
---


Found by the `sym/lowterms` fix pass's sweep for budget effects that
neither freeze nor report (`the-mitres-feet-distance-freezes-at-sym`,
its fix-pass entry), on main's ground.

The fix pass made four such effects note `form::fell_short`, which
`form_in` reads per node (`Session::budget_short`) and
`froze_on_its_budget` reads, so a decision they leave unproven says
`Budget`. Three more sites in `form_in` (`crates/geom-core/src/sym.rs`)
fall back to the unreduced form on the budget and report nothing:

- rule H's product rewrite: `turn::linearise(..).filter(within)`, the
  form kept as built past the budget;
- the per-node A/B pass skipped outright for a form past
  `EARLY_AB_TERMS` (512) terms;
- the per-node A/B pass's result dropped past the budget
  (`reduced.filter(|g| within(budget, g)).unwrap_or(f)`).

Each keeps a form that a larger budget might have reduced, so a
decision it leaves unproven reads `Otherwise` where `Budget` is the
cause. They predate lowest terms; the fix pass did not change them,
because each moves recourse labels on main's documents and none was in
its adjudicated list.

Done when each notes the budget as the four do, with the census's
recourse movement recorded, or this row records why one is not a
budget effect.
