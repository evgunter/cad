# Round 5 reply: the die's outer diameter

**Yes, that is right: the bound comes from the thread, not from the part. Final answer: S, likely (about 70%).**

## The three tests

- **Shank at exactly `d`.** The die's outer wall and the shank's face are one cylinder, facing the same way, so the subtraction removes the whole sleeve and leaves no face there. With the `g` allowance the sleeve is 13 µm thick at the crests, far above ε. With zero allowance the sleeve has no thickness at the crests, and the die is just the helical solid that fills the groove; that is still a valid solid. Where shank and thread read one variable the coincidence is structural. On an imported shank it is decided by value and the lint reports it.
- **Shank with a neighbour close by.** A die bounded at `d` touches nothing beyond the shank's own radius, so it cannot cut a head, a shoulder or a nearby wall. This is better than the oversized sleeve I had assumed, which could.
- **Shank slightly over `d`** (say 6.02 mm, imported). The die leaves a 10 µm tube around the thread, joined to the shank past the thread's end, so the body is still one solid and nothing is said. A shank a fraction of a micrometre over `d`, just outside the band, leaves a sliver that will more likely refuse somewhere than build.

## What is left of the die argument

- **As a structural point, nothing.** I claimed an external thread cannot be said as a solid without a number from the part. It can: the number is `d`, which the thread already states.
- **What remains is the mismatch case only.** A shank too thick for the thread gives a wrong body silently in S, and a refusal in F. That is the same point as the oversize hole, and I had already declined to rest on it, since a plain hole that misses its part is silent today too.
- **One small thing to write down under S:** the die's bound is `d` by rule, not a slot, so nobody can write a wrong one.

## Final answer

**S: a thread is a solid, placed with a spin and subtracted.** The start-angle and several-faces arguments stand, and the one argument that held me to F has gone.

F would be right only if a thread on a face that cannot take it must refuse, and a finding from the library's check is not enough.
