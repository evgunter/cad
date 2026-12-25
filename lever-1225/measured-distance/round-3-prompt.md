# Round 3: two points are left, and each of you now holds one that another gave up

The round 2 reports are beside this file (`round-2-A.md`, `round-2-B.md`,
`round-2-C.md`). Read the other two. You all hold that `distance` speaks for
both operands, and that how two lines pass is a measure of its own, `miss`.

**1. The test, and with it the number.** You all want "one number, true of
every point to within ε".
- A: the whole spread is at most ε; the number is the mean.
- B: half the spread is at most ε; the number is the middle of the offsets,
  since over a triangle the mean can be 1.33ε from a far corner at that bound.
- C: the farthest point's offset from the mean is at most ε.

Weigh them as final states: which is the statement itself, which owes nothing to
an approximate place, what each number means to its reader, and what each is
at the dual scalars, at tilt 0, where the middle of the offsets has a corner
in it for one side of the range and the mean has none.

**2. What a stackup says of a parameter that leans the parts.**
- A and C: the mean's rate, and words that say it leans the parts and where the
  measure ends.
- B: the range of rates, as a middle and a half-width, since E5 withholds `rss`
  "unless every contributor has a measure, since a partial one is still a lie",
  and a rate of 0 counts as a contributor.

*A fact for this one*, read in `crates/editor-core/src/stackup.rs` on main: `rss`
is refused only where some parameter's sensitivity or distribution is missing.
It does not look at the coverage. So with the mean's rate, a disc leaning about
its middle by a toleranced ±1 mrad prints a complete `rss` with that parameter
at 0, beside a coverage that is refused almost entirely. Is that a fault of the
rate, of `rss`, or of neither? Would `rss` be right to stand beside a coverage
like that for *any* parameter?

**Also**, in a line each: when `miss` exists. C drops the session box, since two
nearly parallel walls can touch with their axes meeting outside it; A keeps it.
The check at rest needs `miss` to read wherever the kernel records two axes
as meeting.

Say what moved you, and give the final text for E3 and E4 that you would sign.
At most 45 lines, as your final message. Do not name your model.
