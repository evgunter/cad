# Fork 2 report: which sheet of its surface does a face lie on?

## Recommendation (likely)

**Make the cone surface kind one nappe, so that a face's surface is the whole answer and nothing about a nappe is stored on, derived for, or asked of a face.**
`Surface::Cone` becomes the locus `apex + axis·(v cos α) + radial(u)·(v sin α)` with `v ≥ 0`, its chart closed at the apex. The other nappe of the same double cone is a different surface: the cone with its axis reversed.

The reason: this is the decision Ev already took for the spindle torus (PR 6464, 2026-11-03), and the cone is the one kind it was not applied to.
- A spindle torus is two sheets (lemon and apple) that meet only at two points on the axis. A double cone is two nappes that meet only at the apex. At a spindle apex the surface locally is a double cone.
- PR 6464 rejected "one torus covering both sheets, a face picking one by its vertices" and made the sheet the kind. Its designers excused the cone in one line: "the cone gets away with two nappes in one kind only because its residual vanishes on both".
- The census is the bill for that excuse. About 24 sites re-pick the nappe from corners, slants, middles, walks and mesh points, with three different levers and four treatments of an undecided height.

Terms. *Nappe*: one of the two halves of a double cone, joined at the apex. *Opening / mirror nappe*: today's `v > 0` / `v < 0` half of `Surface::Cone`'s chart. *Height* `h`: a point's coordinate along the axis from the apex. *Slant*: its distance from the apex along a generator. *Band*: a margin between ε and Kε, undecided.

## Premise check

1. **The question as asked ("what should the kernel hold about which part of its surface a face lies on, and who knows it") assumes the surface is bigger than what a face can lie on.** That holds for exactly one kind. Every other kind's locus is a topological surface, and the spindle was made one on purpose. The part of the code the issue points at is `Surface::Cone`'s locus, not `Face`. sure
2. **No face on both nappes exists to be served.** `PropsError::NappeSpanning` says "a cone face stays on one nappe"; mesh refuses `BothNappes`, and its test doc says "no door builds one (a profile crossing the axis refuses at validation, and the union of two cones apex to apex keeps one face a nappe)"; offset refuses `NappeStraddles`; `validate.rs` lists it as a lane not built. So the double cone's only user is a face on its mirror half. likely: read from these sites, I did not read revolve.
3. **"Which side of the apex plane" is a proxy, and the disagreements are the proxy's.** The census's levers are `h` (F1), `h/cos α` (F2) and `2|h| sin α` (P5). They part as α nears 90°, which is where three of the four cited wrong answers live. DESIGN `[intrinsic.epsilon]` says a margin is a pointwise distance; the sign of a height is not the distance from anything a face is made of. sure
4. **The spindle half of the brief is the same matter, already settled in the type, and the census overstates what is left** (see "Errors in the brief").

## Ratified text I would change

- **DESIGN `[surfaces]`**, "A kind is a locus with one chart shape. Its chart, implicit residual and normal agree at every point…". Provenance: agent-written, put to Ev as numbered question 3 of PR 6464 ("strike it if you'd rather not ratify it"); Ev answered "sounds good!". So Ev approved the text on an explicit question, but did not write it. The double cone does not break its letter (its residual vanishes on both nappes). I would add the principle underneath, in words like: *a kind's locus is a surface at every point but its singular points, and no two parts of it meet; so a face's surface says which locus the face's points lie on, and no reader asks which part.* Current means: the cone is one nappe, the spindle one sheet. The cone line of `[sizes]` and the kinds list follow.
- **`geom` `Surface::Cone` doc** ("the complete locus — kernel faces will bound a single nappe by their vertices, as everywhere"). In a shallow checkout `git log -S` only reaches a 2026-12-23 graft, so I could not date it. It is a code comment from the early geometry milestones, not a ruling I could find. Weigh low.
- **`crates/geom-brep/README.md`** (offset section, "'outward' turns the distance on a cone's other nappe (`offset_nappe::face_nappe`)") and the `ConeOffset` contract ("pushforward along the continuous extension of the opening nappe's normal field"). Under the recommendation there is no other nappe and no turn. Not checked whether Ev's words; a consequence, not a separate choice.
- **`CarrierDesc::Cone`** doc ("the carrier is the DOUBLE cone… the axis is a LINE"): becomes a direction. See the off-question defect.

## The answers as final states

### A. The kind is the nappe (recommended)

What is true:
- **One encoding.** `Surface::Cone { frame, slope }` as PR 10890 leaves it, with `v ≥ 0`. A locus on the other half is written with the frame turned half a turn about its seam direction: `(u, v) → (π − u, −v)`. That map has Jacobian +1, so chart normal and `Face::sense` are unchanged (the chart normal already points away from the axis on both nappes). No `Nappe` field anywhere: axis direction is the one spelling. sure (algebra).
- **The residual is the nappe's.** With ρ the distance from the axis, `ρ cos α − h sin α` vanishes on exactly the nappe, as the torus residual with signed `R` and `ρ ≥ 0` vanishes on exactly one sheet. Chart, residual and normal then agree at every point, with no `copysign(h)`.
- **A point against a cone is one reading, the distance to the nappe**, in metres. In the meridian half-plane the nappe is a ray. The distance is `ρ cos α − h sin α` where the foot's slant `ρ sin α + h cos α` is not negative, and the distance to the apex otherwise. This is `geom::sheet_distance`'s shape, which already exists for the spindle. It is 1-Lipschitz and continuous through the apex, so a point within ε of the apex is on the surface like any other, and "height undecided" stops being a state.
- **Mint decides, once.** Revolve, chamfer, the section certificate's cone search and offsets produce the nappe from exact structure (which end of the generating segment is nearer the axis). STEP's `CONICAL_SURFACE` is a double cone (likely, from the schema's formula; not checked against the importer), so import is the one door that still reads a nappe from a boundary, at the file's band, and writes it as the axis.
- **Pair algebra stays the quadric's.** A line still meets the double cone in a closed form; each root is then a meeting iff its distance to the nappe decides Zero. That is how spindle roots are kept by `ρ ≥ 0`. The quadric form is a solver evaluator, which `[one-way.readings]` says is not a reading.

What retires:
- F1–F6 of the census (every face-level derivation), `geom_brep::Nappe`, the private `pcurve_cache::Nappe`, the bools and ±1s, `OffsetNappeRead`, the offset turn, `face_nappe_or_double`, `NappeStraddles`, `NappeSpanning`, `BothNappes`, `cone_elevation`'s `Option<Nappe>`.
- The point-level "nappe" predicates (P1–P5, P7, E1, E2, E5–E7) become the one on-surface reading or disappear.
- The clearance questions (F4, E3, E4, P6, E8) were never nappe questions. They ask how far something is from the apex *point*, and should say so (slant, not height). Whether a face reaches its apex is structure: tier 3 already makes the apex a vertex ("chart singularities are vertices").

What it makes impossible: a face on both nappes; an edge, a normal, an offset seed or a certificate on "the other nappe" (all four cited rows' class); two encodings of one locus; a singular row inside a chart's domain (mesh's special case).

What it leaves possible that should not be: a loop that does not lie on its face's surface. That is every kind's incidence invariant, read by the checks that already exist. `embed/a-cone-face-whose-whole-height-is-within-the-band…` is only partly this (a face smaller than the band beside its apex) and is not closed by the type alone. unsure

Consequences worth seeing:
- An hourglass is two faces on two surfaces, tied at an apex vertex. The union of two cones apex to apex already builds it that way.
- Two cones with opposite axes are never one surface; their pose is a touch at the apex.
- A plane meets a nappe in one connected curve (one hyperbola branch, never two) or two rays from the apex.

Reversible: yes, in the sense that the wider kind can be re-admitted; but it is the kind's definition, so it is the direction to settle first.

**Worked example** (the honeone normal row, census 2e). Cone of half-angle 88°; a face on the opening nappe; a point `p` on the mirror side, `|h| = 0.5ε`, ρ > Kε.
- Today: `face_outward_normal` accepts `p` (its distance to the face's nappe, `2|h| sin α`, is under ε), then `implicit_gradient` takes the sign of `h` and returns the mirror nappe's normal, 176° from the face's (census's number; not run).
- Under A: `p` is within ε of the nappe, so it is on the surface. Its normal is the nappe's at its foot, by one formula with no sign of `h` in it. There is no second normal to return.
- Same face, an edge lying on the mirror half at slant `s` (the pcert row): its certificate measures to the face's surface, reads `s·sin 2α` (or `s` when α ≤ 45°), and refuses. Today it certifies against its own middle's nappe.

### B. The face (or its surface slot) records a nappe

`Face { surface, sense, loops, nappe }`, or `Surface::Cone { …, nappe }`.
- On the face: a field with meaning for one kind in nine. It must be kept in step with the loops by hand, a second statement of what the boundary says. Every reader below `topo` (certificates, pcurves, props, normals) takes `&Surface` and would need the nappe passed beside it at every call. A value that always travels with a surface belongs in the surface.
- In the surface: that is A with two spellings of each locus, (axis, mirror) and (−axis, opening), which coincidence then has to fold. Loses to A on `[one-way]`.
- The point readings still need a rule for the apex; B does not supply one.

### C. Keep the double cone; one derived face reading and one point reading, read by all

The smallest change that meets `[one-way.readings]`: `face_nappe_reading` becomes the only face-level home (perhaps kept with the rest facts), with one treatment of an undecided corner, and one point-level predicate.
- It is a decision with a band about something that has no band: a valid face with a corner between ε and Kε of the apex plane has an undecided nappe, so it either refuses valid faces or folds, the dilemma the census found (section 3e, 3f).
- It decides on the height proxy, at a lever that fails on flat cones.
- The readers in `geom` and `geom-brep` hold no face, so the answer is passed down as in B.
- A face on both nappes stays representable and refused in five places.
It is coherent, and is what "leave the kind alone" means. It loses because it makes the bad states agree with each other but leaves them all representable.

### D. As today, with agreement tests between the sites

Not coherent with `[one-way.readings]` ("two readings of one fact can decide it differently inside the band").

## The spindle: same matter, and what is left of it

Same matter, one step further on. The kind is already the sheet, so no face asks which sheet. What remains is that some readers of a `Spindle` measure to the meridian *circle* and not to the sheet (`Meridian::signed`, `chart_distance`, `culled`, `implicit_residual` off its zero set), while `contain` uses `sheet_distance`. That differs only where the circle's nearest point lies across the axis, beside an apex. Under A the cone has the identical clause (foot across the apex → the apex). So it is one rule for both kinds, and for the spindle a defect against settled text, not a fork. likely

## What this implies for the next question (a point's distance to a carrier)

- **The distance is to the kind's locus**: the nappe, the sheet. With A there is no "cone: nappe or double?" (the census's Q3), and Q2 (sheet or circle) is answered by `[surfaces]` as it stands.
- **It can be signed on every analytic kind**, because each locus now separates space in two (plane, cylinder, nappe, sphere, spheroid, ring torus, lemon, apple). `sheet_distance`'s doc says a signed one "would change sign" at the apex; I believe that is true of the circle's sign and not of the side-of-the-sheet sign. unsure, worth the next designers' check.
- **Beside a conical point the foot is the apex**, flagged singular. That gives `ChartInverse::point`'s `singular: true` a meaning that is not a fold.
- Readers of the linearised or double forms are then either solver evaluators (kept, deciding nothing) or defects.

For fork 1 (extent): pair facts about a cone become facts about a nappe, so "the far nappe's start" and the virtual apex pair in plane × cone have no second half to bound. I did not read those doors. unsure

## Feasibility, kept out of the ranking

A touches every cone arm (PR 10890 touched 358 files for a rename of the same field) and should land after it. Open PRs 10600, 10891, 10902, 10909, 10770, 10772, 10930 and 10369 edit nappe code that A deletes. That is cost, not a reason; but the sequencing is real.

## For the `[ev]` PR

- One-sentence proposal: *a cone surface is one nappe, as a spindle surface is one sheet, so a face's surface alone says where its points may lie.*
- Principle: `[unrepresentable]` (the two-nappe face, the wrong-nappe edge), `[one-way]` (one spelling), `[intrinsic.epsilon]` (distance to the locus, not sign of a height), and `[surfaces]`' locus sentence, extended as above.
- Questions, each a word: (1) Is a cone surface one nappe? (2) Does `[surfaces]` state the rule that no two parts of a kind's locus meet?
- On "no" to (1): C is the fallback, and it then needs its own question (what an undecided corner means).

## Confidence

- Recommendation A over B, C, D: likely.
- Spindle torus and double cone are the same structure: sure.
- The `(π − u, −v)` re-framing keeps normal and sense: sure.
- No door builds a two-nappe face: likely (comments and refusals, not the constructors).
- STEP's cone is double: likely.
- A closes the pcert, honeone-normal and shell rows as a class: likely. The embed row: unsure.

## Errors in the brief, things unchecked, defects off the question

- **`point-to-carrier.md` §3B is wrong for `implicit_residual`** (likely, by algebra on `implicit.rs`). With `R` signed and ρ = |w|, a point on the other sheet reads `−2ρR/r`, not zero. So it is *off*, not "on", and the gap between the two groups is a bounded factor beside an apex, not a feature size. `Meridian`, `chart_distance` and `culled` not re-derived.
- **Two readings of "one cone" exist today.** `geom_brep::carrier_eq` treats cones with opposite axes as one carrier ("the axis is a LINE"); `step-import/one_record.rs::round_gap` says "two nappes, never one locus". That belongs under `work/honeone/import-reads-two-carriers-as-one-by-its-own-distance.md` or fork 1. A settles it for import's reading.
- `offset_nappe.rs`'s module doc is stale, as the census says.
- Not read: revolve's validation, `rest::at_apex`, `ConeOffset`, the pair-section doors, the earlier forks beyond `boolean-at-a-cone-apex`'s record (decided between the designers without Ev; no ruling there bears on the locus). `cone-apex-reading`'s branch holds only its blinding note.
- No files written; nothing in the repo changed.