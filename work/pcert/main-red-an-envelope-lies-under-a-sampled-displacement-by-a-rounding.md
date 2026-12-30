---
id: main-red-an-envelope-lies-under-a-sampled-displacement-by-a-rounding
kind: issue
title: main red: at ε 1.37e-12 one seed's projected envelope lies 1.2e-15 under a sampled displacement
status: open
opened: 2026-12-30
---

`the_projected_envelope_dominates_the_sampled_displacement`
(`crates/geom-brep/src/pcurve_cache/envelope_lemma_fuzz/projected.rs:1236`)
fails for one seed at ε 1.37e-12, on main at 306c61e4f7e:

    CAD_TOLERANCE_EPS=1.37e-12 CAD_FUZZ_SEED=0x231f9b721609e60f CAD_FUZZ_EFFORT=1

    Cylinder moved Carrier, the lemma: envelope 1.1073362154299789e-7
    under sampled 1.1073362273645237e-7

The sample is 1.19e-15 over the envelope. The row allows 1e-15 and 1e-9 of the
sample, 1.11e-15 together. The seed is drawn anew in each run, so the row goes
red now and then.

**Not known**: whether the sample's own rounding makes the 1.19e-15 (its points
are of size 1), and the row's allowance is short, or the envelope is short.

**Done when** that is told apart, and the seed passes.
