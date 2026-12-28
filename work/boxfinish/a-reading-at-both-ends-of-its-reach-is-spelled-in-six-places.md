---
id: a-reading-at-both-ends-of-its-reach-is-spelled-in-six-places
kind: issue
title: A value read less its reach and plus it, which agree or straddle, is spelled by hand in six places, which differ in what a straddle is and whose finality speaks
status: open
opened: 2026-12-25
priority: P1
cost: M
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
