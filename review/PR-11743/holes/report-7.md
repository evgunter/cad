# PR 11743: the cure of n13

Read and run at `1d620374e9`. ε is the run's, u the file's.

**Verdict: APPROVE-WITH-FIXES.** The commit does what it says, and takes nothing back.
It mends 34 of the 42 files of n13. The other 8 still refuse, for a reason of their own
(n14, MINOR).

## n14, MINOR: the vertex is read where it is printed, not where it is built

`crates/step-import/src/build.rs`, `opened`, `ends_there`. Confidence high, by run.

A cylinder's hole has a mouth at each end, and a seam joins their vertices. In the 8
files the mouth #340's vertex stands 0.96 to 0.999 ε from its curve's start. Import
builds the other mouth's vertex, #599's, along the seam from there: in the neighbour
file at 0.94 ε it stands 0.93e-6 m from its own printed point, at ε = 1e-6. That
printed point is at its curve's start, so the new test sees the knot's end at the
vertex and keeps the knot. The built edge is then refused:

> edge #599: … the start-endpoint residual at sample 0 escalated: margin
> 1.0018556671567577e-6 lies inside the ambiguity band (1e-6, 9.999999999999999e-6)

`round-7/still-refused.step` is one, at ε = u = 1e-6. All 8 import at `6151589a99` and
with the cut at a knot off. Main refuses them for other reasons.

The vertex that matters is the built one, and that is not known yet where the loop is
opened. Two ways I can see, neither tried: open the loop after its vertex is built, or
try the cut at the foot where the built edge's end is refused. It needs a vertex within
a sixteenth of the limit, a knot on its other side and a seam that carries the vertex
over, so I would not hold the PR for it: a tracker row is enough.

## The runs

| files | result |
|---|---|
| the 224 of n13 | 34 of the 42 are back, 8 refuse (n14); the other 182 as before |
| short spans at 1e-9 (108), 1e-6 (30), 1.37e-12 (207) | all import |
| new: 112 at ε = 1e-9 with u = 1e-6, a vertex 0 to 1.5 ε off | 91 import, 21 refuse |

Of the last 112, the 21 refuse with the knot cut off as well, and at `b3818741ae`. All
have the vertex past ε. 10 that `b3818741ae` refused are back, and 3 import that refuse
with the knot cut off. So nothing there is lost to either cut.

## The reading

- The foot is taken back only where its own two ends are at the vertex and the knot's
  are not. Where both are past ε the knot stays, so the cure for short spans holds.
- Where the view at the knot cannot be made, the foot's is tried now, and not the
  loop's own turn. That is better.
- A vertex near the limit, with a knot within 3e-12 m of the curve's start and the
  other way, gets its short span back. That needs the vertex within 3e-12 m of ε
  itself, and both cuts refuse there. I would leave it.

## Style

The doc line of the last report is wrapped. Nothing new.

## Not run

The suites, clippy and gates, the 808 files and the 312 cones, and the merge of main,
which I did not review either.
