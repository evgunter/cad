# PR 12314, full review at `9d81ae6b0a8`

**APPROVE.** Read on a merge with today's main (clean). "Before" is the same build
with the old refusal put back (`switch.patch`). No MAJOR, no MINOR.

## What was asked

| asked | result |
|---|---|
| nothing that builds on main is lost | holds: 1,331 answers build both ways, each with the same names at the same places |
| what newly builds | 858 answers |
| a silent wrong body | none found, and by reading there is no way to one here (below) |
| tool order, member order | one volume and one table, but for note 2 |
| meshes | 2,187 of 2,189 close; the other two are main's (note 3) |
| ε 1e-6 | 585 answers, compared with those at 1e-9: 432 build alike, 144 do not build at either, and 15 that build at 1e-9 refuse, on readings within ε or on a row that the carry cannot read |
| ε 2e-12 | 122 answers, all as at 1e-9 |
| a post 1 to 30 ε off the bore's width, either way | 345 answers: 54 build that refused, 196 are the same, none is lost |
| the author's two rows | pass at 1e-9, 1e-6 and 1.37e-12 |

**176 scenes, 2,781 answers.** Bored: a block, a disc, a ball, a cone, a pipe whose wall is
0.3, 0.05 or 0.01, a block with 0.3 or 0.02 beside the bore. The bore: through, blind, two
side by side, or opening into a cone; six places of its seams. The post: square, wedge,
six-sided, touching on one side alone, a rod or a ball as wide; slanted by 10 or 35 degrees
in the planes that touch, turned by any of ten angles, through or ending in the bore.

**Volumes**, each to 1e-6:

- one solid made in up to five ways (cut, one cut in both orders, the post first, a later cut
  before or after) has one volume;
- A less the cut is the post less its own cut; the join is A and the rest of the post; the
  common part, where it builds, is what the cut took.

A count of points agrees too, as far as it is good.

**By reading.** The step deals out *records*, and moves no geometry. `landings` reads each pair
of pieces for whether they touch, so a pair that does not is no row, and one that it cannot
read refuses. A row goes unsaid only where the touch is found on what the op took away, as with
one divided face. A wrong or missing record would show in a later operation: each
scene has a cut before the step and after it, and they agree.

## Notes

1. **The new words are for the common part alone, nearly** (sure). Of what the old words
   refused, 865 answers build now. 236 still refuse: 218 of them the common part
   (`CarryRefused`, `Unread`), as the body says. The other 18 are *later* steps that main
   never reached: a kernel's decision in band, a tangency, and 5 joins of two solids each
   cut before, whose names refuse as a kernel bug ("a piece of a face held as several
   borders no recorded discard between them" and "one member edge meets no face at a union
   vertex"). The body does not list those five. Worth a line in a tracker row: seed 28, a
   disc of radius 1 to 1.3 bored from z = −0.3, a post on one side alone, slanted by 35.
2. **One cut by a bore that opens into a cone, and the post** (sure) ties names in one order
   of its two tools and not in the other: 11 answers. Two of them built on main and did so
   there. It is main's `one cut` class.
3. **Two meshes refuse** (sure): the common part of a bore and a rod as wide, slanted, in one
   order of the two (`Triangulation`, `SelfTouchingTrimLoop`). Main builds the same body.

## Not run

**The hosted jobs have not read this head yet.** It is a draft, so lint and tests are
skipped and `gate ok` says nothing; the `probe` of the slow sets is pending. Here `clippy`
on `topo`, all targets, and `rustfmt` are clean, and the PR adds one doc link, to
an item that is there. The whole gate has still to run before it lands. Interval scalars. Three divided faces cannot be: a row
has two.

## Style

- Q1 to Q8: nothing that wants a change. `place_found` is shorter for it, and the two cases
  are one. The body's counts are of the author's own scenes and say so.

Probe: `review_12314.rs` (`rc_fuzz`), registered as a test of `editor-core` with
`switch.patch` applied; `RV_TWO=1` is "before".
