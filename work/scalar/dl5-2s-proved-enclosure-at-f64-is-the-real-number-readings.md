---
id: dl5-2s-proved-enclosure-at-f64-is-the-real-number-readings
kind: issue
title: DL5.2's proved enclosure of a searched root is, at f64, an enclosure in the real-number reading only, and the text does not say so
status: open
opened: 2026-12-13
priority: P3
---


Found by the composite-enclosure unit (`a-spline-crossing-on-a-trim-edge-within-its-reach-refuses`, branch `scalar/the-composite-states-its-enclosure`), 2026-12-13.

`crates/geom-core/README.md` DL5.2 admits a searched root "within the enclosure of the model's root its search proved". At `Interval` the searched doors' brackets are enclosures of the model's root. The composite's row `composite::enclosure_rows::a_crossings_bracket_encloses_the_models_root` checks this with exact rational arithmetic on the model's data. At `f64` a bracket is two adjacent scalars about the `f64`-evaluated residual's sign change, and the exact root can stand outside it by that residual's rounding:

- On a ring and a 1 km cylinder, the composite's residual-closed bracket misses the exact root by 4·10⁻⁷ to 0.057 zero bands (`enclosure_rows`' fixtures).
- The same holds of a conic's bisected bracket (`half_angle::Bisected`): it is minted the same way, though it was not measured here.

DESIGN `[simple.conditioned]` settles what the code does: at `f64` nothing charges rounding. So `f64`'s "proved enclosure" holds in the real-number reading, and the misses are within the residual's conditioning. DL5.2's sentence does not say this, and a reader can take "proved" at `f64` as exact.

The open question is a wording one, Ev's to ratify if it is taken up: whether DL5.2 should say that at `f64` the enclosure is the real-number reading's ([simple.conditioned]), or whether a row should hold `f64` brackets to a stated fraction of the band, as `enclosure_rows` does (a tenth).
