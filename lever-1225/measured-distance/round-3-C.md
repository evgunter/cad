# Designer C, round 3

**Point 1: A's form. The whole spread is decided zero, and the number is the mean.** I give up my own test. *Sure.*
**Point 2: the mean's rate, and the fault is `rss`'s.** `rss` should be withheld wherever the analysis found a leaf on which some decision turned. *Sure* that the fault is general, *likely* on the rule.

## 1. The test and the number

| | Is it the statement itself? | Does it depend on where the number is read? | The number at a dual scalar, tilt 0 |
|---|---|---|---|
| **A**: spread ≤ ε, mean | It implies it: *any* number taken among the offsets is within ε of every point | No | the mean's rate, linear in the parameters |
| **B**: half-spread ≤ ε, middle | Yes: it holds exactly where some number is true | The number has to be the middle | not a derivative |
| **C** (mine): farthest point from the mean ≤ ε | Yes, of the number reported | **Yes**: the verdict moves with the centroid's quadrature | the mean's rate |

- **What moved me off mine:** A's point that an approximate centroid would move my verdict. Under A it moves only the number, which is true wherever it is read.
- **What rules out B's middle: it has no derivative at tilt 0, the usual nominal.** Take a right triangle with 100 mm legs, leaning about its right-angled corner.
  - By a lean along either leg the middle's rate is 50 mm/rad. By both at once it is still 50, not 100. So the rates do not add, and E5's linearization is false for them. The mean gives 33.3, 33.3 and 66.7.
  - A dual pass does worse. With a rounding tilt of 1e-17 it takes the rate at whichever corners that tilt picked. In my script the 50 came out as 0, 25 or 50, by the direction of the noise and how ties fell.
- **To its reader**, the mean is "the average gap", and the middle is "halfway between the extremes", which no one asks for.
- **What A costs:** it refuses some faces of which a number is true, by at most a factor of 2 in the tilt. E3 should state the principle as "within ε" and give the spread as today's means, so the factor is never read as the meaning.

## 2. What a stackup says of a lean

**The rate is right.** Where the measure exists, the lean moves no point by more than ε, so its contribution there *is* nothing.

**`rss` is at fault, and not only for leans.** It is the rate at the nominal times the deviation over the *whole* distribution. That claims a deviation for a quantity over mass where the analysis has shown that the build takes another branch, or that the measure does not exist. For a hole that breaks through a wall, or any other flip, it is the same lie with a rate that is not 0. E4 already names it: "extrapolating across a change of topology is the usual lie of a stackup". So no, it is not right to stand beside such a coverage for *any* parameter.

**The rule:** `rss` is unavailable where any leaf was refused because a decision turned, and it names the decision.
- The drive already records this (`RefusalReason::FlipCrossing`, with the decisions that turned), so it needs no new record, no threshold on coverage, and no comparison on a tangent.
- A spent budget does not block it, since that shows nothing to be false. The coverage beside it says what is unknown.
- A lean toleranced to stay parallel turns nothing, `rss` prints, and its 0 is right to within ε. One toleranced at ±1 mrad turns "whether the two planes are parallel", and `rss` says so.

**This answers B's argument for the range.** B is right that a silent 0 in a complete-looking `rss` is a lie. But a range puts 50 µm of a measure that ended at 1e-8 rad into the `rss`, which is a different wrong number that also looks complete. It would fix leans alone, and with a new record.

`contribution` has the same fault. Its own doc comment calls it "chamber-exceeding by construction". It should be shown over the certified span (`chamber_span`), and over the whole box only where no decision turned.

## `miss`

It reads wherever the two directions are decided not parallel over the session box, and it does **not** ask where the lines pass closest.
- A's argument for the fence is that a crossing found between two faces lies in the box. That is true of where the *walls* meet, not of where the *axes* meet.
- The box is right as the *lever*. It is the longest there is, so whatever the kernel found not parallel over a smaller region is not parallel here too.
- B's sentence "`miss` refuses axes that are [parallel along their parts]" has to go. The kernel levers its own decision over the operation's region, which can be longer than the parts, so a recorded crossing could again be unsayable. Both measures may read one pair: pins leaning 1e-8 rad run 10 mm apart, *and* their lines miss by 0, far off.

## The text I would sign

**E3:**
> **A measure between two parts is one number that is true of every point it speaks for, to within ε, or it refuses.** The number is an offset: how far a point stands from the other part's carrier. A `gap` speaks for its inner face, read from the outer's carrier. A `distance` names no roles, and speaks for both operands. An operand with no extent adds no points. The number is the mean of the offsets. Neither it nor the verdict depends on how a face was made or where it was drawn. Where no one number is true, the refusal gives the least and the greatest offset, and a clearance says what a number cannot.
>
> *Today's means:* the spread, the greatest offset less the least, is decided zero, with no floor and no fixed length, so that any number among them is true of all. It is read along the tilt from an upper bound on the faces, which errs towards refusing. The mean is read at the face's area centroid, or midway between two.
>
> **How far apart two axes run, and how closely two lines pass, are two measures.** `distance` is the first, and needs the axes parallel along the parts. `miss` is the second: the length of the lines' common perpendicular, wherever they pass closest, which it reports. It needs only that the lines are not parallel, so that it reads wherever the kernel finds two axes crossing.

**E4, add:**
> A measure's sensitivity is the rate of its mean. A parameter that leans the parts moves their points at different rates, and the measure ends where the lean passes ε. So a rate of 0 is true while the measure exists, and says nothing of a larger lean.

**E5, the `rss` row, add:**
> Unavailable also where a decision turned on any part of the box, which it names, since a rate at the nominal says nothing past a turn.

## For the PR, and what I did not check

- The E5 rule changes a ratified row, so it is Ev's. It stands apart from the measure's meaning and could be its own question. *Worked line:* a disc's lean at ±1 mrad prints today `rss σ ≈ …` with the lean at 0; under the rule, "`rss` unavailable: whether the two planes are parallel turns inside the box".
- Not run: that such a lean's leaves are refused as `FlipCrossing` and not under another class. Its doc says that a measure's node is compared and only an assertion's is left out.
- My script is `/tmp/claude-0/s/270476446790/scratchpad/measured/C/c.py`.
