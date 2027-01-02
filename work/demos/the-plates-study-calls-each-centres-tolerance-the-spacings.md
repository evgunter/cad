---
id: the-plates-study-calls-each-centres-tolerance-the-spacings
kind: issue
title: The plate's density sheet says ±0.05 mm on the hole spacing, and it is ±0.05 mm on each hole's centre, so ±0.1 mm on the spacing
status: open
opened: 2026-12-26
priority: P3
cost: E
---


The study's variable is `half_spacing`, with a uniform ±0.05 mm. The spacing is
twice it, so it varies by ±0.1 mm, and the certified worst case says so: the web
falls by 0.10 + 0.03 + 0.03 mm to 0.440 mm. The sources say "each hole's
centre". The density sheet's caption, which `demos/tour/src/mcplate.rs` draws,
still says ±0.05 mm on the SPACING ("study: hole spacing 3.10 mm ±0.05 mm
(uniform)"), so a reader who checks the sheet's web range against its caption
finds them apart.

**Left**: word the caption so, take the sheet's new pin
(`demos/tour/tests/mcplate.rs`), and have the hosted render workflow draw
`demos/renders-mc/plate-density.svg` again: a local pass is not committed
(`demos/hosted-render-guard.sh`).
