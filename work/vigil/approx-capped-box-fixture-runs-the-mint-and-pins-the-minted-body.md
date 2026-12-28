---
id: approx-capped-box-fixture-runs-the-mint-and-pins-the-minted-body
kind: issue
title: box_with_approx_cap skips mint_pcurves, so the suite pins the un-minted body's refusals and never the meshable Approx-capped box
status: closed
opened: 2026-09-22
closed: 2026-12-24
priority: P3
cost: E
refs: [tessellate-refuses-approx-face-without-caches]
---


Filed by the TESS orchestrator from the Approx-face survey
(`tess/approx-face-survey`, `d423d1b46`), 2026-09-22.

`crates/sweep/tests/common/approx.rs::box_with_approx_cap` builds the
`Approx`-capped box through the public doors and deliberately does not
call `topo::mint_pcurves`. Since EXCH's PR 1798 (the LINE-carrier limb
of the seam class, 2026-09-17) the mint succeeds on that body and it
then meshes (6 patches), weighs (volume 4.000…) and passes tier-3
check 7, at six (d, ε) rows — measured by the survey's probe
(`crates/sweep/tests/tess_approx_survey_probe.rs` on the branch). The
suite's only rows on this fixture (`verbs_offc_consumer::the_walls_a_
placed_approx_capped_part_still_meets`) pin the UN-minted body's
refusals and would keep passing whatever the mint did. Wanted: the
helper runs the mint (or a sibling does), and a row asserts the minted
body meshes, weighs and validates — the only in-tree `Approx` body
built through the public doors that exercises the LINE limb. The
survey's probe is the row's starting point.

Moved from TINT to CIW on 2026-11-20, by `git mv`, when TINT merged into CIW: TINT held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CIW carries.

## Closed (2026-12-24, tracker clean-up): fixed

`box_with_approx_cap` (`crates/sweep/tests/common/approx.rs`) now ends with a
whole-body `mint_pcurves`, and its doc says so: "the body is valid at rest and
weighs". Eleven suites build on the minted body, and `verbs_offc_consumer.rs` holds
the tier-3, volume and tessellation readings of `Approx`-faced bodies.
