---
id: main-red-a-ruling-in-band-of-the-wall-row-costs-over-the-fast-set-bar
kind: issue
title: Main red: sweep's ruling-in-band-of-the-wall row costs 5.77 s on the hosted kernel job, over the fast-set's 1 s bar
status: closed
opened: 2026-12-03
closed: 2026-12-03
pr: 8095
---


## Finding

Found by GERM's lane `germ/u4d-spline-arms` (PR 8019) on its hosted
`test (kernel)` job at head `70b8e895`.

`sweep::all a_ruling_lying_on_a_wall::a_ruling_in_band_of_the_wall_but_not_on_it_is_not_on`
(`crates/sweep/tests/a_ruling_lying_on_a_wall.rs:291`) costs 5.77 s,
against the 1.0 s ceiling `scripts/check-fast-set-times.py` holds every
fast-set test to.

It is main's. Timed alone locally, three runs each, same box, same env
(`--profile ci`, `CARGO_PROFILE_{DEV,TEST}_DEBUG=0`, the dev profile's
default opt level):

| head | runs (s) |
|---|---|
| clean `origin/main` `1bb6bbf9` | 40.1, 38.5, 39.9 |
| the branch at `bf9a13a9` (main `b57364cc` merged) | 41.4, 40.2, 42.2 |

The branch's ~4% is inside run-to-run noise. The file is identical on
both heads.

**What it needs:** make the row cheaper, or give it a slow-set entry with
a reason. It runs the six booleans of a tube against a moved prism in
two poses, each moved both ways, at two extents: 48 booleans.

## Closed (2026-12-03)

The row moved to the slow set in `.config/nextest.toml`, with its cost line.

Gate run 47047379296 (PR 7739's head) timed it alone on an EPYC 9V74 runner, the median speed class, at a factor of 1.000: 5.975, 6.024 and 5.995 s. That is six times the 1 s bar for any fast-set test, so every PR whose diff seeds sweep went red on it.

Its 48 booleans now run every night. Per PR, it runs when the diff spells it or edits `crates/sweep/tests/a_ruling_lying_on_a_wall.rs`. Making it cheaper is still open to its owner, but it no longer blocks a PR.
