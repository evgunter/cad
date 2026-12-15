---
id: main-the-stated-wrong-general-rows-cost-five-minutes-each
kind: issue
title: Main: the stated-wrong-general rows cost about five minutes each, while their doc and the timing note still read them as a fast-set row
status: closed
opened: 2026-12-13
priority: P1
cost: E
closed: 2026-12-15
---


## Measured

`topo::all a_bending_carrier_on_a_spline_wall_takes_the_general_lane::a_stated_wrong_general_row_keeps_its_term_at_f64`
is in the slow set on main: `.config/nextest.toml`'s `ci`
`default-filter` names it, which is why main's gate is green with it.
Its doc in the test file still says it "runs on every pull request", and
the timing note in `.config/nextest.toml` still reads 0.26 / 0.35 s.
Timed on hosted CI
with `probe.yml` (`-p topo`, slow set on):

- main `c7c9e8b553` (run 49066816475): **293.0 s** at `f64`, 294.2 s at
  `Interval`;
- `boxfinish/bare-fields` `beaefdc8ff` (run 49066818302): 370.4 s and
  366.9 s; and that branch's PR 9108 slow set (run 49064266786) 300.7 s
  and 300.5 s.

So it is main's, not that branch's: the two land within one runner's
spread of each other. A local stack sample spent the time in the
fitted lane's check 4 (`ssi::certify::chart_domain_limb`, reached from
`topo::pcurves::mint::fitted_door` ← `derive_face` ←
`mint_pcurves_of`, the row's last step).

What it costs on the nightly, and when it turned (0.35 s to about
300 s), were not read.

## Asks

Find the turn (bisect on the row's time) and make the rows cheap again,
or say why five minutes is their cost; set the stale doc line and the
timing note right either way.

## Closed

**The turn**, from the nightly logs: 0.27 / 0.37 s on 11-25 (`4dc697d54`), about 520 s on 11-26 (`cb4ff3025`), and 300 to 550 s since. A local bisect (f64 row, 180 s cap) puts it at PR 7738 (PCERT, merge `4c36c499e20`; its first parent `399f971088b` runs in 1 s).

**The cause.** PR 7738's knot-rectangle hold (`geom_brep::ssi::certify::chart_domain_limb`) halved every escaping piece for 16 rounds (`image_escape`). On these rows' at-rest step the bottom rim's image runs along the rectangle's `v` edge. Every enclosure leaves it by the composite's outward rounding (2.2e-16 to 8.9e-16), which halving does not shrink, so the pieces doubled each round, to about 1.6 M.

**The fix** (branch `pickup/stated-wrong-general-time`). A piece whose metered escape clears the band's zero is cut again only while its last halving shrank it. A true escape is cut as before, so the rounds still locate it. Two new unit rows in `ssi::certify::tests` cover this, each red under its mutant.

**Measured.** The rows now take 0.60 / 0.76 s on the hosted slow set (0.42 / 0.55 s on a probe). The test file's doc now says both rows are in the slow set (they are over the fast set's bar), and `.config/nextest.toml`'s timing note reads 0.60 / 0.42 s.
