---
id: main-red-a-chord-sites-fixed-offset-is-inside-the-band-at-1e-6
kind: issue
title: Main red (ε 1e-6): a_site_off_the_carrier_is_at_the_seat_its_foot_is asks that a fixed 5e-6 be past the band, which starts at 1e-5 there
status: closed
closed: 2026-12-27
pr: 11725
priority: P2
cost: C
opened: 2026-12-26
---


`crates/topo/src/chord_join/wall_ring_rows.rs`,
`a_site_off_the_carrier_is_at_the_seat_its_foot_is` (`e5a5dbbf89d`), puts its
site a fixed `5e-6` off the carrier and asserts first that this is past `Kε`. At
ε = 1e-6, K = 10, `Kε` is `1e-5`, so the assertion fails with "the site is past
the band" and the row reads nothing of the chord. It passes at the default and
the least ε.

Found by the gate of PR 11724 (run 52007655174, the one failure of 11,133 at
1e-6), which touches neither the test nor what it reads: both sides of the
assertion are the run's ε and a constant.

**Done** when the offset and the component's pad (`1e-5`, which must stay the
wider) are stated in the run's ε, or the row says it reads at finer tolerances
only.

## Closed (2026-12-27, PR 11725)

The site is now put past the band at every ε. The nightly of 2026-12-27 is red
on it at 1e-6 once more, on a main from before that merge.
