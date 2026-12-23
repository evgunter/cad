---
id: a-kernel-refusal-writes-glyphs-the-viewer-cannot-draw
kind: issue
title: the geometry kernel's refusals write mathematical signs the viewer draws as empty boxes
status: open
opened: 2026-12-23
priority: P3
cost: E
---

## Finding

egui's shipped fonts hold no `ℝ`, `→`, `∥`, `⊥` or `∈`, and draw each as an
empty box. The strings of the crates whose words the viewer writes itself
(`viewer`, `editor-core`, `profile`, `quantity`, `pncad`) are held to the
fonts by `every_glyph_written_is_in_the_bundled_fonts`
(`crates/viewer/src/widgets.rs`). Run over the geometry crates, the same
sweep names strings that a refusal can carry to a person:

- `ℝ³` and `ℝ⁴`: `crates/geom-brep/src/ssi.rs:950`, `:3523`, `:3628`,
  `:3687`, `:3733`, `:3809`, `:3869`, `:3954`,
  `crates/geom-brep/src/ssi/certify.rs:2988`, `:2992`,
  `crates/geom-brep/src/ssi/exhaust.rs:305`, `:1035`,
  `crates/geom-brep/src/pair_section.rs:2769`, `:3139`, `:3222`,
  `crates/geom-brep/src/pair_section/cone_torus.rs:319`, `:323`, and the
  notes of `crates/geom-brep/src/intersect.rs:259` to `:431`.
- `→` and `∥`: the blend arms' names,
  `crates/sweep/src/blend/arms.rs:925` to `:937`, and
  `crates/sweep/src/blend/battery.rs:1463`.
- `→`: `crates/mesh/src/bounds.rs:156`,
  `crates/step-import/src/geometry.rs:115`.
- `∈`: `crates/topo/src/clearance.rs:4631`.

Which of these reach the screen today was not checked one by one.

## What would close it

Those strings in words, and the crates added to the sweep's list
(`SPEAKING`). Or a font that holds the signs, shipped with the app.
