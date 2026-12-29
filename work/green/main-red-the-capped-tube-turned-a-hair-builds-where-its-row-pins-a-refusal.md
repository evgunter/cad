---
id: main-red-the-capped-tube-turned-a-hair-builds-where-its-row-pins-a-refusal
kind: issue
title: main red: the union of the capped tube turned sqrt(R escalate) builds where its slow row pins a refusal
status: closed
opened: 2026-12-25
priority: P1
cost: E
closed: 2026-12-26
---

## Measured

`sweep`'s slow row
`pi_seam_and_kiss_through_the_boolean::the_sphere_capped_tube_turned_within_a_hair_of_aligned`
(`crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs:484`) fails
on main at `909847287b`, on a clean worktree at the default ε: at
`apart = √(R·escalate)`, `tube ∪ cap` answers a body, where the row
expects the union to refuse the ruling's side by its departure
(`Expect::Departure`). The other 24 rows of the file pass there.

It fails the same way on PR 10193's branch with that main merged in, at
every ε. On that branch with main `cd08c7311e` it
passed at the default ε, so it turned between those two mains. That range
has not been bisected.

## What it may mean

`work/splice/the-turned-capped-tubes-union-refuses-a-ruling-side-its-subtract-and-intersect-part.md`
says this pin goes red when the union settles that side as `∖` and `∩`
do. If that is what landed, the row is re-pinned to the build, with its
census and volume held, and that row closes. Nobody has checked the
body's volume here, or the cap-first order, which the row does not reach.

## Done when

The row is green on main at each ε, re-pinned to what main does with the
reason, or the change that turned it is put right.

Found by NEARPOINT's sphere lane, PR 10193.

## Closed (2026-12-26): re-blessed to the build, since PR 10971

Red on main `e5036646f6d` at the default ε (GREEN, lane A, round 10,
locally): `tube ∪ cap` at `apart = √(R·escalate)` builds the tube and the
half ball, volume `8.377580409572783` (the closed form's), 4 faces, 8 edges,
6 vertices, one shell, tier 3. It passed on the 12-25 nightly `977a256b551`.
Bisected on main's first parents from there: green at `ad5741a2947`
(#10865), red at `9b3929cc23f`, BOXFINISH's PR 10971 ("a half ball on a rod
certifies"). Its change: an edge whose end is on the shared rim, and which
does not run along it, leaves to the side that the glue already holds for its
face (`leaves_the_rim`), in place of `touch_or_departure`'s reading against
the other wall. That is the second answer SPLICE's row names (the side is
moot to the result, and the union settles it as ∖ and ∩ do), so this is a
deliberate move. GREEN's round 10 PR re-pins the two `±√(R·escalate)` rows to
the build, with the census and the volume held, and drops `Expect::Departure`.
Not from nearpoint: the row's note that it failed on PR 10193's branch was
main's merge into that branch.
