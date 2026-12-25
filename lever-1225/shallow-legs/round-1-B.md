# Where a drawn leg meets a line at a shallow angle

## Recommendation

**A profile's outline is a derived cache of the program its author wrote, so each piece of it owes what every such cache owes: to lie within ε of what its description says.** DESIGN already says both halves. `[intent.stored]` names "a profile's loop" among the derived caches that are "certified against" their description, and `[tolerance.residuals]` holds every cache's residual to ε. Nothing holds the outline to this today. Three parts follow.

1. **A coordinate that was written is kept (sure).** `line_to(at_x)` and `line_to(at_y)` become steps of the profile's own vocabulary, whose corner *has* the written coordinate. Today `editor-core` lowers them to `line(length)`, and the replay recomputes the coordinate as pen + heading·length. That loses the written number, and this is the brief's 23.6ε case.
2. **What the program's own numbers determine is computed, not refused (likely).** The `f64` pass of a profile program, and the expressions it reads, runs in double-double (about 32 digits). Each stored number is rounded to `f64` once, at the end. No shallow leg over written numbers then refuses at `f64`, and none is misplaced. The fillet's half-turn refusal goes too, for legs that are themselves written.
3. **What a body's face determines is refused past the rounding reach (likely).** A face's stored numbers are already rounded, and no digits recover what they lost. So a leg or an arc run onto a trace refuses where its lever passes `R`, as the least turn does. (`R` is the README's rounding reach, 2.53e6 m at ε = 1e-9.) The lever is the largest of the wall's stored datum, the pen and the leg's length, over the sine of the crossing.

**The dividing line is README's own criterion, "no re-posing removes it".** For written inputs a re-posing does remove it: go back to what was written. For held inputs none does.

**Defensible alternative to part 2 (B below):** keep `f64` and refuse at `R`, reading the lever from the outline's extent since its last written coordinate. It is calibrated well and cheaper to run. I lean to double-double because B needs four kinds of provenance on the pen, and refuses drawings whose numbers are perfectly definite.

## Premise check

- **The spike is a lowering defect, not an unknowable pen (sure).** The 900 m spike comes back by `at_y(1 mm)`, so the pen's height is a written number. In my model of the replay (`f64` against 60 digits) the 1 m leg at slope 1e-6 ends 23.6ε off, and at 5e-7 47.3ε, which are the row's figures. With the written coordinate kept, both are under 1.1e-4 ε.
- **The conditioning of a typed leg is not `max(|to|, |from|, len)/rate` (sure).** With both coordinates written their difference is one rounding, and a typed ray's rate has a *relative* rounding, so the length is good to a few units in its last place at any slope.
  - Only a computed coordinate, or a heading computed as a sum (`.turn`, a tangent), carries an absolute rounding that the rate magnifies.
- **The row's "0.09ε off" at elevation 600 m is mostly its reference (likely).** The probe compares against `x0 + run` after rounding `y0 + rise`. For the `f64` coordinates as typed I get no error above 1e-10 ε.
- **"Never reaches" is said by the wrong reading.** The rate is levered at the gap, which makes a squared slope. PR 11210's cure for that (behind the pen, or past the box) is right and stays. Its `Shallow` arm goes for written coordinates.

## What a step does, and what it says

| Step | Builds | Refuses |
|---|---|---|
| `at_x`, `at_y` | wherever they meet ahead of the pen, in the box | pen already on the line; met behind, or past the box; those two in band |
| Fillet, turn, chain over written numbers | as today, less the half-turn refusal | its own gates |
| Leg or arc onto a trace | lever ≤ `R` | lever > `R`: "this leg meets the face at so shallow an angle that the face's own rounding moves its end past the tolerance. Steepen the leg, or write its end as a point." |

The trace refusal offers no tolerance as a first ending. A looser ε is a last resort (`[tolerance.recourse]`).

**Consecutive levers multiply.** A shallow `at_y` leg whose pen a trace placed carries the wall's lever through: its lever is the first one over its own sine. This is a geometric derivative (how far the corner moves per unit the wall moves), not an estimate of rounding. A coordinate written since then resets it on that axis.

## Worked cases (ε = 1e-9, `f64`)

| Case | Today | Proposed |
|---|---|---|
| 0.1 m rising 10 µm | false "never reaches" | builds, exact |
| Canal 1:5000 over 900 m | main builds; 11210's first head refuses | builds, 3e-5 ε |
| 1 m leg at 1e-6 after the 900 m spike | 23.6ε off, silent | builds, exact |
| Same, pen returned by *lengths* | up to 260ε off, silent | builds: 3e-13 ε at 31 digits, then one rounding |
| 1e-6 onto a *drawn* line (a fillet's corner) | a quotient that nothing asks | builds |
| 1e-6 onto a *traced* side at y = 600 | 114ε off, silent | refuses (lever 6e8 m) |
| 1e-4 onto it / 1e-3 onto it | 1.1ε off / about 0.1ε off | refuses / builds |
| 1e-6 onto a trace within 1 m of the origin | about 0.1ε | builds (lever 1e6 m) |

**Least comfortable: the canal bed onto a traced wall, 1:5000 over 900 m.** Its lever is 4.5e6 m, 1.8 `R`, so it refuses. One unit in the last place at 900 m is 1.1e-13 m, or 0.57ε at this slope, so a wall two such units off is past ε. The refusal is honest, but main builds it and somebody would draw it. **Under PR 8299 this class goes to Ev:** a leg onto a face's trace at a slope under (farthest coordinate)/`R`. That is 3.6e-4 at 900 m, and 4e-6 at 10 m. At the least ε (1.37e-12, `R` ≈ 3,470 m) it is 3e-3 at 10 m.

A second discomfort: the leg may be followed by `along_trace`, where the slide moves the outline by less than ε. The step still refuses, because the piece after that starts from the slid point.

## The rule, and who is under it

**A place found by dividing by a sine matters only where a later piece takes its position from it.** An outline's straight piece *is* the line through its corners, so a corner that slides carries the next wall with it. A boolean's faces each keep their own carrier, so a vertex that slides along a shallow crossing moves the boundary by less than ε. That is why PR 9181 asks nothing there and this case differs.

| Reader | Kind of input | Disposition |
|---|---|---|
| `editor-core` `trace::reach` | written | part 1; its reach arm goes |
| `trace::ray_to`, `arc_to` | held face | reach (new) |
| `profile` `resolve_taken` (`Line2::meet`) | written | part 2. Confirmed by reading: `PathCornerTurn` asks only that the turn is definite, and nothing asks the quotient. Closes `a-line-line-fillet-near-a-half-turn-carries-the-meets-lever-unread` |
| `sugar::arc_fillet_trims`, `FilletHalfTurn` | written | part 2; `NearHalfTurn` and its recourse go, except where a leg took its position from a trace |
| `.turn`, `.tangent`, `Via`, arc lengths, long chains | written | part 2; no rule of their own |
| `geom-core` `least_turn` | a body's held directions | reach, unchanged |
| `least_turn_selected`, `one_foot::steep` | a selection; the choice of a search | not places that a body is built from |
| `topo` crossings, three-plane vertices | carriers are held | outside (PR 9181). Reasoned, not audited |
| `sweep` | reads finished outlines | inherits |

The three hand-written forms of `reach · sine − lever` become one door in `geom-core` that takes a sine and a `Lever`. Its callers are then `least_turn`, the trace steps, and a fillet with a traced leg.

## `f64` and `Interval`

- **The first pass, at the nominal, runs for every scalar and settles structure (PP1).** The refusals above live there, so both scalars refuse the same step in the same words.
- **`Interval` may refuse where `f64` builds, and never the reverse reading.** Its ends are `f64`, so a corner reached by lengths at slope 1e-6 has an enclosure about 1,800ε wide. The `f64` corner is right and lies inside it. That is the ratified split: what must account for rounding is evaluated at `Interval`.
- **A later reader that meets a wide enclosure is undecided, and names the outline's step.** Calling it a kernel defect is wrong under `[verdicts.consumers]` ("only a definite contradiction of what is stored is a defect"). I did not trace which reader says it.

## Ratified text

**Kept:** `[intent.stored]`, `[tolerance.residuals]`, `[simple.conditioned]`, PR 8299, PR 9181, and PR 6964 (the least turn).

**Changed, each needs Ev:**

1. *geom-core README, "Re-posing"*. It names the fillet's centre near a half turn as a place that "no re-posing removes". That is false where the legs are written. Ev approved it on PR 9013 as agent text ("i don't have all the context but nothing seems concerning"), and the three designers there weighed `f64` formulas only. Replace from "What is *built* from such a place" to the paragraph's end:
   > What is *built* from such a place is another matter, where a later piece takes its position from it. If the place follows from numbers that the document writes, it is re-posed on those: computed from them with digits to spare, and rounded once into what is stored. If it follows from numbers that a body holds, already rounded, no re-posing recovers it, and the reach applies. *Today's means:* a profile program runs in double-double, and a leg run onto a face's trace asks the reach.
2. *geom-core README, "No site holds a rounding bound"* reads as if it forbids the reach, which compares a lever with what the run's rounding allows. Add:
   > The rounding reach is no such bound: it is the run's admission rule, and the lever held against it is a length of the geometry. Neither estimates what a computation rounded.
3. *profile README, "Profiles as programs"*, new clause:
   > **An outline lies within ε of what its program says.** It is a cache of the program (DESIGN `[intent.stored]`). A coordinate that a step writes is the corner's own, and every other number is computed from the written ones and rounded once.
4. *editor-core README PP1* and *DESIGN `[scalars]`*: the first pass runs at double-double and hands on `f64`. The table gains a row: `Dd`, "an outline's numbers, before they are stored".

## The alternatives

- **B. `f64`, refusing at `R` with an honest lever.** The lever is the outline's extent since its last written coordinate on that axis, over the rate, and nothing where coordinate and heading are both written.
  - For: no new scalar, one instrument for everything, and well calibrated. At lever = `R` the worst true error over 200 traverses was 0.37ε to 0.49ε, at extents of 10, 100 and 900 m.
  - Against: the pen must carry whether each coordinate, the heading and each expression is written or computed. A surveyed traverse of 900 m followed by a 1:5000 fall refuses, though its numbers fix it. The half-turn refusal stays: 0.045° at 1e-9, 33° at the least ε.
  - It is a sound first step. Moving from B to double-double only admits more.
- **C. Certify each outline at `Interval` in the `f64` run, refusing where the enclosure passes ε.** This is the most literal reading of PR 8299, and it needs no levers. It lost on measurement:
  - at lever = `R` the enclosure was 5ε to 6ε wide where the error was under 0.5ε;
  - forty 45° turns followed by a *steep* `at_y` gave 22ε, where the true error was 1e-5 ε.
- **D. Treat the `f64` result as the real number and ask nothing.** It lost because a corner 23ε off reads *definitely apart* from the same corner typed as a point. That is the topological difference from rounding which `[verdicts]` exists to prevent. PRs 6964 and 9013 refused this end for the same reason.
- **E. PR 11210's first head** (`max(|to|, |from|, len)/rate` against `R`). It refuses canals that are exact and misses the spike, because it prices the size of numbers instead of where they came from.

**Is double-double worth building?** At ε = 1e-9, part 1 alone cures the natural cases. What part 2 adds is pens placed by lengths and turns, levels defined by an expression, and hairpin fillets. PR 9013 called the last the class "most likely to be geometry someone writes naturally" at fine ε. If Ev finds that need thin, build parts 1 and 3 with B.

## Confidence

- **Sure:** the principle; part 1 and its effect; written legs need no shallow refusal.
- **Likely:** part 2 over B; part 3's lever. The slopes in the class are arithmetic on `R`.
- **Unsure:** the size of the `Dd` scalar. `geom_core::exact::Dd` has + − × ÷ √ and no sine, cosine or arctangent, and the replay is generic over `Decide`, which `Dd` lacks.

## For the orchestrator

- **What I ran:** a Python model of the pen's formulas (`sim.py` and `more.py` in `/tmp/claude-0/s/270476446790/scratchpad/shallow/B`). I built nothing from the kernel. The trace figures are the brief's, matched by "one unit in the last place at 600 m over the slope".
- **PR 11210 could land its cure of the false reason now,** without the `Shallow` arm. It would refuse nothing that is right, and leave the spike as main has it until part 1.
- **An expression's rounding counts too.** `at_y(y0 + rise)` with `y0 = 600.1` ends 2.5ε off at slope 1e-5. That is why part 2 includes the expressions. Under B it needs its own flag.
- **Off the question, owes a row:** at `Interval` a chain of `.turn(δ)` multiplies the heading's width by |cos δ| + |sin δ| at each turn (`UnitVec2::turned_by`): 2.6e4 ε after sixty 45° turns. README W1 calls inherited width multiplied at every step a defect. Summing the angles before one sine and cosine would cure it.
- **Exposure to declare:** a `grep` over `docs/` printed the opening words of about a dozen `DESIGN-FORK-LOG.md` rows. I did not open the file. I read the bodies of PRs 6964, 7141, 8299 and 9013 and the comments that account `evgunter` posted on them, not PR 11210's comments.
- `sectarms/selection-over-the-enclosure` (unmerged) adds a README sentence on when a *selection* is made over an enclosure. It does not conflict with this, but edits the same section.
