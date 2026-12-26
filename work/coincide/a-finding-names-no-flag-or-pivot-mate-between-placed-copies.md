---
id: a-finding-names-no-flag-or-pivot-mate-between-placed-copies
kind: issue
title: A coincidence finding between placed copies cannot name a mate read off a flag or a pivot
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [flag-and-pivot-pose-kinds, a-flag-or-pivot-mate-is-structural-for-the-walls-and-seats-it-makes]
---

Split from `a-residual-in-two-placed-poses-names-no-solve`, whose rule
(Ev, PR 9858) names a mate for an unproven coincidence between two
placed copies wherever a placement can still carry it. Two unit cubes
each resting on one floor by a plane mate, flush at their front walls by
equal typed slides, can carry the flush as a mate of one cube's base and
front edge onto the other's, in place of its rest, one slide and its
spin. That mate reads a flag, which is not built, so the finding keeps
the general words.

Once `flag-and-pivot-pose-kinds` lands, the finding offers those kinds
as candidates under the same check.

2026-12-24: the two kinds are built (PR 10782), and a mate of either is
not yet a construction the first rung reads, so naming one would not
quiet the finding. The row waits on that.

2026-12-25: such a mate is structural now, so naming one quiets the finding,
and nothing here waits. An edit is checked by what the edited document's
mates state (`coincide/edit.rs`, `establishes`), which reads the first rung
alone: a flush pair is proven by the replay (`coincide/mated.rs`), so its
check has to ask that too.
