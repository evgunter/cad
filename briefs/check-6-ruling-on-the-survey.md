# Check 6 and the torus: the ruling on the survey

Answers the survey of 2026-12-25 09:24Z. Read with `briefs/check-6-reads-every-curved-faces-side.md`, which holds but for what is said here.

## The two answers

1. **The point reader**, for the torus, the cylinders and the cones. The lane would leave 17 sound faces unread, and those could then only refuse, or go on passing unread, which is the row's defect.
2. **Yes, an unread side refuses at every scalar.** Which way a loop winds is a question about values, and the spline arm already asks it at every scalar through `T::Value`. A body has one verdict, whatever number it is made of.

The order: the closed form, then the lane as today, then the point reader. The lane stays, since a sphere's side needs the poles that the face holds and the point reader is not told of them.

## First, before the reader is generalised: a loop round a hole in a torus

On a chart that is closed both ways, a loop that winds neither channel bounds a disc **and** the rest of the torus, and both are regions of it. A donut less the half space `x > c`, with `R < c < R + r`, has the rest of the torus as its face, round one spiric oval. Run about that hole, the oval winds round the disc's points −1 times, so a reader that takes the sign of the winding would call the face inside-out. A sound body would refuse.

- Build that piece, and the disc's side of it (the small piece), and a donut with a rod through its tube off the ring's plane. Say what loops the big face has (does the donut's own pair of edges stay on it, and what does `area_loops` leave of them?), what the closed form and the point reader say of each, and what the 56 torus states of your survey are, sorted by this.
- If the rest-of-the-torus face carries no other loop, its winding tells no side by itself. Say then what does: which finding has the bit turned round, on the big face and on the small one? If another check always refuses the wrong one, the case is one that encodes none, and the match names it. If none does, stop and tell me.
- Ask the same of a spline chart that is closed both ways (`chart_side` today). If it refuses a sound face there, that is a row of its own (P1, `work/scalar`), and not this PR's.

## Then the reader

- **Find out how the spiric and the hyperbola images are stored first**, since the cost turns on it: which `Pcurve` and `Channel` forms the 73 faces carry. A piece needs two things of an image, a box over a stretch of the parameter and a cut in two, and a row that is read over an interval gives both. If a form gives neither, tell me which and how many faces.
- One `Sheet` over what a chart has to say (a point and its two derivatives, its domain, its periods, the hull of a closing segment), with the spline and the analytic charts as its two answers. The certificate in space, the search and the winding stay as they are, and every spline row keeps its answer and its log. If you find yourself copying the certificate, stop and say why.
- `loop_winding/turn.rs` already reads a loop on a cylinder's wall unrolled, at a point (PR 10675). Say in the PR why the twelve cylinder faces go through one of the two and not the other. A third is not wanted.
- **An oracle for free:** in a scratch run over the survey's faces, ask the point reader for every cylinder, cone and torus face that the closed form or the lane reads. It must agree on every one. Report the count, and each face that it does not read.

## The match

- Name each case that encodes no side, by what makes it so. The 94 spheres have to be sorted into lunes and caps before their arm is written, and the two spheres with a cusp or a turn are either read or named. No arm says "the lane was `Unencoded`" and stops there.
- One finding for a curved face whose side is not read, and not a second beside `SplineSideUnread`: widen that one, name and words, so that it is true of any curved face. The endings stay the ones it has.
- `CurvedSenseInverted`'s doc lists what the count found.

## The size

If the generalised `Sheet` is large on its own, it may be a first PR that changes no answer, and the use of it a second. Tell me before you split.

The row says P1 because no way was found for a user to reach the wrong body. If the torus poses above show one (a Boolean of a donut that finishes with a face turned round), tell me at once: that is a P0.
