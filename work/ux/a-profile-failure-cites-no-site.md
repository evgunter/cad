---
id: a-profile-failure-cites-no-site
kind: issue
title: a profile's junction refusal carries no site entry, so Properties has no where-line for it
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

## What remains (narrowed at PR 9163)

PR 9163 (`ux/failed-profile-loops`) built the callout half. A failed
profile stands in as the loops it wrote, a junction-cusp refusal's place
is lit at the stand-in's cut tip, and the callout anchors there instead
of docking at the viewport's edge.

What remains is the site entry and its where-line.
`NodeErrorKind::site` still answers `&[]` for `ProfileReplay`, so the
Properties pane has no *where:* line for a profile's junction refusal,
and the site is known only through the stand-in. The row closes when
the profile failure carries its junction as a `SiteEntry` (the point in
the profile's frame), which the where-line and
`marks::SiteMark::anchors` both read. The callout then reads that entry
rather than the stand-in's tip. When it closes, a test pins a cusp
specifically: 9163 has none.
