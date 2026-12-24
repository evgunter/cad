---
id: main-red-topos-and-editor-cores-recourse-rosters-miss-five-sites-at-748ca6ae39
kind: issue
title: Main red: editor-core's recourse roster misses the const MATE_POINT_HELD (slow set)
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: E
---


Found by BOXFINISH's PR 9853, running the rosters locally. Confirmed on
plain main `8247333d98` (2026-12-23), where `topo`'s roster was red too, on
four indirect sites. PR 9986 (`594c3d177a`) cured `topo`'s four, so one site
is left.

`crates/editor-core/tests/recourse_roster.rs`
`every_decided_name_is_read_and_every_site_is_listed`: a site names the
const `MATE_POINT_HELD` (`mate/coset.rs`), not declared a carrier.

**What done is.** The const declared a carrier, or the site listed with its
reason.

## Closed (2026-12-24, tracker clean-up): moot

The recourse rosters (`recourse_roster.rs` in every crate) are deleted, and `MATE_POINT_HELD` is no longer in `crates/`.
