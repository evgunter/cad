# Where on itself a carrier is held, and who chooses that point: round 1

Tree: `2fbbdaef7a`. The code that the answer rests on was read again there, and both probes were run again there, so every number below that a probe gives is from that tree. The kernel probe's outcomes are those of `63552a2142` but for one (below). Probes beside this file: `probe.rs` (kernel; run command in its header), `probe.py` (`f64` against 60 digits).

## Recommendation

1. **The construction that makes a carrier chooses the point it is held at, beside the piece it makes the carrier for, and from then on that point belongs to the carrier.** A motion maps it, a copy and a trim keep it, and nothing chooses it again. So a move changes no line parameter and no chart coordinate, and nothing stored in a chart is touched. The filed rule ("the point nearest the box's centre, chosen by the constructor from the carrier alone") is dropped. *(sure that the filed rule goes; likely on the wording of its replacement)*
2. **A cone is held at a point of its axis, with its signed radius there and its slope.** Since PR 10890 it stores its slope `k = tan α` already, so what is left is the point and the radius. Its apex is derived. There is one form and no variant: a cone whose piece reaches the apex is held at the apex with radius zero, which is today's numbers. *(sure of the form; likely that no apex reader needs more)*
3. **The two are nearly separate, and the cone does not wait.** The cone is the real need. For planes, lines and axes the kernel mostly does (1) already, and what is left is two or three doors.
4. **Text:** "Stored lengths" loses its exception for the apex. A short section states (1) and (2). "Re-posing" gains one sentence. **"A stored direction" does not change.**

**Why (1).** The point is the zero of a chart, so choosing it again is a re-parameterization of everything stored in that chart. A rigid motion changes no intrinsic coordinate, so it has no reason to re-parameterize. The box's centre is a point of the world and not of the carrier, so a rule that reads it cannot commute with a motion.

## Corrections to the premise

- **The filed rule contradicts two ratified texts, not one.** Beside PR 9965's sentence, DESIGN `[determinism.equivariance]` asks that constructions commute with rigid motions "unless that is provably impossible or costs something real". Here it is possible and costs nothing. (sure)
- **The filed rule's main reason does not hold.** It was that equal carriers store equal bits, which five readers rely on. (sure on the first three rows, likely on the last)

| Named reader | What it does on this tree |
|---|---|
| `clearance::one_sphere_value` | is gone (PR 9774). `one_sphere` asks for one surface record |
| `chart_region::declared_chart` | compares bits, but `glued_pair_overlap` sends planes and cylinders to authorities that do not. The other reader, `chart_region_overlap`, has one production caller (the census), which hands it only faces of one surface record, and one record's bits are its own |
| the same, for spheres, tori and cones | does compare bits. It holds after one motion moves both, and need not after two motions; it then refuses, never answers wrongly |
| `edge_wedge`, `splitting::finish`, `census` | I found no comparison of two carriers' stored bits; they go by key or by a decided margin |

- **Nor would the rule give equal bits.** Two statements of one plane, with one normal and origins a few metres apart, agree after exact, correctly rounded re-anchoring in 5,813 of 20,000 draws. The second origin is itself rounded, so the two planes differ by a rounding. (sure)
- **A fitted chart image cannot follow a re-anchoring**: nothing maps an admitted fit (`ChartMapRefusal::Admitted`; geom-core README, DL5.3). Under the filed rule every move would fit again or refuse, which is the behaviour PR 9965 removes. (sure)
- **The kernel already holds most carriers beside the piece.** An extruded wall is held at the middle of its segment, a swept line at its start vertex, a revolved cylinder at the foot of its own vertex on the axis, a plane × plane line at the point the caller hands it, a section ellipse on its arc. "Conics" already says it: "Its construction fixes which."
- **The tier-3 slab rows pin a body no construction makes.** Their planes are overwritten in a test to stand 5 km off. They should go on refusing, or be deleted; nothing is owed to turn them back.

## How large the need is

**Planes, lines, axes: small, and at the default ε nearly nil** (a stored point must be past 731 km along an axis). At the least ε (1.37e-12 m) I found two classes that the kernel itself makes:

| Body, all of it in the box | 1e-9 | least ε |
|---|---|---|
| a brick at (980..990, 980..990) split by a 30° plane held as the editor states it, at the foot of the *world's origin*, (1165, 673) | builds | **refuses** (plane's origin) |
| the same plane held at (985, 985) | builds | builds |
| a 1 m slab extruded from a sketch whose origin is 900 m from it, then moved −1800 m | valid | **refuses** (its caps are held at the sketch's origin) |

Beside these is a file that states a far point. The second row also shows that "in the box when stored" is not kept by a motion, while "beside the piece" is.

**Cones: real, and larger than the rows say.** At the default ε:

| Body | Result |
|---|---|
| tank, radius 100 m, narrowing 0.3 mm over 10 m, halved through its axis | refuses; the apex's stand-off reads 2.96e-9 m (reproduces the row) |
| two coaxial frusta stacked, one wall, radius 1 m, narrowing 1 mm over 2 m (apex 2 km off) | **the union refuses**; the two minted apexes part by 4.4e-10 m |
| the same as cylinders, or narrowing 10 mm | builds |
| the stack at radius 100 m, 0.3 mm over 10 m | refuses; the two apexes part by 3.2e-4 m |

At the least ε a *whole* frustum of radius 1 m narrowing 0.05 mm over 1 m does not revolve. I did not isolate the stack's refusal to the apex (one refusing stack has equal apexes), so the cone unit should pin it and not assume it.

One cone read from its stored apex and from a station at the piece (worst of 400 draws, from the stored slope; `C/2r` is the constant term of the line's quadratic, as a length):

| radius, taper, height | point off the wall: apex | station | line's `C/2r`: apex | station |
|---|---|---|---|---|
| 1, 1e-3, 2 m | 2.8e-13 | 1.9e-16 | 1.4e-9 | 4.3e-16 |
| 100, 3e-4, 10 m | 7.0e-10 | 2.1e-14 | 3.5e-5 | 5.8e-14 |
| 1, 1e-7, 1 m | 1.3e-9 | 1.7e-16 | 3.3e-2 | 6.3e-16 |

So the station form needs no rounding charge in the line's quadratic, and `ConeCharge` can go as Ev ruled (PR 8299). (likely: this measures the formula, not the kernel's reader)

## The final state

**Who chooses, and when**

| Event | The point |
|---|---|
| a sphere, a torus, a conic | unchanged: the geometry's own, or "Conics" |
| extrude, revolve, section, blend | one the construction already holds at the piece. Caps move from the sketch's origin to a vertex of the profile; the sketch keeps its own frame |
| a split plane | the foot of a point of the body it cuts. The editor states (normal, offset), so today's point is an invention of the lowering |
| a cone | one end of its generator: the end nearer the apex, so a wall that ends on the axis is held at its apex, exactly |
| rigid motion, reflection | mapped. Chart coordinates, spans and fits unchanged under a motion |
| copy, trim, merge | kept with the record |
| export | prints the stored point; for a cone, its radius there (STEP's own form) |
| import | the file's point, bit for bit, where the box holds it; otherwise the foot of the face's first vertex, correctly rounded. The kept arm makes the second trip a fixed point. A line that import builds keeps today's rule (`anchored_by_its_surfaces`) |

- **Only import needs exact arithmetic.** Sliding a plane stated 1,000 km off moves it 9.7e-11 m in plain `f64` and 8.4e-14 m when correctly rounded. Native constructions slide nothing far, so no place door is needed at `Interval`, and at a dual the point carries its own tangent.
- **Chart coordinates.** A cap's (u, v) is measured from a profile vertex, and a cone's `v` is slant length from its station. For a 1e7 m apex, `v` at the piece today is a 1e7 number, itself rounded at 1e-9.
- **What remains refused.** A trimmed piece keeps its parent's point, up to a box diagonal away, so at the least ε a trim followed by a long move can still refuse. That is "a limit of the kernel", as now. At 1e-9 a trim and a move cannot reach 731 km. I would not re-anchor for it.
- **The read-time slide** (`[geom-brep.face-anchored.datum]`) stays: it answers for two records of one set and stores nothing.

**The cone's readers of the apex**

| Reader | Final state |
|---|---|
| the piece reaches the apex (vertices, mesh fans, apex rulings, corner shapes) | reads the derived apex. It is exact where the cone is held there; otherwise it missed by at most 2.1e-13 m over 20,000 in-box apexes, against a floor of 1.2e-11 |
| "are these one cone?" (`CarrierEqRead::ConeApex`) | compares the axes, and the radius and slope at the pair's own extent, as a cylinder's arm slides its axis point |
| which nappe | the sign of the radius at the point, a length, in place of the sign of a height from the apex |
| rulings and lines at the piece | formed from the station |
| offset | radius at the station grows by `d·√(1 + k²)` (today: apex slides by `d/sin α`), the cylinder's rule at `k = 0` |
| closed forms through a far apex as a point (cone × cone, a tilted section's vertex) | re-posed at the station where the piece allows it; otherwise "Re-posing"'s lever clause already refuses that one reading |

The radius must be signed: a revolve gives every wall one axis direction, so a narrowing wall lies on the mirror nappe. STEP needs `radius >= 0`, so the exporter reverses the axis there. A signed *slope* would avoid both, but `ConeSlope` is positive by its mint; it is the cone unit's to weigh.

## Ratified text

Provenance: the box-centre rule was never ratified. PR 9580's body names it as "the filed unit", under effects, and asks nothing about it. The apex exception is Ev's answer to question 3 there, given until the cone is re-stored ("either way is fine"). "Changes no parameter" is question 1 of PR 9965, approved in terms.

- **New section after "Stored lengths", "Where a carrier is held":**
  > **A carrier is held at a point that its construction fixes, and keeps it.** Where the geometry has a point of its own, as a sphere's centre, it is that one. Where any point of a plane, a line or an axis would serve, it is one that the construction holds beside the piece it makes the carrier for. The carrier's chart is measured from it, so it is part of the carrier: a motion maps it and changes no coordinate in the chart, a copy and a trim keep it, and nothing chooses it again. Two carriers of one set may be held at two points, so whether they are one is decided, and never read from their numbers. A file's own point is kept where the session box holds it.
  >
  > A cone is held at a point of its axis, with its radius there and its slope. One whose piece reaches the apex is held at the apex, where the radius is zero.
- **"Stored lengths":** delete the last sentence (the apex exception). A cone is asked its point out to its radius, as a cylinder is.
- **"Re-posing", after the lever clause:** "A cone's apex is such a quotient, its radius over its slope, and is asked only where the piece or the reading reaches it."
- **"The consumed extent":** "A datum fixed by the carrier's form, as an apex, is read there" takes another example (a sphere's centre). A cone's is read as one free along an axis.
- **geom-brep O1:** the cone's offset, re-worded as above.

Until the code lands, the first and second carry *Not yet* with their rows.

## The alternatives

- **A. The filed rule, applied at every construction and move.** One rule and no caller involved. It loses on both ratified texts, on fits, and on its own reason. Coherent only if PR 9965's sentence is withdrawn.
- **B. The filed rule at the mint alone, then mapped by motions.** Satisfies PR 9965's sentence, and is the close rival. It loses because after one move the point is no function of the carrier, so nothing may rely on the rule, while every generic construction pays a projection (width at `Interval`) for a point worse than the one it holds. It is also up to 1.7 km from the piece.
- **C. Re-anchor whenever the piece changes.** Closes the trim case. Every trim then rewrites the chart.
- **D. Leave planes, lines and axes as they are; do the cone only.** Defensible: at the default ε nothing native is lost. It loses narrowly, since the two native refusals are cheap to remove and the rule needs stating anyway, or it will be proposed again.
- **E. Keep the apex, and refuse a far one, or hold it in two `f64`s.** The first blames the design for the kernel's numbers (Ev, PR 9580). The second is a rounding mechanism where a re-posing exists.
- **F. A cone with two variants, apex-held and station-held, as the ellipse has.** Not needed: radius zero is the apex form.

**Reversible?** (1) easily, being a choice per construction. (2) poorly, once its readers are converted.

## What `2fbbdaef7a` changed

- **The recommendation stands.** `ConeSlope` makes the station form a polynomial in what is stored (`ρ² = (r + k·h)²`), with no tangent taken. The apex is `r/k` up the axis, the quotient import already forms (`location - axis * (radius / slope)`).
- **The slope by itself does not lift the class.** Every refusal at 1e-9 is still there, with the same margins. At the least ε one stack more builds (radius 1 m, 10 mm over 2 m); the rest are as they were.
- **One more place reads a far apex.** `PlaneConePose` levers from the apex over the operation's region, and so meets a *virtual* apex that no piece reaches (the SECTCONE row on it, P1). Storing the station does not close that row: its question is over which reach the pair is read.

## For the orchestrator

- **Is it Ev's?** Yes, one short question: the new section, with "a move maps the point" as its reason. Ev was told of the box-centre unit, so say that it is withdrawn. The cone's form was already described to Ev; its text can go in the same PR.
- **Order.** Unblock the cone's row, which is still parked on the anchor row. Re-write the anchor row as three doors (split plane, caps, import), P3, small. The line-against-a-cone row still waits on the cone.
- **Pin in the cone unit:** the stack, and the least-ε whole frustum. I searched for no existing row for either, and filed nothing.
- **Not checked:** the some 380 source files that name an apex were sampled, not read; the import's frustum counts were not re-run; blends' and drafts' planes were not traced; whether a cap held at a vertex loses an exact zero that some row reads.
- **Errors in the brief:** `one_sphere_value` is gone. "Who asks" and the rest checked out.
