Designer B, round 3: I give up the middle and the range, and sign A's pairing: the whole spread within ε, and the mean as the number.

**1. The test and the number: whole spread, mean (`sure` on the mean, `likely` on spread over C's test).**
- **The middle fails, on a ground none of us had named: its rate is not linear.** On the triangle (0,0), (1,0), (0,1), leaning about either axis moves the middle at 1/2 per radian. Leaning about both at once also moves it at 1/2, not 1. At tilt 0 that breaks the chain rule and any `rss` over two parameters. The mean, at the centroid, gives 1/3 + 1/3 = 2/3.
- **C's test is the statement itself, word for word**: the farthest point is within ε of the mean. It does depend on a place, though. An approximate centroid moves the verdict, a hole cut in a face moves it with the outline unchanged, and over a box the centroid's width enters it.
- **The whole spread depends on no place**, and it implies the statement for *any* place inside the faces' hull. So the number is true of every point even where the centroid is approximate.
- In round 2 I called the spread "twice as strict for no reader". That was wrong: its use is keeping the verdict apart from the place. The cost is that it sometimes refuses where a number would be true: up to 2ε of spread on a disc or square, 1.5ε on the triangle leaning toward a corner. E3 should not claim otherwise, and my text below does not.
- C's test is sound, and I would accept it. Either can be changed to the other later without changing what a measure means.

**2. A leaning parameter: the mean's rate, with words. The fault is `rss`'s (`likely`).**
- My argument was that a 0 is silently counted in an `rss` that prints as complete. The fact you give shows that this is not about leans. `rss` never looks at the coverage, so it prints as complete for *any* parameter whose spread the measure does not survive, with a rate of 0 or of 50.
- A range would have patched one case and put a 50 µm contribution beside a quantity that ends at 1e-8 rad.
- **`rss` is not right to stand as it does beside such a coverage, for any parameter.** But refused mass can also be a spent budget where the measure does exist, and E5's own example has 5% refused. So withholding it at any refused mass is too strong, and a percentage would be an arbitrary constant.
- **What I would do:** `rss` is unavailable where the nominal's chamber is not certified (`Chamber::LocalOnly`), since then no rate in it is certified over anything. Otherwise its line states the certified mass it stands beside. The first half needs one more kind of blocker and no new record.
- **What that leaves:** a drive that splits finely enough can certify a tiny leaf about the nominal, and `rss` then prints, with its certified mass near 0% on the same line.
- This is an E5 defect of its own and should be its own tracker row, not part of this change.

**Also: when `miss` exists.** Where the axes are decided *not* parallel along the parts, by the same reading `distance` makes. So exactly one of the two reads, or both are undecided.
- **No session box:** I agree with C. The closest place is reported and never tested.
- **Not C's box-long lever:** it would admit tilts so small that dividing by them loses the digits. At 1e-11 rad and 10 mm apart, rounding alone is about 1e-7 m, or 100ε.
- **To check:** that the kernel's own lever for "these axes cross" is never longer than the parts' stretch. If it is, a recorded crossing could fall where `miss` is undecided, and the two should share one lever. (`unsure`; I have not traced it.)

## E3, final text

> **A measure between two parts is one number that is true, to within ε, of every point it speaks for, or it refuses.** The number is an offset: how far a point stands from the other part's carrier. A `gap` speaks for its inner part, read from the outer's carrier, since its operands have roles. A `distance` has none, and speaks for both. An operand with no extent, such as a written datum, adds no points. Neither the verdict nor the number depends on how a face was made or where it was drawn.
>
> **It reads where no two of those offsets differ by more than ε**, with no floor and no fixed length, and the number is their mean. Where it refuses, it says by how much they vary and at what angle the parts stand, and a clearance states what is meant. *Today's means:* the spread is the range of the faces' points along the tilt, bounded from above, which errs towards refusing. The mean is read at the face's area centroid, midway between the two for a `distance`, and at the centroid's station along an axis.
>
> **How far apart two axes run, and how far two lines miss each other, are two measures.** `distance` is the first, and reads axes that are parallel along the parts. `miss` is the second, and reads axes that are not: the length of their common perpendicular. It is a fact about the two lines wherever they pass closest, and it reports that place.

## E4, final text to add

> **A measure's sensitivity is the rate of its mean.** A parameter that leans the parts moves their points at different rates, and the measure ends where their spread passes ε. So the row says that the parameter leans the parts and at what lean the measure ends, and a rate of 0 does not say that the lean does not matter.

## For Ev

- **Decisions:** the rule itself, since it replaces "both operands together"; `distance` speaking for both; and `miss` as a new word. The test and the mean's rate are consequences, to be stated in the PR body.
- **Run before the PR:** C's two struts, to see that the `AxesMeet` row appears in a real build. I have built nothing in any round.
- I stopped my leftover `git log` command. Nothing of mine is running.
