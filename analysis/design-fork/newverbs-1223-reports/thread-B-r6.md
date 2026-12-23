# Final reply: the die's outer diameter

**No, it is not a number from the part. The die argument falls, and with it my reason for F. Final answer: S, likely (about 70%).**

I reasoned this from geometry and the pages. I ran nothing.

**Let the die's outer diameter be `d + c`, with `c` a small margin that the thread form derives from its pitch.** The person never writes it.

| Shank | Die at exactly `d` | Die at `d + c` |
|---|---|---|
| below `d` | right | right |
| exactly `d` | right in meaning, but the die's wall and the shank's face coincide. One shared variable makes that structural; an imported shank gets it from values, with a finding | right, and nothing coincides |
| slightly over `d`, as imported (6.0005 mm) | **wrong:** it leaves a tube 0.25 µm thick, joined at the shoulder, with nothing said. Nearer still to `d`, it refuses in the band | right: turned down to size |
| over `d + c` | a tube is left | a tube is left |
| a neighbour close by | untouched | untouched unless it stands within `c/2` of the thread's major cylinder |

**So `d` alone is not enough, and `d + c` is.** The margin does not count against S. F needs the same number: its rule "the face lies between minor and major" would refuse that 6.0005 mm shank too, unless it allows a margin above `d`.

**My mistake last round** was to say that the sleeve must be larger than *this shank*. It must only be larger than *any shank that can take this thread*, and the thread knows that. By my own test, the region is then fixed by an axis, a start, a spin and the thread's own numbers, for male threads as for holes. That is a placed tool.

**What is left of the argument:** on a shank that is too thick, S leaves a tube silently, where F refuses and names both diameters. That is the mismatch check we already knew about, and the same case as an oversize hole. `solids(x) = 1` would not catch it, since the tube is still attached. The library call and the viewer tool should write a `Gap` assertion with the tool, on both sides of the range. Someone who subtracts by hand gets no check, and that is S's real cost. The other cost is that tap or die is chosen again, and not read from the face.

**Why S, then:** one tool per side, `−` and a placement already say everything, the spin cannot be left unwritten, one helix crosses a gap between two faces, and `docs/MIRROR-DESIGN.md` P6 stands as it is.

**One addition to the design:** the library offers both tools from one form, `tap(form, length)` and `die(form, length)`, so that nobody builds a sleeve by hand.

**What would make F right:** if a thread that does not fit its hole or shank must *refuse*, and an assertion that reports it is not enough. If A holds F, that is the question for Ev.
