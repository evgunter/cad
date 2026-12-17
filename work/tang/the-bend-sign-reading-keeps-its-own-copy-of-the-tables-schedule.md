---
id: the-bend-sign-reading-keeps-its-own-copy-of-the-tables-schedule
kind: issue
title: The glue door's bend-sign reading walks its own copy of the tangency table's first schedule instead of reading the stations the table read
status: open
opened: 2026-11-29
priority: P3
cost: M
---


Filed by the TANG lane on PR 7870 (2026-11-29), from its review.

## What is there

`boolean::contact_verify::bend_changes_sign` decides the signed `κ_rel`
on the certification schedule's nine samples (`CERT_SAMPLES`) over the
rim, its own loop beside `tangent_pass`'s. The table refines its schedule
up to `REFINE_HALVINGS` times, and stops at its first refusing sample, so
it never reads every station; the bend reading therefore rests on the
caller's premise (the routing's `RimRouting::Seam`, tangent at every
station) rather than on the table's own first-order rows.

## What is owed

One schedule: the table hands out the signed second-order readings of
the stations it read, on the schedule it settled on, with its in-band
refusal, so the glue door decides a sign change on the table's own
stations and tangency. A nested rim whose bend changes sign between two
of the nine samples but not across them (a short negative stretch) reads
one sign today and refuses `Escalated`; the shared schedule would find
it where the table's refinement does.
