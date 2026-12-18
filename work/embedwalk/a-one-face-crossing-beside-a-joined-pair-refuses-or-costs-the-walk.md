---
id: a-one-face-crossing-beside-a-joined-pair-refuses-or-costs-the-walk
kind: issue
title: A one-face crossing whose nearest exhibit is a joined pair refuses at 1e-12 and costs about 60k splits at the default eps
status: open
opened: 2026-12-11
priority: P3
cost: M
---


## Finding

Found by PR 8991's review, which brought the self-join guard into the
verdict door's verifier (`crates/topo/src/clearance.rs:6763`, the loop
over station pairs, and `Enclosure::joins` at `clearance.rs:1632`).

The fixture is the unit cube topped by `thin_fold(η)`
(`crates/topo/src/test_support_fixtures.rs:2823`): the middle row's
inner `x` at `5/3 + 2η` and `−2/3 − 2η`, `z` at 1.6. Its iso `v = ½`
passes through itself at `u = ½ ∓ s₀`, `s₀² = 1.5η / (4 + 6η)`, with a
loop `0.3375η` high. Write `k` for the loop's height over
`band.zero()`. The reviewer asked the top against itself at depth 40
and 65,536 pairs:

- **At ε `1e-12`.** With the guard off (main's verifier), every `k` of
  −4, 0.25, 4 and 64 reads `Crosses`. With the guard, each refuses
  `Uncertified { arm: Monotone }` after about 64,760 splits. Only
  `k = 1e6` still reads `Crosses`.
- **At the default ε.** With the guard, the ask still reads `Crosses`,
  but only after 60,269 splits, about 21 s an ask. With the guard off,
  all five asks took about 12 s together.

**Cause.** The guard-off `Crosses` came from an artifact pair: two
stations of one short stretch of the face, which the guard rightly
withdraws as one point at the band. The genuine pair, the two stations
far apart in `u` where the iso passes through itself, sits in a cell
pair the walk does not offer within its budget. The exhibit arm offers
a cell pair only at a fresh root, at the depth floor, and after
`max_cell_depth` splits of the pair (`clearance.rs:2798`, "The exhibit
arm"). A declined offer just splits on, and nothing points the split at
the stations the guard did not withdraw.

So this is not a wrong answer: a refusal never reads `Embedded`. At
`k > 0` the body is not embedded. At `k = −4` the iso does not loop,
but it comes within the band of a cusp. What is
lost is the diagnosis (`Crosses` with its stations becomes a typed
refusal) and time: about 60k splits where main stopped at the first
exhibit.

**Priority P3.** It needs a crossing of one face whose loop stands a
few bands high, so that the face's own short stretches confirm as
coincident beside it. The gate still refuses such a body. The cost is
a refusal's reason and the walk's time, never a verdict. That puts it
below the row this guard came from, a wrong `Crosses` on a valid body.

## What would close it

Each fixture `k` above reads `Crosses` through the door at both ε,
with the guard on, at no more than a small multiple of the guard-off
cost. A row pins it.

The cheap fix the review named is to steer the split: once a joined
pair is withdrawn, split toward the unjoined station pairs. It is not
built here because it is not local to the verifier. A verifier answers
a witness or a reason (`offer`, `clearance.rs:2417`), and the split
order is the walk's. Steering means a new channel from the verifier
into the frontier, or a third probe place in the exhibit arm (a
withdrawn pair's cell pair re-offered after one split, say). Each of
these changes what the exhibit arm costs on every question, so it
needs a measurement across the slow sets. A smaller variant may also
work: on a self pair of one whole patch, offer the cell pairs whose
stations straddle the withdrawn pair's middle point. This variant is
unmeasured.

## Is the guard still exercised once the touching split cuts across the rulings (`embedwalk/loft-cut`, 2026-12-16)

Once the touching split's collapse reading is keyed to the chart's
singular set, the pinched circle elbows stop halving their short
rulings, so they stop making the chart-apart, in-band pairs the guard
withdraws. Designer B's M1 probe (49692932299) had already seen the
elbow embedded without the guard firing. With the guard turned off
(`!over.joins(..)` read as `true`, clearance.rs's exhibit arm, PR 8991)
on the `loft-cut` head:
- the `sweep` slow set (49717620256) fails the same 23 rows as the head
  with the guard on (49713042395), each by name;
- the `topo` slow set (49717612990) fails the same 6 rows as the head
  (49713034571), plus
  `section_cert::cone_pair_search::the_general_pose_cone_rows_agree_with_the_traced_section`.
  That row is a random fuzz that never calls the clearance walk; its
  seed `0xadc3f60beda619bb` mismatched once.

So no row in the `topo` or `sweep` slow sets needs the guard at the
default ε once the cut lands; no other ε was run with it off. The
guard is not retired here: what it guards against, a one-face coincidence offered
on a pair that joins on its face, can still be reached by a body these
sets do not hold, and no row pins it any more. A row that reaches the
guard again (a pair the walk must offer before it parts in the chart)
would be the way to keep it honest.
