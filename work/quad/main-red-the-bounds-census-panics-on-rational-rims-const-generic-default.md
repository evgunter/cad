---
id: main-red-the-bounds-census-panics-on-rational-rims-const-generic-default
kind: issue
title: Main red: geom-core bounds_census every_sole_bracket_bound_door_is_in_the_roster panics on rational_rim.rs's const-generic default
status: closed
opened: 2026-11-30
priority: P1
cost: E
refs: [source-scanning-censuses-are-a-tripwire-on-ordinary-rust]
closed: 2026-12-01
---


## Finding

`cargo nextest run -p geom-core -E 'test(every_sole_bracket_bound_door_is_in_the_roster)'`
panics on main. STRUT's lane B saw it locally, 2026-11-30. The census's
source scanner cannot parse
`<const K: usize = { super::taylor::ORDER }>` in
`crates/geom-brep/src/props/rational_rim.rs`, which came in with
`accfdef6f4` ("quad: key round 0's cached terms…").

The census class is `work/ciw/source-scanning-censuses-are-a-tripwire-on-ordinary-rust.md`.
This row is the instance. Either the scanner learns const-generic
defaults, or the site is spelled so that the scanner reads it. Which
of the two is the census owner's call, so coordinate with CIW. The
sibling census red on reach.rs and separation.rs is
`work/green/main-red-the-bounds-census-misses-two-sole-bracket-sites-in-reach-and-separation.md`.

Not re-measured on a hosted run, since main's PR CI runs this census
only when geom-core is in the diff. The nightly is where it shows.

Signed: (STRUT orchestrator)

## Closed

Fixed on `quad/census-const-default` by spelling `RationalJets`' default
the way `taylor::Jet` spells its own (`const K: usize = ORDER`, with
`ORDER` imported) rather than as a braced path expression. The census
no longer panics in its scanner (bounds_census.rs:617 on main). It now
fails only at the roster assertion (:803), and only on the two GREEN
sites (`sweep/src/blend/reach.rs`, `topo/src/separation.rs`), which are
`work/green/main-red-the-bounds-census-misses-two-sole-bracket-sites-in-reach-and-separation.md`.
