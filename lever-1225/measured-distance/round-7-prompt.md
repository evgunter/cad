# Round 7: an axis is always endless, and a stretch of it is a projection

Ev, on question 3 of PR 11282 (does an axis end where its part ends, unless
`whole axis` is written?), in two comments:

> hm. will it lead to madness if we introduce intersections of axes and solids

> well, would it lead to madness to have a "project object onto axis"
> operation, then? yes i meant because assuming an axis is limited to the
> extent of the part is weird

A question of Ev's probes the reasons and is no lean. Judge the form on its
own merits, against `whole axis` as you signed it in round 6.

**The form to judge.** `axis of a` is the endless line, everywhere.
`project(x, onto axis)` is `{ the nearest point of the line to q : q ∈ x }`,
for any `x` (a face, several faces, a part). `whole axis` goes. So:

- leaning pins: `min offset(project(pin b, onto axis of b), from axis of a)`;
- struts: `min distance(axis of s, axis of t) = 0`;
- parallel bores: `offset(project(bore b, onto axis of b), from axis of a)`.

Answer, in under 500 words, each with sure / likely / a guess:

1. Is it better than `whole axis` in the final state? Name the best
   argument against it.
2. What does `offset(axis of b, from axis of a)`, of an endless axis, do? At
   `f64` a lean known only to within rounding, times an endless length, is
   never within ε. Refuse with the projected form offered, read where the
   two are proven parallel, or something else? What do contact rows
   that say "two axes are one" then mint and accept?
3. Is `project` onto a line closed and harmless (its image, its ends, their
   rates, a part in several pieces)? Does it have to stop at lines, and
   what is the reason that does not sound arbitrary?
4. Does anything else in E3 or the quieting table have to change?
