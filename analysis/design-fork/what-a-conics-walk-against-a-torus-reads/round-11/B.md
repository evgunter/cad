## For Ev

**Addendum to the section already sent: the owed run is in, and the recommendation is now one answer, not a condition.** The recommended root step is the pose with double-double on the undecided arm and the window's ends read at `Interval`. The only thing still open is your ruling in choice 1.

Three amendments to the section as sent:

1. **Figures table, last row.** "Pose, double-double on the undecided arm" now reads: 2,171 answered, 0 of main's answers refused, 315 of main's refusals answered, 0 roots past ε. The note that positions were still owed goes. On the 3,426-carrier battery: 2,486, 0, 389, 0. Cost is 37 to 38 µs per carrier at the median, against main's 20.

2. **Edge carriers.** With the window's ends read at `Interval`, the double-double arm gets 229 right and refuses 517, with no true crossing missed under either oracle. Another 118 answer one meeting more than the oracle counts strictly inside the arc, because the arc starts within the band of the surface and the end rule reads a meeting there.
 - A window whose ends are read in double-double is not in the state. On two carriers (R 100 / r 0.01, ε 1e-12) it answers "no meeting" where one exact oracle has a crossing on the arc and another has it 2.1e-11 m earlier, off the arc.
 - The two oracles read the same stored circle through two frames that differ by one rounding. Where readings of one curve disagree past Kε about a crossing, refusing is right, and the `Interval`-ended window does refuse.

3. **Choice 1, what the double-double sign is.** The run confirms the footing as I described it: nothing in the built arm accounts for the double-double read's own rounding. It is taken as exact.
 - The estimate is that its error is about 1e-29 m inside the box, so the sign is true for crossings of sine above roughly 1e-28/ε (about 1e-16 at ε 1e-12).
 - That is an estimate, not an enclosure, and the probe's double-double square root has no error bound in the code.
 - So the choice stands as written:
   - (a) admit double-double by one sentence in "Float rounding" and a pose at its own reach (recommended);
   - (b) keep the text and read at `Interval`, refusing the 17;
   - (c) enclose the double-double read. This needs outward-rounded double-double add, multiply, square root, sine and cosine, none of which is in the tree.
 - Under (a), the sentence is a claim about the double-double arithmetic, so the type that lands must have a square root, sine and cosine whose error the sentence covers, with tests that say so.

Nothing else in the section changes: the state, the class of 17 under the `Interval` arm with its one body, choices 2 and 3, and the four decisions stand.

## For the orchestrator

**What the figure does.** It lands on the "double-double arm stands" branch of my round-11 condition:
- no root past ε on either battery;
- none decided differently;
- no crossing missed on the edge rows with `Interval`-ended window, under either oracle.

The lane's counts equal the ones I had tallied from its rows. So my recommendation is unconditional except for Ev's choice 1.

**One condition not literally confirmed.** I asked that each "one more" row have its arc's start within ε of the surface. The lane says "within the band", which is how the end rule reads it. That is the end rule's behaviour, not the root step's, and it is the same under every window. If the PR wants it closed, the lane states the largest distance of an arc's start from the surface among the 118.

**The double-double-ended window.** The 2 misses are what I guessed: right on the stored frame, wrong on the polar-factor frame. That clears the read but not the window. A "miss of the arc" that flips between two readings of one curve 2 Kε apart should be a refusal. Keep the `Interval`-ended window.

**The lane's answer on rounding.** It matches my reading: a believed sign. Two details for the landing unit under 1(a):
- The double-double pose's threshold is a sine of about `L / reach` with u² in place of u: roughly 2e-17 at ε 1e-12 on a 1 km lever, smaller elsewhere. My earlier "about 1e-22" was loose. It should still refuse nothing on these batteries; that is arithmetic, not a run.
- The probe's square root is one Newton step from the `f64` root with no stated error. The landed type needs one whose error the README sentence covers.

**Still open, as before.**
- Which curve is the conic: stored û with exact n̂ × û, or the polar factor. The two differ by 2.1e-11 m on a real row at ε 1e-12, so the oracle and the README should name one.
- The first-harmonic arm and the cone remain charged.

**Re-run or taken.** I ran nothing further. The battery and edge counts are the lane's, and agree with my own count of its rows. Positions, both oracles' judgements and the 2.1e-11 m figure are the lane's. No scratch directory; `/home/user/cad` is untouched.
