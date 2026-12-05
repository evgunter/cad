# PR 8033 — your two additions at depth 20, ruled (07:18Z 2026-12-05)

Read: depth 20 built, re-survey clean on every surface and the cone's tilted
sections, arc 58 a static row. No objection to either addition; each with
conditions. Neither needs you to stop the mutant run: fold them in before the
corpus pass.

## The per-part budget (`PART_RESTRICTIONS` = 512): stands

A 2^20 path may not ship unguarded, and you found it by a mutant and then by
an input. Conditions:

1. **What exhausting it does.** It must be the same thing reaching the depth
   cap does: stop halving and read the parts as they stand (which refuses
   where a part reaches the singular set, and otherwise gives a sound, looser
   bound). The budget may not be a refusal of its own for an input whose parts
   would read. Say which it is today; if it refuses outright, change it and
   add a row with a part that exhausts the budget and still gets a bound, if
   such a part can be built (if none can, say why at the constant).
2. **That it does not bind on real input.** Over the 300-seed surveys and the
   corpus pass, record the largest restriction count any part takes and put it
   in the PR body beside the 512. If anything on a surface reaches the budget,
   tell me before the push.
3. **Its doc** says what it guards (a part that stays wide however it is
   halved: the count doubles per level) and what 512 rests on (the worst
   legitimate part's count at the shipped depth, by name of the case), with no
   unguarded number beyond those.
4. **The clock-held row** is acceptable with your margins (5 ms and 18.7 s
   about a 2 s bar) and must sit where the gate's time bar does not red it on
   a slow runner; say in its doc that the bar is a factor of several hundred
   from either side. If the restriction count is already observable without a
   seam added for the test, assert the count instead; do not add a seam for it.
5. Your earlier sentence that the cost is linear in the depth is true of a
   part that reaches the axis at a point and false of one that stays wide.
   The constant's doc carries both halves.

## The fuzz rows' allowance at 2.0: stands, and say what it gives up

It is not widening to fit only if the text is straight about three things:

1. **2.0 is the halving factor, not a bound.** You wrote that a spread bound
   is not a theorem; the row's doc says the allowance is where the rule's own
   constant sits and that the measured worsts are well under it.
2. **It would not have caught today's seed.** Arc 58 read 1.718 at depth 6,
   under 2.0. The static arc-58 row is what holds that defect now, and the
   search reds only on a spread past 2 (at depth 6 it had those too: 3.8 and
   182 in the near-pole bands). Say this in the PR body where the allowance
   is explained; it is the cost of an allowance that cannot flake on a sound
   tree.
3. **The measured worsts per surface** (sphere by band, cylinder, torus tube,
   cone tilted) in the PR body, with the seed count, and on the P3 row for
   the unproved spread, so a later reader can tell a drift from 1.4 to 1.9
   that the search will not red.

1.5 and 1.7 were not what flaked: a real defect was. I am not asking for them
back, and I will put the choice of 2.0 to the addendum review as a judgement
of mine to attack.

## Order

Mutants (running), then these two, then the corpus at depth 20 with what
moves, the teapot row, the 1e-12 times, peaks and splits, the pre-push list,
main's reds, one push, the report.
