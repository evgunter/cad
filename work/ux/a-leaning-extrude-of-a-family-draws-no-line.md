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
