---
id: a-profile-failure-cites-no-site
kind: issue
title: a profile's junction refusal cites no site, so the cusp's callout docks and its where-line is missing
status: open
opened: 2026-12-13
priority: P2
cost: M
refs: [a-failure-reads-in-kernel-vocabulary, a-profile-edit-that-fails-lands-anyway]
---


## Finding

PR 9168's review (should-fix 5): a profile loop's junction cusp
(`NodeErrorKind::ProfileReplay`) carries no site:
`NodeErrorKind::site` answers `&[]` for it
(`crates/editor-core/src/eval/mod.rs`, `fn site`), so the viewer lights
nothing, the callout docks at the viewport's edge, and Properties has no
*where:* line. The junction is known only as the lever's step
(`FailureLever::DeclareCusp { loop_, step }`,
`crates/editor-core/src/eval/failure.rs`).

## Where it is being built

`ux/failed-profile-loops` (#9035's D3) draws a failed profile as its
loops with the failing site lit and the failure's callout at it. That
lane gives the profile failure its site: the junction's point in the
profile's frame, as a `SiteEntry` the site lane and
`marks::SiteMark::anchors` read. This row closes with it, and the
callout then stands on the junction.
