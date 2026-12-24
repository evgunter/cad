---
id: token-censuses-in-scripts-gates-are-blind-to-a-use-as-rename
kind: issue
title: Most token censuses in scripts/gates read a censused name by its spelling, so a use … as rename (or an alias module) carries a site past them
status: open
opened: 2026-12-14
priority: P3
cost: M
---

Found by SCALAR's review of PR 9209 (the net entry's census, `from-computed-sites.sh`): `use geom_core::solved::admit_net as net_door;` and `use …::net_certificate_seal as seal;` carried a call and a seal impl past a census that matched the literal names, with all 74 gates green. PR 9209 made that census read by name (any mention of either word outside its home that is not a listed call or impl reds, `use … as` included). This row is the class.

## Measured, 2026-12-14, over the headers of the 74 `scripts/gates/*.sh`

- **Refuse or read a rename**: `bare-rounding-allowlist.sh` (a root re-export, `as` rename included, is read as the same name), `certification-doors.sh` (a module renamed `…::certification as c` is read; a re-export reds), `engine-leaves.sh` (a second name, `use … as Q`, `use crate as C`, `type Q = …`, is refused outright), `raw-measure-door-sites.sh` (a `use … as` rename counts as a spelling), and `from-computed-sites.sh`'s net entry census (since PR 9209).
- **State it as a known gap**: `certify-half-refusals-propagate.sh` (a `use`-renamed path), `least-band-on-a-door.sh` (a name a `use … as` gives), `least-turn-selected.sh` (a `use … as` rename is not followed), `lever-sources.sh` (a `use … as` rename of `Lever`), `reporting-margin-door.sh` (a re-export or `use … as`), `rung-holds-one-home.sh` (`Rung::Answers` behind an alias or a `use … as`).
- **Say nothing**: the other 63. Not every one censuses a name (some read files, counts or workflow text); which of them a rename defeats is what this row asks.
- `from-computed-sites.sh`'s main census and `from-f64-allowlist.sh` name the neighbouring gap, an alias binding (`let lift = T::from_computed;`), as known.

## What would settle it

For each gate that censuses a name, either refuse any other spelling of that name (a `use` of it, an alias module, a `type` alias), as `engine-leaves.sh` does, or say in its header that a rename passes. A shared reader in `lib.sh` that lists a name's mentions other than its listed shapes would serve every census at once.

## A second shape, 2026-12-14 (SCALAR, PR 9209's review probe): a listed name in a nested module

A census that keys its roster on `file:fn` or `file:Type` reads an item of the listed name declared in a nested module of the listed file as the listed one. The probe: inside `crates/geom-brep/src/pcurve_cache.rs`, `mod zz { struct RowAdmitted; impl geom_core::solved::net_certificate_roster::Listed for RowAdmitted {} fn certify_general(…) { geom_core::solved::admit_net(…) } }` compiles, and all 74 gates stay green: `from-computed-sites.sh`'s net entry census reads the call as `pcurve_cache.rs:certify_general` and the impl as `pcurve_cache.rs:RowAdmitted`, both listed. The statement view knows the last `fn` a file declared and the type an impl names, not the module path either stands in.

The fix looks cheap: the shared reader already walks a file's braces, so it could carry the enclosing `mod` path into a record (`pcurve_cache.rs::zz::certify_general`), and a roster keyed on that path would refuse the nested item. Short of that, a census could refuse any `mod` block declared in a file that holds a listed site.
