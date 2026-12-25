# Round 2

All three first reports are in: `round-1-A.md`, `round-1-B.md`, `round-1-C.md`,
beside this file. Read the other two in full.

**Agreed, independently, so not open:** a coordinate that a step writes is
kept. `line_to(at_x)` and `line_to(at_y)` become steps that the profile itself
resolves, whose corner has the written coordinate, and the false "never
reaches" goes by PR 11210's readings (off the line, ahead of the pen, in the
box). A rate held to the rounding reach at a length of the present geometry is
refuted. This part is built now and does not wait.

**Open, one question:** after that, an end may still be moved past ε by
rounding: the pen came by lengths, turns or expressions, or the line is a
trace of a held face. What does the kernel do at `f64`?
- A: asks the enclosure of the construction, at the headroom, and refuses past
  it.
- B: computes what the written numbers determine in double-double, and asks
  the reach only of what a held face determines.
- C: asks nothing at `f64`, since the stored numbers are the model, and the
  step's own refusal is at `Interval`.

**Settle these with numbers, since your reports disagree on them:**
1. *A leg onto a flat side at y = 600, slope 1e-6, 114ε off.* C reads it as
   digits lost in `ray_to`'s formula, with pen and face both exact. A and B
   read it as the last place of the numbers at 600. The probe is
   `a_leg_onto_a_flat_trace_is_placed_or_refused` in `/root/.local/share/cad-work/lever/shallow`.
   What are the stored numbers there, where does their own exact corner stand,
   and how far off it is the built one?
2. *How wide is the enclosure where the true error is small?* A: 15 to 35
   times over, a drawing at 0.26ε enclosed at 4.6ε to 9.1ε. B: forty turns of
   45° then a steep leg, 22ε against 1e-5ε. Which drawings would A refuse that
   are right, and would someone draw them? Try a surveyed traverse of twenty
   legs by length and bearing, closed onto a written height at 1:200, and one
   at 1:5000.
3. *What goes wrong later when such a corner is off by 30ε and nobody was
   told* (C's least comfortable case)? Name the first reader that would give a
   wrong definite answer, in an ordinary document, and what the author sees.

**Then report**, at most 70 lines, as your final message: what moved you and
what did not, whether your own argument was answered, your recommendation now,
its strongest objection, and which of the other two you could sign with what
condition. Improve the code, not your position. If one of you is right about
the principle and another about the means, say so. Do not name your model.
