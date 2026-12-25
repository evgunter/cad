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

`geom_core::solved::at_both_ends` is the one reader. It takes the value, the
reach, the band, and which signs the question tells apart, and hands back the
end that answers for every candidate, or that the two part. Its doc states the
one rule for finality.

Five of the six ask it, `decide_reaching_signed` by its parts, since that one
also tells the two kinds of refusal apart. `topo::link::metric::settle_held`
does not. It decides the value alone first, and asks whether a slack hides that
answer, so a value that lies in the band is refused before any end is read.
Here the value alone is no decision, and a reading of it would put one on the
record that nothing rests on. Its slack is no reach either: nothing says that
it goes to none, so nothing under it is final.

`within_span` and `clear_of` read two meters, and `curve_pair::arcs_run`
`run_of` two lengths, one from below and one from above. None is one value at
both its ends.

**One rule was wider than it is true.** With "final where the value alone lies
in the band", a question that answers two signs alike could be ended for good
where a smaller leaf answers it: a landing 5 nm past a leg's open end, within
30 nm, may be on the leg or off it, and within 5 nm it is off. So the sliver
has to part two of the question's answers.

The two margin doors have [their own
row](two-margin-doors-for-a-bound-are-told-apart-by-prose-alone.md).
