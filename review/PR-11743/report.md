# Review of PR 11743: several bounds on a spline wall, read at import

Head reviewed: `ab104383b0`. Only what the PR adds beside PR 11562 was reviewed
(`31874cda21..b1a4ea2468` and `7ef94c3dbb..ab104383b0`). Citations are at that head.
Probes: `probes.patch`, beside this file.

## Verdict: APPROVE-WITH-FIXES

No MAJOR. No wrong body imported in any probe, and no file that the base reads can
stop importing. The fixes are the four MINORs: a sound file that refuses with a
false message, a reason that hides the real one, a chart distance that is not the
bound it says it is, and a decided refusal that rests on samples.

## The questions

**1. Can it take the wrong bound, or accept a face whose bounds do not make one?**
Not in anything I tried.

- *The reader alone.* 300 faces on random walls (rough, leaning up to 6 to 1,
  a closed tube with rings over its seam, an S that folds over), each a random outer
  bound (star or whole wall) and one to three holes, in random order and either
  sense. All were answered right, with none wrong and none refused. With one hole's
  turn wrong, each of them refused.
- *Whole files.* On a pocketed loft: the outer bound stated, unsaid, both stated or
  the ring stated; either bound's flag flipped; either order (32 files). Only the
  sound ones import, to the native volume. A second pocket's faces and ring were
  then put into the file (18 files). Apart from the first ring and near the wall's edge
  they import. Nested in the first pocket's void, overlapping, touching along
  a side and 3e-9 m apart, all refuse.
- The bad ones of the second set refuse at the at-rest gate and not in the reader, which looks at one point
  of each ring and never at ring against ring. The gate does prove it:
  `topo`'s `loops_bound_a_region` (`crates/topo/src/one_region.rs:151`) shows the
  loops apart along their whole length, and not nested. It is the second line for
  every wrong reading here, and it held where the reader was bypassed (the
  dome below, its ring stated outer).

**2. Is each step certified, or sampled?** Both. The place of one point is
found by an all-answers inversion that proves its cells, and two places, none or
an unsettled one refuse. *Which* points are asked is sampled, sixteen to an edge
(`entities.rs:2567`), and the polygon between them is taken for the bound. The doc
on `beside_a_side` says so. MINOR 3 and MINOR 4 are what that costs on a spline
wall. The refusals are typed, but two say something false (MINOR 1 and MINOR 2).

**3. Does what imports on the base import the same here?** Yes, by reading, and by
the runs below. For an analytic surface the changed code computes what it did. A
spline face with several bounds always refused on the base (`curved_bounds`'s
first line). `uv_of` now answers on a spline, but its callers in `normalize.rs` ask
it only on round kinds.

| ε | seeds | built and exported | base reads | here |
|---|---|---|---|---|
| 1e-9 | 24 | 24 | 0 | 23 |
| 1e-6 | 18 | 11 | 0 | 11 |
| 1.37e-12 | 9 | 9 | not run | 8 |

All 42 that come back do so with the native volume. At 1e-9 and 1e-6 the counts of cells match too; at
1.37e-12 they were not compared, and each file was read only as exported.

The walls were lofts of three or four random sections and sweeps along a random
spline, with one to three posts of flat walls (pockets, through holes, bosses).
At 1e-9 and 1e-6 each file was read as exported, with the outer bound unsaid, in the
other order, and with every bound stated outer. Both refusals are
`EdgeOnDescription`, at 1.03 ε and 1.02 ε. They are of an edge and not of the bounds
(NOTE 1).

*Not drawn:* the kernel's revolve makes no spline wall (`revolve/mod.rs:598`), so for a
revolved spline I took the committed foreign dome, `spline-pole/dome.step`, and cut
a pocket in it.

*The committed files.* All 133 STEP files under 400 kB in `crates/` and `demos/` were
read by the base and by this head: 109 import on both, and every volume and every
refusal (its first 170 characters) is the same.

*The base* is the merge `7ef94c3dbb` with the PR's own commit on `crates/step-import/src` taken
out, so main with PR 11562.

**4. Is the `RecognitionAmbiguous` cured for the right reason?** The cure is right.
Promotion was never needed to read such a face, since the spline's own chart
reads it. The stated cause is not right (NOTE 2), and what is left of the refusal
misleads (MINOR 2).

**5. Time.** Reading the bounds is not what an import waits for. For a face with 7
bounds and 448 samples on a wall of 20 by 20 control points, 0.76 s in a release
build; 0.62 s at 10 by 10, 1.2 s at 40 by 40. Half of that is a second reading of the same
bounds (NOTE 3). On whole files the bounds are read, parsing included, in
0.12 s and 0.22 s for one and two pockets in a loft of 20 sections. The whole
import took 68 s and 159 s there on a loaded machine, against 10 s and 9 s for the cuts. That time is
after the bounds are read, in the build and the gate, and I did not trace it.

**6. Is it simple, and shared?** Yes. There is one `image`, one `infer_outer` and one
`curved_bounds` for every kind, and the spline adds `one_foot` and a period by
channel. The angle-only code became the general case and was not copied.

## MINOR

### 1. A sound pocket in a spline wall that ends in a point refuses, and the message is false
`crates/step-import/src/chart.rs:511`, `:206-209`, `:131-134`. *Demonstrated on a
real file; sure.*

`spline-pole/dome.step` less a pocket in one spline quarter imports as exported.
With the outer bound unsaid, as FreeCAD always writes it, it refuses:

> a face bound whose ring does not lie on the face's own surface chart

The ring does lie on it. At the pole every `u` is a foot, `one_foot` finds them one
place since `∂S/∂u` is zero there, and returns the first. `metric_floor` is then zero
and `infer_outer` answers `NotOnChart`. (The message is as untrue of a cone's apex
before this PR. A sphere never gets it, since any of its bounds may lead.) On the base such
a face always refuses, so nothing is lost, but it is a case
the PR's row says is read ("A spline wall's other bounds are read on its own
chart").

The same message is given for a point the wall passes twice, for one whose foot is
not settled, and on a tube whose ends stand 1.5 to 11 ε apart (demonstrated). None
of those is off the chart, and none is told that stating the outer bound helps.

`curved_bounds`' doc has the same gap: "A spline has no pole a wrap edge runs to"
(`entities.rs:2622`). Import heals a collapsed side into just such a pole
(`recognize::heal_collapsed_sides`). By reading (*likely, not run*), a dome stated as
one closed spline wall, with its seam to the pole, loses that seam to
`without_reversals`, winds once, and refuses with "state the wall with a seam edge",
which it has.

*Fix:* give the three cases their own refusal, with the recourse. File the pole on the
row, or read it, since the pole is a whole side of the chart.

### 2. `RecognitionAmbiguous` now hides the real reason
`crates/step-import/src/entities.rs:1921`, `error.rs:859`. *Demonstrated; sure.*

Take a pocketed loft, move the wall's surface 1 mm off its bounds, and leave the
outer bound unsaid. The answer is

> recognition at ε_in is ambiguous — the face cannot import without promoting its
> NURBS surface

The fault is that the bounds are not on the wall, and no promotion would
cure it. The sentence is false for the sound cases too, as stating the outer bound
is enough. Since this is any loft of straight-sided sections (NOTE 2), it is the
usual message for bounds off such a wall, where a wall that curves both ways gets
the true one. The `stated.len() > 1` arm (`:1892`) gives the true one as well, so the
two arms differ.

No test reaches this variant: `recognize_pins.rs:18` lists it as pinned, and no row in
the suite asserts it. *Fix:* drop the arm and the parameter with it, which leaves the
variant with no site.

### 3. `metric_floor` is no lower bound on a chart that leans
`crates/step-import/src/chart.rs:250-253`, used at `:561`; `beside_a_side`,
`:680`. *Demonstrated; sure of the reading, and I found no wrong import by it.*

Its doc says it is a lower bound on the local metric. `min(|S_u|, |S_v|)` is that only
where the two are square to each other, as they are on every analytic kind. On a wall
that leans, a step can be shorter than either. With rulings leaning 5 to 1:

| true gap to the outer bound | read as |
|---|---|
| 0.5 ε, which touches | 1.27 ε, in the band |
| 5 ε, in the band | past the band, and answered `Ok` |

So a gap that `[intrinsic.no-guess]` says to refuse is decided. The at-rest gate reads the
gap again and is what stops it. `beside_a_side` measures its sides by the same two
speeds. *Fix:* use the least singular value of `(S_u, S_v)`, and the full first form in
`beside_a_side`.

### 4. A refusal that rests on samples is called decided
`crates/step-import/src/chart.rs:670-677`, `:105-115`. *Demonstrated on the reader;
sure that it happens, unsure that our own files meet it.*

A side that waves faster than sixteen samples see gives `NoUniqueOuter` for a sound
hole beside it. That variant is `decided()`, so the face refuses even where the file
states its outer bound, and rightly. On a wall 2 m wide, with sixteen waves of 0.1 m to a
side, 11 of 40 sound holes did this. The doc names the assumption ("a spline that
doubles back between two is not"). It was near enough true while edges on
analytic walls were mostly conics, and this PR brings it to walls whose trimmed edges
are all splines. *Fix:* sample a spline edge by its knot spans, or file it.

## NOTE

1. **Two of 44 of our own files do not come back**: survey seed 9 at ε 1e-9, refused
   `EdgeOnDescription` at 1.027e-9 m on a spline edge the cut made, and seed 48 at 1.37e-12,
   refused the same way at 1.397e-12 m. Each misses by 2 or 3% of ε. The PR's own draw met none at
   these ε, so its "0 refused" is of that draw. It looks like the class of
   `an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands`, whose
   evidence is mostly at 1e-6 and coarser. I did not trace it. *Demonstrated; unsure of the class.*
2. **The cause given for `RecognitionAmbiguous` is wrong.** The PR says the wall "is so
   flat that import could not decide whether it is a cylinder". The estimator reads three points
   along each boundary and declines if they are in line, on the patch or on its
   transpose (`recognize.rs:185-197`). So every loft of straight-sided sections
   declines, however much it bulges: on the base all 35 exported files of the survey refuse
   with it. The new test's "nearly flat" wall
   (`a_ringed_curved_face_reads_back.rs:431`) is therefore no special case.
   *Demonstrated; sure.*
3. **Each spline face's bounds are inverted twice**: `curved_bounds` makes every image
   and keeps the winding, then `infer_outer` makes them again. That was free in closed form.
   `one_foot` also asks `periods` again for every sample. *Measured; sure.*
4. **`one_foot`'s tie rule is first order at one end only** (`chart.rs:205-208`). At a
   place where the wall has no speed, any other foot passes as the same place. I could
   only think of contrived walls that would answer wrongly. *Read; unsure.*
5. **The arm that joins feet within the band is held by no test.** The new unit rows
   reach the periods and the crossing. *Read; likely.*

6. **A nearly flat wall measures worse once read back.** At 1.001 two of the four walls are
   promoted to cylinders of great radius. The native body measures to 4e-9 m³, and
   the one read back to no better than 3.8e-6. The volumes agree within that. Promotion is not this PR's,
   but such a face with a pocket could not get this far before. *Demonstrated; sure.*

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 gave MINOR 1's missing row.

- **(matters most)** `outer_bound_index` takes a ready-made error as a parameter,
  `unpromoted: Option<StepImportError>` (`entities.rs:1855`), and swaps it in for one
  variant in one of three arms. An error handed down to be used perhaps is hard to follow, and it
  is what makes MINOR 2 possible. *Sure.*
- `curved_bounds` branches on `spline` in three places (`entities.rs:2635`, `:2643`,
  `:2652`), and its doc has grown an exception for each. The one question is whether the
  chart has a wrap edge and a re-mint. *Likely.*
- `NotOnChart` means four things (off, singular, twice, unsettled), plus a zero metric.
  `UnsupportedChart` can no longer be met by any file. *Sure.*
- `one_foot(surface, wall, ..)` takes one surface twice, and nothing holds the two to be
  the same (`chart.rs:194-199`). *Sure.*
- `SeamDependent`'s message says that the ring wraps the period. It is also the answer
  where a rim's samples are more than a quarter period apart, which a spline rim of uneven
  speed can be. *Likely.*
- The row `step-import-reads-a-bounds-winding-in-three-places` was swept for a fourth
  place: there is none, and the spline goes through the first. *Sure.*
