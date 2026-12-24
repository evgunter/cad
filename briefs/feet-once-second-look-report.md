FEET ONCE SECOND LOOK
**602b848d189: NOT-MERGEABLE-AS-IS, narrowly.** M1's own cases are mended. But "no part costs more than by the first reading" is false for a part over the face, and near the budget that still turns a clear of main into `Undecided(Cuts)`. No touching part read clear.

Probes: `embed/a-part-is-read-by-its-feet-once-review-1209b` (4fcbe625ed). "Main" is its two readings re-made on this head, in the same build. ε 1e-9 unless said.

## 1. The price: falsified, by `on_the_face`. MAJOR, DEMONSTRATED (code and claim)

**Why.** Say the stops clear a piece that the held distance does not, and its feet lie on the face. This head pays 3, and then `on_the_face` starts again at the whole piece and pays for each cut there. The first reading had already cut the piece, so it paid for that cut once. By count, where `on_the_face` cuts such a piece once:
- first reading: 1 + (1 + each half's own `on_the_face`), or 1 for a half that stands off;
- this head: 3 + 1 + the same for each half, and a half that stands off costs 1 here too.

That is 1 more for each such piece, 2 where one half stands off, and 3 where both do (6 against 3).

**Shown.** Torus R = 2 mm, r = 0.5 mm. An arc over the patch, `gap` inside its side, `h` bands off the face at its nearest. Turned and moved out:

| gap, h | half span | main's first reading | this head |
|---|---|---|---|
| 20 nm, 1.015 | 0.18 | clear, 1,639 | clear, 2,008 |
| 20 nm, 1.015 | 0.19, 0.20, 0.21, 0.22 | clear, 1,683 to 1,777 | handed on, the cells end `Undecided(Cuts)` |
| 27 nm, 1.144 | 0.42 | clear, 1,441 | the same |
| 208 nm, 1.579 | 0.90 | clear, 2,012 | the same |

- The counts are what was spent when the last piece was taken, so they run slightly low.
- The first family is lost over a stretch of spans and not at one lucky number.
- `ask` maps that answer to `BracketBudget`. I read these through `distance_to_face`, and not through `ask` or on a finished body.

**A lead, by inspection and not built:** let a piece cleared by its stops spend the greater of 3 and what `on_the_face` reads of it, and not their sum. By the count above that is never more than the first reading spent.

**Your other suspects:**
- *Pieces cut after their stops were read*: 1 in both forms. The count holds; the time does not (see 4).
- *The middle read alone*: unpriced in both. Held.
- *A part that stands off along some of its length*: held beside the face, since such a piece costs 1 in both. It is the worst case over the face, as above.

## 2. `will_fit`: no loss found that is its own

- The strips: all three clear on this head, 0.8, 2.4 and 7.1 s, against 0.5, 3.0 and 2.8 s for main.
- Tube circles at 1 mm: 11 readings, none lost, and two whole circles newly cleared (gaps 32 and 65 nm).
- Segments beside a cube: 6,008, none lost, none wrongly clear.
- Arcs and cubics beside a disc, 1 m: 60, none lost, one newly cleared.
- Random arcs beside and over the patch: 41 (1 m; 1 mm at 1e-9 and at 1e-12), none lost. A small sample: the losses above came only when I aimed at the budget.
- In those losses the part had already spent 2,034 to 2,049, so I put them down to the budget and not to an early look. I did not separate the two.
- My 1 m tube sweep hit its time limit after a few circles.

## 3. m1, m3, m4: done, but for one text

Each mutant turns exactly one of 34 rows red:
- budget 256: `a_part_of_a_thousand_pieces_is_read_to_its_end`;
- every piece at price 1: `a_part_of_too_many_pieces_is_handed_on_by_its_first_few`, at 4,276 asks;
- a projection's `apart` at 0: `a_straight_part_far_past_a_planes_trim_reads_no_stop`.

`FEET_BUDGET`'s doc is now true, and S3's sentence is mended. **Not true:**
- `BY_STOPS`'s doc, from "At three, then, no part costs more" to its end;
- the tracker row's "So no part costs more than by the first reading, and the budget holds whatever that could finish";
- the PR body still says "So the budget stays the second's, 256". Its banner says that it will change.

**Test gap:** no row holds a part over the face near the budget. The 0.20 half span above would do, at about 3 s.

## 4. Cost

- Parts that clear: at most 2.5 times main in the random runs, up to 4.5 s, and about 3.7 s for the dearest 1 mm circle that main also clears (main 2.0 s). That fits your 2 to 3 s, slightly over.
- **Much worse than that: a part that neither form decides.** An arc 26 nm inside the side and 1.001 bands off the face: 4.4 s by its feet here, against 0.33 s on main, before the cells begin. At 1e-12 one took 10.2 s against 4.0. NOTE, not blocking: these refused before too.

Every timing here was taken with three other probes running, so read them as ratios.

## Style

- **S9, `BY_STOPS`, sure (Q2).** The doc proves a bound that nothing in the code or the rows checks, and the bound is false. Same class as m2: an argument about sets carried over to parts.
- **S10, `will_fit`, likely (Q2).** `price(by).div_ceil(2)` is 2 for a price of 3, and the doc needs a paragraph to say why. A second constant would say it.

**Executed**: the above, and `feet_rows` with `margin_rows` (34 pass with no mutant). **Not run**: the rest of `topo`, `sweep`, clippy, the gates, the tour. **Time**: about 15 minutes, 8 of them builds.
