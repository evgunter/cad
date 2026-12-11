# UX — log

- 2026-12-10 — Opened. Ev asked in chat for the viewer to be driven as
  a user would and the findings filed. Drove `examples/drive.rs` (a
  debug build, on a target copied from a local lane) through a plate
  with a hole, a fillet, an oversized fillet, a path profile, a
  revolve, a two-body subtract and a variable-bound width, and filed
  what went wrong as the rows here, with Ev's own notes from the same
  chat. Nothing dispatched.
- 2026-12-10 — Ev answered in chat: defaults stay where the single
  make-and-edit path needs them, but minimal and sensible (a no-op
  path row floated); "unused" stays a finding, as a quiet warning, and
  checks in general are available and visible at a glance but not
  loud. Both rows rewritten with the rulings; the checks row's design
  flag dropped. Ev added the datum row (drawn at a fixed world size).
  The hidden-body row moved to P2 to hold the P1 slate at 30.
- 2026-12-10 — Ev: the no-op path row is a viewer-only convenience,
  not a kernel step (defaults row's design flag dropped); the default
  units stay metres and `pi rad`, so the units row is closed.
- 2026-12-10 — Ev: the revolve's axis is a reference (a datum whose
  plane is the profile's), no numbers fallback; the row is P1 (Ev hit
  it), which puts the slate over its 30 — an orchestrator's to cut or
  re-price.
