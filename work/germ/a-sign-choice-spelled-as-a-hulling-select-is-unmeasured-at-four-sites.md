---
id: a-sign-choice-spelled-as-a-hulling-select-is-unmeasured-at-four-sites
kind: issue
title: A sign choice spelled as a select or copysign hulls both sides at Interval where its sign straddles zero, unmeasured at four sites (ring_path, cones, quartic, blend arms)
status: open
opened: 2026-12-09
priority: P2
cost: M
---


Found by the R1 review of ATREST's curved-count unit (PR 8804), which
fixed one site of this shape (`geom/src/curves/conic.rs`
`anchored_roots`, ledger row F49 in `docs/predicate-dimension-audit.md`).
Filed here because `ring_path.rs` is GERM's ground; the other sites are
CONESLOPE's (`pair_section/cones.rs`), BAND's (`blend/arms.rs`) and
unowned (`quartic.rs`), so each owner should read its own site.

## The shape

A choice between two values made on a sign, through
`x.select_le_zero(a, b)` or `v.copysign(x)`. At `f64` it picks one
side. At `Interval`, where `x`'s enclosure straddles zero, it returns
the **hull of both sides**. That is harmless where the two sides are
one quantity, and wide where they are not: at F49 the hull put a root
enclosure across most of the turn, and the census refused a frustum's
side on it. Where the sign is only a choice (either side is a right
answer), the fix is to make it a `k_stats::choose` with a ledger row.
Where it is a reading (the caller wants one particular side), the hull
is the honest answer and the fix, if any, is upstream.

## The sites, none measured

- `crates/topo/src/ring_path.rs:599`:
  `normal = axis * phi.select_le_zero(-T::one(), T::one())`, commented
  "a raw pick: either is a path". A `phi` straddling zero gives
  `normal = axis·[−1, 1]`, an axis enclosure through zero.
- `crates/geom-brep/src/pair_section/cones.rs:735-738`:
  `psi = acos(b/r).copysign(s2)`. An `s2` straddling zero hulls `psi` to
  about `[−π, π]` where `acos` is far from zero.
- `crates/geom-brep/src/quartic.rs:250`:
  `x = (big_a − big_b).copysign(−q)`. Its doc argues the transfer is
  continuous at `q = 0` because `A − B` vanishes there, so the hull may
  be tight. Unmeasured.
- `crates/sweep/src/blend/arms.rs:1414`:
  `√(b² − D).copysign(t̂·toward) − b`. Its comment argues `t̂·toward` is
  `±1` at a knife and never near zero. Unmeasured at `Interval`.

## How the sites were found, and what it cannot see

The reviewer's sweep (a script over `crates/*/src/**/*.rs`, excluding
`geom-core`'s scalar implementations) parsed every
`.select_le_zero(a, b)` call with two arguments. It flagged calls whose
arms are equal up to signs, and calls whose arms mention `root`, `sqrt`,
`disc`, `acos`, `asin` or `atan`. The `copysign` sites came from a grep.
ATREST's own sweep (PR 8804's body) grepped `select_le_zero`,
`copysign`, `signum` and "cancel" wording.

**Blind spots** (as I read them; the review's own statement of them was
not available to me):
- a sign choice spelled as `if`/`match` on a decided margin (that
  escalates rather than hulls, so it is a different shape);
- a hull hidden inside a helper the patterns do not name, such as an
  azimuth's cut side (`Azimuth::near`, ledger row F31);
- a `select_le_zero` whose arms share no root-like word and are not
  sign twins (the script skips it).

## What to do

At each site, decide whether the sign is a choice or a reading, and
measure whether any caller reaches it with a straddling enclosure (a
pose at a crest, a seam or a tangency is where it does). A choice
becomes a `choose` with a ledger row, as F49 did. A reading with a
caller that reaches it gets its own row.
