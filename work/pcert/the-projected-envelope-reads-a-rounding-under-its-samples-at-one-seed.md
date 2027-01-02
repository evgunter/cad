---
id: the-projected-envelope-reads-a-rounding-under-its-samples-at-one-seed
kind: issue
title: The projected envelope reads 1.2e-15 under a sampled displacement at one seed
status: open
opened: 2026-12-28
priority: P3
cost: E
---

`pcurve_cache::envelope_lemma_fuzz::projected::the_projected_envelope_dominates_the_sampled_displacement`, on main
74793c5e99a, at `CAD_FUZZ_SEED=0xb79b0ac4c304bb72 CAD_FUZZ_EFFORT=1`:

```
Cylinder moved Carrier, the lemma: envelope 1.7930815337022765e-7 under sampled 1.7930815458930966e-7
```

The row allows `1e-9` of the sample and `1e-15`, together 1.18e-15, and the shortfall is 1.22e-15. The seed is
drawn afresh on each run, so the row goes red now and then. Whether the envelope leaves a rounding out, or the sample
carries one of its own (it is read at `f64`, off points of about unit size), has not been looked at.
