---
id: a-leaning-extrude-of-a-family-draws-no-line
kind: issue
title: A leaning extrude whose depth or slide reads an index draws no line along itself while it is selected
status: open
opened: 2026-12-24
priority: P3
cost: E
---

While a leaning extrude is selected the picture draws the line it runs
along (`marks::slant_line`, `crates/viewer/src/marks.rs`). It reads the
extrude's translation under the document's nominal environment
(`Doc::nominal_env`), which binds no index. So an extrude whose depth or
slides reach an index (`slide x = scalar(k) * 5 mm`) has no translation
there, and no line is drawn. Each member leans its own way, so the line
is one per member, each read in the member's own environment
(`Doc::member_envs`).

By reading and not by a run, on `lathe/document-slides`.

## Read 2026-12-26 (nothing run)

- Confirmed: `slant` (`marks.rs`) calls `extrude_translation(held,
  doc.nominal_env())` and returns `None` on its failure.
  `extrude_translation` (`eval/slots.rs`) takes any `VarEnv`, so a member's
  environment can be handed to it unchanged.
- There is a second stop after it. `slant` then reads the profile by
  `eval.read_port` and `eval.value`, one value: where the profile is itself a
  family this likely gives none, so each member's profile has to be read too.
- `slant_line` keeps only drawings where `output_of(..) == Some((node, 0))`,
  body 0. One line per member has to match each drawing's body index to that
  member's slant, and not map one `(foot, dir)` over them all.
