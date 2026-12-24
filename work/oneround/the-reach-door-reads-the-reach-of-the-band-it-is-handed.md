---
id: the-reach-door-reads-the-reach-of-the-band-it-is-handed
kind: issue
title: The reach door reads the reach of the band its caller hands it, not the run's tolerance, so a caller's band sets what is admitted
status: open
opened: 2026-12-19
---


Filed by ONEROUND's admission-floor unit (PR 9580) at its fix pass 1,
on review 2's minor 7.

`geom_brep::session_box::stored_past_reach`
(`crates/geom-brep/src/session_box.rs`) reads its reach as
`rounding_reach(band.zero(), band.k())`, from the band its caller hands
it. At the run's band (`Band::linear`) that is the run's reach, but
nothing holds a caller to the run's band. The `d2` rows certify under a
band whose zero is 1e-9 at every run ε, so at the least ε they admit a
line origin to 2.5e6 m where the run's reach is 3.47e3 m. A band built
below the floor (the 83 `Band::new` sites of
`work/oneround/rows-construct-bands-below-the-admission-floor-directly.md`)
gets a reach under the diagonal. The door holds a band because its 106
`certify` callers carry no `Tol`, and the `witness-not-ambient` gate
refuses `Tol::witness()` in library code.

## What would close it

The door reads the run's `Tol` (`Tol::rounding_reach`), carried to it
by the certification doors, so that the reach is the run's whatever band
a caller decides under.
