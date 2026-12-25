# A drawn leg that meets a line at a shallow angle: design report

## Recommendation

**A corner that a drawing places by a meeting is the corner that the written numbers give. The kernel first computes it so that a shallow angle costs nothing. Where the angle still magnifies rounding, the leg is refused exactly where interval arithmetic cannot place the corner.** There are two parts, in this order.

1. **Keep the coordinate that the author wrote** (sure). `line_to(at_y = c)` and `line_to(at_x = c)` become steps of `profile`'s own vocabulary. Their end has `c` as its coordinate, stored as written, and the quotient gives only the other coordinate. Today the step is turned into `line(length)`, so `c` is discarded and recomputed as `pen + heading · length`. That loses 1e-13 m at 900 m, and the *next* shallow leg divides it by its slope. This is where the row's 23.6ε and 47ε start. With `c` kept they become 3.5e-5ε and 2.4e-5ε, and the leg builds.
2. **Ask the enclosure about what is left** (likely). Where a leg's end is a quotient by its crossing rate, the `f64` run replays that loop up to the step at `Interval`, over the document's own numbers. It builds if the whole enclosure of the end lies within the headroom `(K − 1)·ε` of the `f64` end, and otherwise refuses. No site compares a rate with a constant.

**One question for Ev:** may the kernel refuse such a leg, and at the headroom (9ε by default) or at ε? I lean to the headroom, because ε refuses canals that people draw (table below). Part 1 is not a question: it is plainly right, and it removes most of the class.

## Premise check

- **The row's title names the wrong quantity.** The pen is not badly fixed in the "900 m up and back" case. Its height was *written*, and the lowering threw it away. That is a stored derived value standing in for what the user wrote (`[intent.stored]`).
- **"Heading rounding over the sine" is not real for a direction typed as two numbers.** Its rounding is relative, so it moves the end by a few roundoffs of the leg's length at any slope (sure).
- **The step is in the wrong crate.** A written coordinate reads no face. It is resolved in `editor-core` only because the lowering needs a pen, so it replays the prefix and refuses `Unevaluated` in previews and edit doors. As a `profile` step it has its pen, and both go away (likely; I read the code and did not build it).
- **"Who else writes `reach · sine − lever`" groups two different things.** A direction's rounding is bounded by its unit size, whatever it was computed from. A point's rounding depends on its history. So the rounding reach is a sound test for `least_turn`, and it cannot be one for a place.

## Why no test on the rate can work (sure)

The rounding reach R at ε = 1e-9 is 2.5e6 m.
- **Levered at the leg's own lengths** (PR 11210's first head), it refuses 1:5000 over 900 m, which is exact, and builds the 23.6ε leg.
- **Levered at the box**, it is sound but refuses every slope under 1.4e-3 (3464 m / R). That includes a 1:1000 sewer, and at the least ε it refuses nearly everything.
- **Levered at a length carried along the path**, it holds a rounding bound at `f64`, which PR 8299 rules out.

The conditioning depends on which numbers were written. Only the enclosure knows that.

## The cases

The figures come from my own model of the chain arithmetic, not the crate, at ε = 1e-9. "Off" is measured against 60-digit arithmetic. "Enclosed" is the farthest end of the enclosure from the `f64` end, rounding outward by one float at every operation. An enclosure that leaves exact operations alone is about half as wide.

| Leg | Off today | Off, `c` kept | Enclosed, `c` kept | Answer |
|---|---|---|---|---|
| 0.1 m rising 10 µm | 2e-9ε | 2e-9ε | 2e-7ε | builds |
| canal 1:5000 over 900 m | 3e-5ε | 3e-5ε | 1e-3ε | builds |
| 1:5000 over 100 m at 600 m | 0 | 0 | 2e-4ε | builds |
| 900 m up, back to a written height, 1 m at 1e-6 | 23.6ε | 3.5e-5ε | 1e-3ε | builds |
| the same, but back by a *length* | 58ε | 58ε | 1140ε | refuses |
| the same by a length, slope 1:5000 | 0.29ε | 0.29ε | 5.7ε | builds; refuses at ε |
| 900 m up a 0.6, 0.8 heading, then 1:5000 to a height | 0.12ε | 0.12ε | 2.8ε | builds; refuses at ε |
| onto a flat face at y = 600, slope 1:5000 | (row: 1.1ε at 1e-4) | n/a | 1.7ε | builds; refuses at ε |
| the same face at slope 1e-6 | (row: 114ε) | n/a | 341ε | refuses |

- **A leg onto a line at slope 1e-6.** If the line is a written coordinate, it builds exactly. If it is a face's trace, it refuses. An author who means the coordinate writes the coordinate.
- **Least comfortable case.** Eight 100 m reaches at about 1:10000, each given by length, at elevation 600 m, and then a last one to a written height. It is 0.26ε off, and enclosed at 4.6ε to 9.1ε depending on how the enclosure rounds. The limit is 9ε, so a real drawing can sit on it. The enclosure overstates by 15 to 35 times, because it adds up roundings that in fact cancel. The refusal is honest ("not shown") but it is about a good corner. The way out is one written height along the way.

## 1. What the document promises, and what the author is told

**Promise.** A built corner stands within the run's rounding allowance of the corner that the document's numbers give, a face that the drawing reads being taken as the body stores it. So a corner that coincides with other geometry in the document is never silently read as apart from it because of its own rounding.

A `line_to(at_x / at_y / on_trace)` then ends in one of these:
- **the pen is already on the line** (within ε): refuse, and say that;
- **shown to be met behind the pen, or past the session box**: "never reaches". This is PR 11210's reading, and it replaces main's squared slope, which is false of 0.1 m rising 10 µm;
- **the pen in the band of the line, or a meeting at the box's edge**: undecided, as in PR 11210;
- **enclosure past the headroom, or the interval replay refuses**: *not placed*. For example: "Where this leg meets y = 0.181 is not fixed by the numbers written: it runs so nearly along that line that rounding in where it starts could move its end by up to 1.1 µm. End the leg before it at a written coordinate or a point, or give this end as a point, or make the angle steeper." It offers no tolerance, because the author has a lever;
- **otherwise**: builds.

PR 11210 keeps its first three readings and drops `PlacedOnCoordinate`.

## 2. What the rule is a case of, and who is under it

**The rule: a meeting's place along a shallow crossing is asked only where other geometry is built from it.**

A Boolean's vertex slides along two carriers that are each fixed without it, so nothing else moves. In a path, the next leg starts at the corner, so a wall moves. This is the distinction that the README misses.

| Reader | Under the rule? |
|---|---|
| `editor-core` `trace::reach` | Yes. Moves to `profile`, coordinate kept. |
| `trace::ray_to`; `trace::arc_to` (an arc nearly tangent to the trace) | Yes. Neither asks today. `arc_to` was not in the row. |
| `profile` `offset_line_circle`, `offset_circles` (a fillet's centre) | Yes near a half turn, where the arc's middle moves. No at a small turn, where the arc slides along its legs. Today they use the box reach (`FilletHalfTurn`). |
| `profile` `resolve_taken` (`Line2::meet`) into `line_line_fillet_trims` | The same two sides. Confirmed: it forms the quotient and asks only the turn's sign. `work/profile/a-line-line-fillet-near-a-half-turn-carries-the-meets-lever-unread.md` is this gap. |
| A tangent joint | No. It claims nothing along the curves (PR 9013). |
| `geom-core` `least_turn`, and `editor-core`'s mate charts through it | No. Its inputs are directions, so its reach is sound and stays. |
| `mate::value::coordinates` | No. Its doc says that it is solved so that the replayed sum is accurate. |
| `topo` `offset_derive`'s and `offset_axial`'s corners | Unsure, probably not: the vertex is solved on faces moved without it. |
| `topo` `shell::walls_cross`, `chart_region` | No. They form a reading, not geometry. |
| `sweep` `blend::arms::corner_ball` (`anchor + num/det`) | Yes in form: a ball is built at the point. Unsure whether its independence gate suffices; it needs a row. |

**Final state for fillets** (unsure until measured): the same enclosure question, asked of the arc's middle, replaces the box reach. It should then build many of the hairpins within about 23° of a half turn that refuse at ε = 1e-12. Do it as a second unit. An enclosure through a square root near tangency may be wide, so measure before promising.

## 3. `f64` and `Interval`

- **At `f64`** the question is asked, as above. The enclosure only refuses, and never supplies a number or chooses a branch. DL5.3 already allows a selection to rest on certifying arithmetic "whose refusal then refuses the build".
- **At `Interval`** the step asks nothing. Over a parameter box the width is the family's and not rounding, so a limit on it would refuse every real box. The enclosure is the answer, and each reader decides or escalates.
- **At a dual** the base scalar's answer is taken. At `Sym`, the kept coordinate is the author's variable itself.
- **How they may differ.** Where `f64` builds, its corner lies in the enclosure that an `Interval` run over the same numbers gives, and that enclosure fits the headroom. Where `f64` refuses, an `Interval` run may still answer questions that do not need the place. No run answers the opposite of another.
- **A later extrude that calls this width a kernel defect is a separate bug.** An undecided enclosure is never a contradiction in storage.

**Residue, to be said in the text.** A traced face is taken as the `f64` body stores it, so rounding in how that body was built is not counted. A full `Interval` run counts it. This matches what Ev was told on PR 8299, where a plane's *stored* numbers were the model.

## 4. Ratified text

**Kept:** `[simple.conditioned]`, "No site holds a rounding bound", `[loud-failure]`, "Stored lengths", and the reach for `least_turn`. The enclosure is not a bound held at `f64`: it is what "What must account for rounding is evaluated at `Interval`, whose enclosure is the bound" describes. Ev's words on PR 6329, as quoted on 8299, are "if we actually want it accounted for then we can just use interval". Whether Ev also meant one step inside an `f64` build is an inference, so the PR should say so.

**It disagrees with itself in two places:**
- "Re-posing, never charging" says that the reach does not apply to a crossing's place, and then that it does "where the lever moves the body's own points". A Boolean's vertex *is* the body's own point. The test should be whether something is *built from* it.
- "The rule holds a reading against the numbers it reads" makes the 23.6ε leg correct, while "every computation is posed well-conditioned where its result is decided" makes it wrong. The second is the principle.

**Provenance.** `git log -S` traces the present wording of "What is *built* from such a place" to 82631d0540d, an editing commit. The substance is fork 270 (f8cc36edf54) and PR 9013. Ev approved 9013 with "i don't have all the context but nothing seems concerning", so it is agent text approved in passing, and easy to revise.

**Replacement** for "What is *built* from such a place…" to the end of that paragraph:

> **Where other geometry is built from such a place**, as a path's next leg is from its corner and a fillet's arc from its centre near a half turn, the place is part of the model, and it is the one that the document's numbers give. It is posed first from what was written: an end at a written coordinate has that coordinate. What a small rate can still magnify is asked of the enclosure: the construction is replayed at `Interval` over the same numbers, and it is built only where the whole enclosure lies within the headroom of the `f64` place. No bound on the rate stands in for that, since a point's rounding depends on what it was computed from, and a direction's does not. So a turn's pole keeps the reach.
> *Today's means:* a path's legs. *Not yet:* a fillet's centre, which reads the reach at the session box.

Add to "No site holds a rounding bound": "An `f64` build may ask an enclosure whether a place is fixed, and refuse. It takes no number from it."

`crates/profile/README.md` ("Near a half turn") changes only with the fillet unit.

## Alternatives

- **Part 1 alone, with no question at `f64`.** Coherent: "treat floats as reals, and `Interval` is loud". It is simpler and refuses nothing new. It loses because the by-length leg is still 58ε off without a word, past Kε, so a coincidence reads as definitely apart. This is the runner-up, and the state to fall back to if Ev does not want an interval replay inside an `f64` build. Part 2 can be added or removed later without touching part 1.
- **Part 1, and part 2 as a lint.** It is never silent and refuses nothing, but it hands over a body known to be possibly wrong past the band. `[loud-failure]` is against it.
- **The threshold at ε.** It is the stronger promise ("correct to within ε"), and two such places still compare safely at the default ε. It loses because it refuses a 1:5000 canal after a 900 m computed leg that is 0.12ε off. The price of the headroom: two places that are each off by nearly 9ε in opposite directions could read as apart. The enclosures overstate by 15 times or more in every case I ran, so I expect no such pair, but it is not excluded.
- **The rounding reach, at any arm.** Refuted above.
- **Replay the path in double-double arithmetic.** It would place every free drawing exactly and refuse almost nothing. It loses because it is a second arithmetic for one feature, traced faces are still `f64`, and `Interval` would stay wide where `f64` answers.
- **Promise only that the corner lies on both lines within ε.** Right for a Boolean's vertex. Wrong here, since the next wall stands at the corner.

## Confidence

- Part 1: sure. Rate tests cannot work: sure. The built-from distinction: likely.
- Part 2: likely. The headroom over ε: likely. Fillets under the same question: unsure.

## For the orchestrator

- **Measure before the PR:** the real `Interval` width of the last four table rows and of the eight-reach canal; the replay's cost; and whether any corpus drawing newly refuses. The replay should be guided by the `f64` run's record (`replay_guided`), so that it cannot take another branch.
- **Not checked:** anything on the built crate, or how the `Interval` backend rounds exact operations. My trace row models a plane at the identity frame, and a real frame adds a few roundings.
- **A known over-refusal:** a shallow leg onto a flat trace followed by `along_trace` can be harmless, and is asked all the same. I would not special-case it.
- **Rows to file or link:** `arc_to` asks nothing near tangency; `corner_ball`'s conditioning; the extrude's "kernel defect" wording for an undecided width. The line × line fillet row and `two-offset-circles-crossing-near-tangency-place-a-fillet-centre-unread-by-any-gate` should cite this rule.
- My scripts are `/tmp/claude-0/s/270476446790/scratchpad/shallow/A/p.py` and `/tmp/claude-0/s/270476446790/scratchpad/shallow/A/p2.py`. I changed no repository tree and used nothing from memory.
