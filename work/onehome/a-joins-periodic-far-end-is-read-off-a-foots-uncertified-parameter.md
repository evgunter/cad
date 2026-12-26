---
id: a-joins-periodic-far-end-is-read-off-a-foots-uncertified-parameter
kind: issue
title: A join takes a periodic cubic's whole-carrier foot parameter as a far end's parameter, which no reading certifies
status: open
opened: 2026-11-17
priority: P2
cost: E
---


Found merging main into fork 275's step 3b (`onehome/span-foot`), which retires the sampled whole-carrier foot search.

`crates/topo/src/boolean/edge_join.rs` `read_far` (from SECTARMS' `d48d7ed1ce`, "a join reads a periodic far end by its foot") inverts a far end on a periodic cubic carrier as `turn.near(carrier.foot(q, from).seed(), from)`, twice: the middle of the gone edge, seeded at `tw`, then the far end seeded there. It returns that parameter as the far end's.

A foot's parameter certifies nothing (`geom::Foot::seed`, the `on_carrier` module docs): it is a polished stationary point, which on a spline can be another branch's. The parameter is the point's only where `OnCarrier::On` certifies it (the gap in the zero) or the kind makes the foot nearest, and a periodic cubic is neither. Before step 3b the sampled search made a far branch less likely; after it, the foot is Gauss–Newton from `from` alone.

**Owed.** Read the far end's parameter off a certificate: `Foot::on_carrier`'s `On`, which reads the gap and restarts once from the Off's first kept piece where the seed's gap does not decide zero, and refuse where it does not read `On`; or hold the foot to the gone edge's span (`Curve3::foot_within`). The census row in `geom` (`a_foots_seed_is_read_only_where_it_seeds_a_search_or_a_bound`) lists the read until then.

- 2026-12-24 (tracker clean-up): `read_far` is gone; the reading is
  `walk`'s, over samples of the gone edge, and its last foot is still
  taken as the far end's parameter with no certificate. The finding
  stands.

## Read 2026-12-26 (nothing run)

Is the far end's parameter still taken with no certificate? No, by this
reading, which differs from the 2026-12-24 note above. In
`crates/topo/src/boolean/edge_join.rs`, `joined_spec` takes the walk's last
station and reads it through `Station::on`, which is `Foot::on_carrier`; it
stores the `t` that `OnCarrier::On` carries, and refuses
(`JoinCarrierUnsupported`) on `Off` and `JoinUndecided` on a refusal. The
walk's own places seed the next foot only. `t` then passes `short_of_a_turn`
with its reach. That is the first cure under "Owed". What is left is
text: the `geom` census row (`crates/geom/src/curves/on_carrier/rows.rs`, the
`edge_join.rs` entry) still says the last foot is the far end's parameter
"which no reading certifies", and cites this row. Next step: correct that
entry, then close.

## Second read 2026-12-26 (nothing run)

The code half is met: `joined_spec` stores the `t` of `OnCarrier::On` through
`Station::on`, and refuses on `Off` or a refusal; a clamped spline goes through
`Piece::spans`. Left open for the text alone: the `edge_join.rs` entry of the
`geom` census (`crates/geom/src/curves/on_carrier/rows.rs`) still says that no
reading certifies the far end's parameter, and cites this row. Correct that
entry, then close.
