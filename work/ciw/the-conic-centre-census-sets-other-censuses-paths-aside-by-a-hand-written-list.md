---
id: the-conic-centre-census-sets-other-censuses-paths-aside-by-a-hand-written-list
kind: issue
title: conic_centre_census.py sets every other listed path aside by a hand-written list that each new listing has to grow
status: closed
opened: 2026-12-13
priority: P3
cost: E
refs: [9047, 9004, 8459, 8457, 8965]
closed: 2026-12-15
---

Found by the second review of BOXFINISH's PR 9047. Filed on CIW because
CIW holds the census rule (PR 8965) and `work.py territory` assigns the
script to no program.

`scripts/conic_centre_census.py` reads every `clippy::disallowed_methods`
diagnostic the lint job's forced pass reports, and counts as a read of a
conic's centre every one that a hand-written list does not set aside:
`SYSTEM_LIBM` (a regex), `FRAME_MINTS` (a tuple), and since PR 9047
`ANCHOR_PLACE` (a tuple). That is a second copy of `clippy.toml`'s
partition of its own listing, kept in step by hand: a new listed path
counts as a conic-centre read until someone adds it here. Open PRs 9004,
8459 and 8457 each add listed paths and will each have to grow it.

The census could select the conic centre doors it holds (a list it
already has as `DOORS` in `scripts/gates/conic-centre-reads.sh`), or read
`clippy.toml`'s own grouping, rather than excluding everything else.


## Closed (branch `census/conic-centre-counts`, 2026-12-15)

The census now counts only `geom::Centre`'s two datum doors, which it selects by name (`CENTRE_DOORS`). Every other listed path is ignored. The reads and frame-mint counts are deleted; each such use carries its `#[expect(reason)]` as its marker (`census-site-marker-conversions`). So no exclusion list is left to grow.
