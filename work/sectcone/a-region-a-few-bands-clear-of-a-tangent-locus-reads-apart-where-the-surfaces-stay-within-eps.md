---
id: a-region-a-few-bands-clear-of-a-tangent-locus-reads-apart-where-the-surfaces-stay-within-eps
kind: issue
title: A region a few bands clear of a tangent locus reads the pair apart, though the surfaces stay within ε of each other inside it
status: open
opened: 2026-12-25
priority: P3
cost: E
---


Filed by the tangent-circle-clear lane (PR 10843's review, finding 2), beside `a-tangent-circle-listed-whatever-the-region-reads-r-tan-past-it` and PR 10545's `a-tangent-ruling-clear-of-the-region-keeps-its-tangency`.

## What

An arm drops a tangency, and the guard reads the pair apart (W0), where the operation's region is decided clear of the tangent locus (PR 10545: the locus itself) or of the ball that holds it (PR 10843: `crates/geom-brep/src/pair_section.rs` `locus_listed`). "Clear" is decided at the band's scale: `cylinders::placement` reads `Outside` once the region stands a band or so past it. Two surfaces tangent along a locus stay within ε of each other over a strip about `√(2ρε)` wide about it (`ρ` the radius of their relative curvature across it), far wider than the band. So a region a few bands clear of the locus (the rows' `Stand::JustClear`, `8·escalate` clear) reads the pair apart, though the surfaces pass within ε of each other inside it.

An apart pose whose gap is inside the band escalates instead (the pose readings refuse an undecided gap). So the two readings differ on where the surfaces come within ε: an apart pair within the band refuses, and a tangent pair whose locus stands just past the region reads apart.

This is the contract both PRs chose (the module docs of `pair_section.rs` state it): a tangency is a verdict where the surfaces meet inside the region, and they do not meet there. Filed so that the choice is on record where a reader of a near-tangent Boolean result would look.

## Done when

Either a ruling that the band-scale reading is the contract (and this closes), or the drop reads the region against the strip where the surfaces stay within ε (a row with a region inside the strip and clear of the locus, both orders, three ε).
