# Unit brief — the edge join's iso reading holds only the class gates' Zero

**Branch** `scalar/iso-reading-class-zero`, from base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c` (origin/main).
**Row** `work/scalar/the-edge-joins-iso-reading-records-the-incidence-reads-measured-margin.md`.
**Ratified text** `crates/geom-core/README.md` DL5.3: "What a certificate measured is read only by certification: a construction or a decision that needs an allowance from a check takes the bound the check decides against (the band), never the number it measured."

## What must be true

`geom_brep::pcurve_cache::chart_iso_family`'s `IsoReading::zero` holds only the Zero the class gates decided, as an `Option`, with no `MarginDiag::INVALID` placeholder; the incidence read's margin (`shown.margin()`, noted in `derive_class_zero`'s arms) is not recorded by the boolean's edge join (`topo/src/boolean/edge_join.rs` `locus_of` → `ClassZero::margin`).

## Measure first, and state in the PR body

- Who reads `ClassZero::margin`: the coincidence door, and whatever tells it to a person (a recourse, a `Display`, a log, `pncad-py`).
- What a recorded coincidence says today at `f64` where the family stood on the incidence read alone (a meridian or a parallel whose class gates decided nothing in band), and what it says after. If such a coincidence then records no margin at all, say what its readers do with `None`, and whether that is right.

## Coupled lane running now

`scalar/pcurve-door-carries` edits `pcurve_cache.rs` (the certificate's storage and the certify doors), not `chart_iso_family`. That lane's next slice (the derive doors take no incidence read) builds on this one, so keep the class gates' Zero and the incidence margin visibly apart in the code.
