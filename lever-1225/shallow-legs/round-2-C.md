# Round 2, designer C

## Recommendation now

**I move to A's answer: at `f64` the step asks the enclosure of its own construction, at the headroom, and refuses past it.** I can sign A's report with four conditions (below). B's double-double is the better outcome for authors and I would sign it as a later step that only admits more. I would not sign B's part 3, the reach for held faces.

## What moved me

- **B's principle answered my argument.** I said the stored pen is the model, as PR 8299 says of a held plane. But the pen is not held: it is an intermediate of one program. `[intent.stored]` names "a profile's loop" as a derived cache "certified against" its description, and the description is the program. So within one program the corner owed is the one the written numbers give. My round 1 reading holds only for what a body or frame holds.
- **The enclosure is better calibrated than I assumed.** On traverses (below), its worst case is about 9 times the worst true error, so the 9ε headroom refuses where the true error can reach about 1ε.

## What did not move

- The rounding reach at any arm is still a rounding bound decided at `f64`; all three of us refute it for a pen. B's part 3 keeps it for traces, and it refuses a 1:5000 bed onto a wall at 900 m that B itself puts at 0.57ε.
- A held face is taken as stored. All three agree.

## 1. The leg onto the flat side at y = 600: I was wrong about where, A and B were right about what

I built a scratch copy of the PR head and ran the probe with prints (`/tmp/claude-0/s/270476446790/scratchpad/shallow/C/build.log`).

- **Stored numbers:** the face is exactly `y = 600` (origin `(0, 600, 0.5)`, axis `(0, −1, 0)`). The pen is exactly the typed `y0` (same bits in the outline's first vertex).
- **Their exact corner:** the probe's `x = (600 − y0)/slope`, on `y = 600`.
- **The built corner:** at `y = 600 + 1 ulp` (bits `4082c00000000001`), and off in `x` by `1.1363e-13 / slope` at all five slopes: 0.011ε, 1.14ε, 11.4ε, 113.6ε, 1136ε. That is exactly one unit in the last place at 600, over the slope.
- **Where it enters:** not `ray_to`'s root. I read that formula (`pose.rs` `plane_line`); it subtracts the plane's origin first and is exact here. The sketch frame in the probe is not the identity as built: it is a composed pose (two slides and two spins through a block edge). The ulp enters when the pen is carried through that frame. I could not print the frame's numbers, so I cannot say whether its stored entries or one product's rounding carry it.
- **Consequence:** I withdraw "digits lost in `ray_to`'s formula". For a general frame the frame's own numbers at 600 m fix the gap no finer than that ulp, so no re-posing removes it. A's enclosure (341ε at 1e-6, 1.7ε at 1:5000) is the right instrument there.

## 2. How wide the enclosure is, on a surveyed traverse

Twenty legs by bearing and length, then a fall of 100 m to a written height; 300 random traverses each; `f64` against 300-bit arithmetic. The enclosure rounds outward at every operation (pessimistic by up to 2). Script: `/tmp/claude-0/s/270476446790/scratchpad/shallow/C/trav.py`.

| Traverse | Fall | True error, median / max | Enclosure, median / max | A refuses at 9ε |
|---|---|---|---|---|
| 20 × 50 m | 1:200 | 0.003ε / 0.035ε | 0.10ε / 0.23ε | 0 of 300 |
| 20 × 50 m | 1:5000 | 0.08ε / 0.87ε | 2.4ε / 5.7ε | 0 of 300 |
| 20 × 100 m | 1:200 | 0.006ε / 0.054ε | 0.19ε / 0.48ε | 0 of 300 |
| 20 × 100 m | 1:5000 | 0.16ε / 1.34ε | 4.7ε / 11.9ε | 15 of 300 |
| 20 × 100 m | 1:10000 | 0.31ε / 2.7ε | 9.4ε / 23.9ε | 161 of 300 |
| 20 × 100 m | 1e-5 | 3.1ε / 26.9ε | 94ε / 239ε | 300 of 300 |

- **What A refuses that is right:** a kilometre-scale traverse closing at 1:5000 (5%) to 1:10000 (54%). All are within 2.7ε, most under ε. A civil drawing would do this. It is a class for Ev under PR 8299.
- **What A never refuses:** any 1:200 close, and any 1:5000 close on a site of about 500 m.
- **A at ε instead of the headroom** refuses all 300 of the 500 m traverses at 1:5000. The headroom is the only usable threshold.
- **B's forty turns (22ε against 1e-5ε)** is not the enclosure's nature. B says so itself: `UnitVec2::turned_by` multiplies width at every turn at `Interval`. Bearings do not suffer it.

## 3. What goes wrong when a corner is 30ε off and nobody was told

- **An ordinary document rarely asks.** `[intent.statements]` says a coincidence is stated by constructing the two things as one, or by asserting a bound. A corner picked from the built outline, mated to, or traced, agrees with itself.
- **The first reader that answers wrongly and definitely** is one that meets the same place by a second route:
  - an asserted bound or a measure on the corner (`[verdicts.bound]`) fails by 30 nm on a document whose numbers satisfy it;
  - a boolean's coincident-face reading, where a second outline reaches that wall from another start. It reads the faces as definitely apart (30ε > Kε) and builds a 30 nm step with no message. The author sees extra faces, or a later fillet or shell refusing on a sliver.
- **How often:** past Kε only from about slope 1e-5 at a kilometre (24 of 300 above), or the by-length spike at 1e-6.
- **The more common harm is at natural slopes.** A 1 to 3ε offset puts that second reader in the band. The boolean refuses "undecided", naming two faces and not the leg that caused it. That, more than the silent case, is why I now prefer the question asked at the step.

## Strongest objection to my recommendation

It refuses kilometre traverses at 1:5000 to 1:10000 that are right, and an `f64` build then decides on an enclosure, which Ev has not been asked in those words. If Ev says no to either, the fallback is part 1 alone with the step's refusal at `Interval` (my round 1), which refuses nothing new.

## Conditions for signing A

1. The threshold is the headroom, and the PR puts the refused class to Ev with the table above.
2. The `turned_by` width growth is fixed first, or turn chains refuse for no reason.
3. The refusal's recourse is "write a point or a coordinate on the way". One written height resets the history.
4. The README says the enclosure is taken over the program's numbers with held faces and frames as stored, and says why a pen differs from a held plane (B's principle).

## Who is right about what

- **Principle: B.** The outline is a cache of its program; written inputs are owed their corner, held inputs are the model.
- **Means now: A.** One instrument, no lever, no provenance on the pen, and it covers traces.
- **Means later: B's double-double**, if the refused class matters to Ev. It replaces refusal by the right answer for written chains.

## For the orchestrator

- The scratch build is a copy of the PR head under `/tmp/claude-0/s/270476446790/scratchpad/shallow/C/tree` with prints added to the probe. No repository tree was touched. The first build was killed for memory with four jobs; `-j1` works.
- Not done: printing the sketch frame's stored numbers in the trace probe, which would say whether its ulp is stored or computed.
- Nothing from memory was used.
