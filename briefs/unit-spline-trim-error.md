# The certified error of a spline face's trim

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/spline-trim-error`, from `embed/trim-error-without-locus` at `fcc2c54aee391347e6efec7628d85ba0acbc5064` (PR 9992, whose fix pass is out: merge its later heads as they come). Push only to your branch.

**Tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before any draw): an error read too small places a cell or a run on the wrong side, a silent wrong verdict, on an argument that can be written down in a page. Copy that line into the row.

**The row** is `work/embed/a-spline-faces-trim-gives-no-error-so-its-stops-are-read-at-the-whole-band.md`, on your base. It is **P0** now: set it, and say why (`work/README.md`, Priority, "A blocker does inherit the band"). The rest ask cannot be wired while it refuses a body that holds on main; the tour's `teapotvessel` is one, and its edge `18v5` beside the spline face `20v1` starts 11 eps from the trim with its foot 8.6 eps off the face's carrier. Its stops are cleared at the whole band, 10 eps, so no set about that foot clears them. EMBEDGATE's P0 gate waits on what waits on that ask.

**What to build.** A stop of a spline face's trim carries a certified error (`StopError::Certified`), as an analytic face's does since PR 9992. The error says how far what the point door reads as the trim may lie from the face's carrier. It is used on the UNSAFE side: too small is a wrong verdict, too large costs only time.

**The lead** is in the row: the face's own pcurve row of the edge, whose envelope bounds `sup |S(P(t)) - C(t)|`, derived again at `Interval`, since at `f64` the stored value can lie under the sup. It is a lead and not the design. Before you build, answer:
- Is the pcurve the right witness, or is there a more direct bound? One lane looked at walking a path in the chart beside the edge (PR 9999's `path_beside`): its bound does not cancel the two curves' bends, and it estimates some 3e4 pieces an edge to reach one eps.
- Where does the derivation live? `geom_brep` owns the pcurve's certificate. A second copy of its envelope in `topo` is what the review will look for.
- What does the bound cover: the whole span, the ends (the vertices' own distances, as `EdgeErrors::of` adds them), a closed or periodic edge, an edge that is itself a spline, a line read as its chord?
- What does the point door read as the trim of a spline face, by its edge kinds? The error has to be of that, and not of the edge as described. PR 9992's module text makes the argument for analytic faces.
- Is the pcurve's data always there where the stop is read: on a moved body, at `Interval` as the ground scalar, on a body from an import? Where it is not, the stop stays at the band, and you count how often.
- Can the reading be memoised, or is it taken for every cell? See what `EdgeErrors::of` costs now.

Send the answers as `SPLINE TRIM ERROR DESIGN`, at most a page. I answer within minutes; go on to build unless I object. If the right fix changes what a ratified sentence decides, stop and tell me.

**The other lane.** `session_018u3gVFtesLxKJaaVJch19G` (`embed/rest-beside-a-spline`) traced this, and is now testing in a scratch tree whether the teapot's rest clears with an error supposed, and at what size it stops clearing. Ask it for the scratch tree and the answer. If the teapot does not clear with a supposed error, go on all the same: the row counts 18 of 144 steep heads that stop short for the same want.

**Rows.** In closed form where there is one: a spline face that is exactly a plane or a cylinder, with an edge a known distance off it (0, half an eps, two eps), the error read at no less than that distance and within a stated factor of it; the same body moved; an edge whose error is over the band; an edge with no pcurve. A cell or a run within the old band and past the new error, placed; one within the new error, not placed. Mutants: the envelope read at `f64`; the ends left out; half the span read; the other face's pcurve read.

**Measure**: the error on every spline-face trim of the tour and of `topo`'s and `sweep`'s bodies (how many read, the greatest, how many stay at the band and why), the cost of the reading, and every verdict against main. A verdict may move from undecided to decided only.

**Checks** by the common rules: `geom-brep` if you touch it, `topo`, `sweep`.

**Report** as `SPLINE TRIM ERROR READY <head>`.
