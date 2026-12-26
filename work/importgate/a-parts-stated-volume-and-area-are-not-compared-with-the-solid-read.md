---
id: a-parts-stated-volume-and-area-are-not-compared-with-the-solid-read
kind: issue
title: step-import: a file's own validation properties, a part's volume, area and centroid, are not compared with what was imported
status: open
opened: 2026-12-26
priority: P3
cost: M
---

## What

Many exporters state each part's volume, surface area and centroid as a
`PROPERTY_DEFINITION('geometric validation property', …)`, for a reader to
check itself by. `step-import` never reads one, and does not say so. Run on
2026-12-26: a cube of 1 mm³ whose file states a volume of 8 imports with
nothing refused and nothing on the ledger.

Three committed files state them: `wild/nist/nist_ftc_09_asme1_rd.stp`,
`wild/stepcode/sg1-c5-214.stp` and `wild/stepcode/dm1-id-214.stp`. The first
states 8.326391158987 in³, which is 136 445 mm³, as `tests/probe_vol.rs`
pins.

It ranks at P3 as a check that would catch a silent bug: the solid itself is
read as the file states it.

## What would close it

Read the properties, compare them with the body's certified volume and area,
and report a difference. How far apart the two may stand is the thing to
settle, since a file states neither its digits' meaning nor how its values
were computed.
