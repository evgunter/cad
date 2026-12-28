---
id: a-reading-at-both-ends-of-its-reach-is-spelled-in-six-places
kind: issue
title: A value read less its reach and plus it, which agree or straddle, is spelled by hand in six places, which differ in what a straddle is and whose finality speaks
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-25
branch: boxfinish/one-reader-at-both-ends
---

A reading at a solved place answers for every candidate by reading its margin
at the nearest one and at the farthest. Where the two agree, that is the
answer. Six functions spell it by hand:

| Function | The nearest and the farthest | Where the two part | Whose finality speaks |
|---|---|---|---|
| `geom_core::solved::decide_reaching` | floored at zero, and not | a straddle, or the refusal of the bound in band | the first bound that refuses |
| `geom_core::solved::decide_reaching_signed` | both signed | a straddle, also where one is in band and the hull of the two holds zero | either bound's, where one is final |
| `geom_brep::curve_face::cross::Along::decide_every` | floored, and not | `Neither`, with no straddle on the record | the first bound that refuses |
| `topo::boolean::edge_join::past` | both signed | a straddle; two zeros are a gate's rejection | the first bound that refuses |
| `topo::replace_face::within_eps_along` | farthest first | a straddle, under the ladder's `Kept` | the first bound that refuses |
| `topo::link::metric::settle_held` | the value alone, then moved toward zero, and away for the refusal | `Refusal::Slack`, or `Refusal::Moved` | never final: the value alone has decided |

`geom_brep::pair_section`'s `within_span` and `clear_of` are near it: two
gates on two meters, whose straddle is of the meters.

The last column is where they drift. A refusal under a reach is final only
where the value alone lies in the band (ERROR-DESIGN E6), and only
`decide_reaching_signed` reads both bounds for that. The others report the
first that refuses, which can be the one that is not final. That costs splits
and gives no wrong answer.

`Margin::less` and `Margin::less_unsettled` are told apart by prose alone: a
bound that may only shrink with the box, against one that may move either way.
A caller that takes the wrong one compiles.

**Done** when one reader takes the value, the reach and the band, and hands
back the agreed sign or which way the two part, with one rule for finality;
the six ask it, or say why they are another question; and the two margin doors
take bounds that a type tells apart, or the row says why none can.

Found by PR 11007's review.

## Closed

The one reading is a margin over both ends of a reach, `Margin::within` for a
distance and `either_way` for a signed length
(`crates/geom-core/src/predicate.rs`), which PR 11066 made. It is one decision
with one record, and final by the reading alone. That PR put `decide_reaching`
and `edge_join::past` on it. `decide_reaching_signed` and `within_eps_along`
are on it now.

Two readings are no one sign over both ends: whether a gap is past ε, and
whether a place is short of a leg's open end. They ask for one sign against
the rest, `k_stats::decide_whether_negative` and `decide_whether_positive`.

**"Final where the reading alone lies in the band" is too wide for those.** A
landing 3 nm past a leg's open end, within 4.5 nm, may be on the leg or off it,
and within 3 nm it is off. So a refusal is final exactly where the reading alone
lies in a side of the band whose two edges answer differently.

**Two of the six ask something else.**

- `Along::decide_every` answers three ways. Candidates decided on both sides
  are its `Neither`, on which a root's place is refused for its reach, and
  nothing is left undecided on the record.
- `link::metric::settle_held` decides the value alone first, and asks whether a
  slack hides that answer. Its slack is no reach that goes to none, so nothing
  under it is final.

`within_span` and `clear_of` read two meters, and `curve_pair::runs_along`
`run_of` two lengths, one from below and one from above. None is one value at
both its ends. (`run_of` was also final on the first of those lengths alone,
which grows on a smaller box; its own lane cures that as it rewrites it.)

**Three read both ends of a value whose spread is no `Reach`.**

- `geom_brep::roots::spread_readings` and `rounded_readings`, for
  `curve_face::pose`: the spread is a rounding charge in `T`.
- `topo::census::enclosure_reading`: positive against the rest, over two ends
  in `T`.
- `topo::props::settle::relation_step`: a claim against a bound, less a change
  that is a bare `f64`, read against no tolerance.

In the first two each member has its own ends in `T`, and in the third no
enclosure lies in the band, so none ends a leaf wrongly. What the first two
leave on the record is [their own
row](a-reading-of-two-ends-in-t-leaves-a-box-other-verdicts-than-its-member.md).

The two margin doors have [their own
row](two-margin-doors-for-a-bound-are-told-apart-by-prose-alone.md).
