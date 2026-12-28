---
id: a-stackups-rss-prints-as-complete-beside-a-coverage-that-is-nearly-all-refused
kind: issue
title: A stackup's rss prints as complete beside a coverage that is nearly all refused
status: open
opened: 2026-12-26
priority: P2
cost: M
design: true
---

**What happens.** `stackup.rs` withholds `rss` only where some parameter's
sensitivity or its distribution is missing. It does not look at the
coverage. So where a parameter's tolerance carries the build past a change
of topology, or past where the measured distance exists at all, `rss`
prints a figure that is linearized at the nominal, over mass on which the
analysis showed the build to be another one, or refused.

*Example:* a 100 mm disc over a plate, toleranced to lean ±1 mrad about its
own middle. The distance between the two exists up to about 1e-8 rad, so
almost all the mass is refused. The rate at the nominal is 0, and `rss`
prints as complete with that parameter counted as nothing. (Read in the
code on main, 2026-12-25, not run.)

**Why it matters.** ERROR-DESIGN E5 withholds `rss` "unless *every*
contributor has a measure, since a partial one is still a lie", and E4
calls extrapolating across a change of topology the usual lie of a
stackup. The gate checks the first kind of partiality and not the second.
`contribution`, the rate over the parameter's whole width, has the same
fault.

**To weigh** (it changes E5, which is ratified). The three designers of
[ev] PR 11282 each found this, and gave three rules:
- withheld where any leaf was refused because a decision turned
  (`RefusalReason::FlipCrossing`), which it names. A spent budget does not
  withhold it, since that shows nothing to be false;
- withheld where the unresolved mass passes the budget;
- withheld where the nominal's own chamber is not certified, and otherwise
  printed with the certified mass on its line.
