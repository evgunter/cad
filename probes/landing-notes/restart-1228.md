# Restart, 2026-12-28 07:50Z

The account's weekly limit stopped every session on the evening of 2026-12-24.
It is back. Runs you had in the background are probably dead: look before you
wait for one.

**The two bases**
- `origin/embedgate/gate` is at `b9e4e59b09c0124343b970592c916408a44ffac1`:
  the tip you knew (`964c5cc40d`) and PR 10518.
- `origin/main` is at `405b44efc9d`, about 1,700 merges past where you left it.
  Merged since from here: 10411, 10603, 10683, 10578.

**A PR into the gate** takes the gate's tip and never main.

**A PR into main** takes main now, before anything else. Almost all conflict.
- PR 11713 removed `UnitVec3::{squared, checked, held, through_isometry}` with
  no text conflict to warn of it: a direction is made by `UnitVec3::along` and
  turned by `RigidMotion::turn`.
- New kinds of face on main: the spheroid (PRs 10328, 11690) and the elliptic
  cylinder (PR 10460). A `match` over surface kinds that you add has to answer
  for them.
- PR 9980 (one view of an edge's ends), PR 11444 (a horn of two arcs, in
  `injective.rs`), PR 9588 (a proof claims only what is true of every value an
  enclosure holds) and PR 11642 all touch this program's files. Read each where
  it meets yours, and see whether your unit is still needed.
- Coming, not merged: LEVER's PR 10741 (corner readers take the edge's own
  side; the one after it removes `validate::{InCorner, TieReads}`,
  `corner_holds_side`, `tied_vertex::{leaving_inside, turn_of, both_straight}`)
  and EMBEDSMOOTH's PR 10403 (`Tier3Facts::closes` goes). Whoever is second on
  main ports the other's uses.
- Read `CLAUDE.md` and `docs/prompts/implementer-discipline.md` on main again:
  they may have changed.

**After the merge**, run what the merge could have moved (your own rows, the
rows of each file you resolved, topo's fast set at 1e-9, 1e-6 and the least ε
1.37e-12, the doc gate, clippy, the gates), and not the whole slow set unless
your message says so. Say in the PR body what ran on which commit. Then one
push.

Report the full head, the merge base, which conflicts needed judgement and
what is red, each with the same test on main.

**Added 07:50Z.** Read PR 9588 closest of all if your unit is in
`injective.rs` or `cover.rs`. It removes the few-ulps slack from the touch, the
reach and the sheets' overlap: a cell is empty only where every value of the
line lies past it (`vacuous`, `Behind`, `EmptyCell`), and a sheet is missed only
where every value of the extent's ends misses it. A reading of yours that
answers for a dropped strip may have nothing left to answer for. Say so before
you resolve conflicts, rather than after.
