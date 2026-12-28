---
id: a-moved-sections-region-ladder-does-not-climb-on-an-undecided-certificate
kind: issue
title: The ladder of regions a moved edge's section is read over does not climb on an undecided certificate
status: open
opened: 2026-12-24
priority: P3
cost: M
---

`replace_face::region_widths` reads a moved edge's section over a wider ball
where the first cuts a loop within the band. `SectionVerdict::march_in_band`
(`crates/topo/src/offset_derive.rs`) knows that case by `SsiError::Escalated`
alone, and not a certificate that escalates (`CertificateEscalated`).

At ε = 1e-6, 3 of the 132 thin-walled tees of a review of PR 10381 refuse that
way. Whether a wider ball would serve them was not measured. Measure it first:
if it does not, the refusal is right and this closes.
