# Designer C, round 2

## Where I now stand

1. `distance` speaks for both operands. **Held.**
2. The test bounds each point's offset from the reported number. **I take A's bound**, measured by B's width along the tilt.
3. The number is the mean, with its ordinary derivative. **I give up the range and its record.**
4. Two axes that are not parallel have no `distance`; `miss` is its own measure. **Held, with a new reason that decides it.** I withdraw my session-box limit on `miss`.

## What moved me, and what did not

**3: moved, by my own premise.** I showed that wherever the measure exists, a lean moves it by at most ε. That defeats my range as well as the single rate: ±50 mm/rad has no more room to be true in than 0 has. Past ε the measure is refused, and the refused mass, naming the parallel decision, is what reports the lean. So the range buys nothing the reader can use, and would cost a record and range arithmetic through every definition. My point that a 0 misleads is met only if E4 says what the 0 is a rate of, so I keep that sentence. For a `distance`, the number is read midway between the two faces' centroids (B).

**2: moved.** With the number at the mean, my half-spread no longer bounds the farthest point from it. All three of us promise "one number, true of every point to within ε", and that is A's test word for word. B's whole spread makes a second promise, that two points agree, which no assertion reads. But A's arm must be the reach *along the tilt*, not a radius: a 2 m × 20 mm beam rolled 1.75e-8 rad about its length moves 0.175ε at its edges, where a radius charges it 17.5ε.

**1: not moved.** A's objection to "both" is that it refuses a boss on a beam, and bolt holes 2 m apart.
- The boss is what `gap` is for, since its roles say which face is read.
- The bolt holes read. For axes the region is the stretch *along* the axis, which is the plate's thickness and not the 2 m between them.
- Under A's rule two pads 2 m apart give two `distance`s 82ε apart, so `distance(A, B) = c` holds where `distance(B, A) = c` is violated. No author expects that of a word without roles.

**4: A's and B's rules both leave a real finding that nothing can quiet.** B expected otherwise but said it was not proved. The kernel records "these axes meet" where two walls of one radius meet *anywhere* on their crossing, whether or not the region reaches the crossing's nodes. The test `the_bisectors_arcs_short_of_its_nodes_carry_with_no_tangency` keeps the `CylinderAxesMeet` record with no node in the region. `glue.rs`'s `touched` then keeps the row wherever the two faces meet.

*Counterexample.* Two struts of radius 25 mm at 20°, each cut back 100 mm from the point where their axes meet.
- Their walls still meet, from about 100 to 142 mm along each axis, so the row is recorded.
- The axes meet at station 0. The stretch both parts cover begins at 85 mm, so **B refuses**.
- The smallest ball holding both, for struts ending at 300, 500 or 1100 mm, does not reach the meeting point (at 1100 mm: centre 609 mm from it, radius 517 mm), so **A refuses**.
- Under either rule the finding stays loud with no assertion to offer.

I computed the geometry and read the code. I did not run the kernel.

**What the check at rest needs** is a measure of the two *lines*, since the row is a fact about the lines. That is `miss`. No test of "at the parts" can serve it, because where the walls meet and where the axes meet are different places. For the same reason I drop my round-1 rule that the closest place be inside the session box: nearly parallel walls can touch with their axes meeting farther off.

`miss` also answers B's truss, A's tripod, and a worm's centre distance, with no cost left to accept. B rejected "parallel only" because it left the crossing row unsayable. That is answered once `miss` exists.

**The leaning pins.** `distance` gives no answer, as we all found. `miss`, if someone asks it, says 0 and where: "closest 10 km from the parts". That is true and is what was asked. The defect was that `distance` said it.

**When `miss` reads:** where the axes are decided not parallel over the session box, the longest lever there is. So it should read wherever the kernel found the axes crossing (*likely*; it wants a test over the crossing rows).

## The text I would sign for E3

> **A measure between two parts is one number that is true of every point it speaks for, to within ε, or it refuses.** The number is an offset: how far a point stands from the other part's carrier. A `gap` speaks for its inner face, read from the outer's carrier, since its operands have roles. A `distance` has none, and speaks for both. An operand with no extent, such as a written datum, adds no points. Where the offsets differ by more, there is no one number: the refusal says by how much they vary, and a clearance states what is meant.
>
> The number is the mean of the offsets, so it depends on the faces as sets of points, never on how they were made or where they were drawn. *Today's means:* it is read at the face's area centroid, or midway between two; and the tilt, times how far the faces reach from there along the direction of the tilt, is decided zero. That reach is an upper bound, which errs towards refusing.
>
> **How far apart two axes run, and how far they miss each other, are two measures.** `distance` is the first, and needs them parallel along the parts. `miss` is the second: the length of their common perpendicular, a fact about the two lines wherever they pass closest, which it reports. It needs them not parallel.

- **E4, add:** "A measure's sensitivity is the rate of its mean. A parameter that leans the parts moves their points at different rates, and the measure ends where the lean passes ε, so a rate of 0 does not say that the lean does not matter."
- **CHECKS.md and `[assertions.quiet]`:** "a centre on an axis, or two axes that are one: `Distance = 0`"; "two axes that meet: `Miss = 0`". The condition "two axes read parallel" goes, because `distance` now carries it.

## Whose decision

**For Ev: 1 and 4**, and the rule they serve. They fix what a word in a document means.

*First, the rule:* one number or a refusal, in place of E3's "both operands together". We agree on it, but it changes a ratified page. A 10 mm boss at the end of a 2 m beam, 1.75e-8 rad off: today's text refuses; the new one gives `gap(beam, boss)` = 5 mm.

*1. What does `distance` speak for?* Two 10 mm pads 2 m apart, 4.1e-8 rad off:
- **both (B, C):** "no one distance: it varies by about 82 nm between the parts; ask for a gap";
- **the second (A):** 5.000000 mm one way round and 5.000082 mm the other, both reported as *the* distance.

*4. What do two axes that are not parallel read?* The two struts above, whose axes meet 100 mm short of either:
- **`miss` (C):** `distance` says "not parallel; ask how far they miss", and `miss = 0` holds and quiets the finding;
- **near the parts only (A, B):** `distance` refuses, and "these axes meet" stays a finding that no assertion quiets;
- **as today:** `distance` = 0 for the struts, and also 0 for the pins that stand 10 mm apart.

**Consequences, not questions: 2 and 3.**
- **2** follows from the rule's own words. The readings differ by at most a factor of 2 in when a lean refuses, and it is easy to change.
- **3** follows from "never on how they were made", plus the fact that a lean has at most ε of room. Say it in the PR body; it needs no answer. The visible effect is 0 mm/rad for a disc leaning about its middle, turned or extruded.

## Confidence and gaps

- *Sure*: 1, 2, the two-measure split, and that A's and B's rules both refuse the struts.
- *Likely*: that the struts' row reaches the author as a finding in a real build. **This is the one fact to run before the PR**, since the case for 4 leans on it: union the two struts and look for the `AxesMeet` row. If it does not appear, the split still stands on "one name, two meanings", but B's rule becomes a fair rival with the truss as its cost.
- On the cap's angle: it changes nothing here. A typed 36.8699° reads over 10 mm, and is undecided over a 100 mm face (about 2ε at its edge), which is true of what was typed.
- The name `miss` is open. My script is `/tmp/claude-0/s/270476446790/scratchpad/measured/C/b.py`.
