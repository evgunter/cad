# What a sketch offers for an ellipse

## Recommendation

A sketch needs two things for an ellipse: one whole-loop shape, and the leg it already has, written after `.tangent()`.

1. **`ellipse(c, along, semi_along, semi_across)` is a whole loop**, beside `circle(c, r)`. `c` is the centre, `along` a direction, and the two lengths are the semi-axes along it and across it. *Why:* a closed curve has no corner to start from, so a chain can only draw one by inventing vertices. (`likely`; the arguments' form is the least sure part)
2. **`ellipse_to` can be written after `.tangent()`, and its start is then checked against the tip's direction.** The joint is declared smooth, and refused if the ellipse does not in fact leave that way. *Why:* `docs/PATHS-DESIGN.md` §2 already says this of every leg whose own data fix its departure. The gap is in the unit's spec, which predates that rule. (`sure` that the rule covers it, `likely` that it suffices)
3. **No third form now.** A mode that *constructs* the smooth start, with the centre derived, has a clean definition (state D below), but no outline in the row needs it. (`likely`)

**This changes `ellipse_to` in where it may be written, not in its arguments.** `Stretched { c, along, factor, winding, p }` stays as approved. The verb gains rows at a tip with a bound direction, and `p` takes `Start.arrives_tangent()` as well as `Start`. Both fit in the unit being built.

Only 1 needs Ev as new design. 2 applies a rule already on the page, and is worth one sentence in the same PR.

## Premise check

**The row's table is right as today's code behaves** (`sure`). I replayed it on circular `Center` arcs, which stand in for `ellipse_to` because the junction check reads only end tangents and arms (`crates/profile/tests/zz_probe_ellipse.rs` on this branch).

| Outline | Today | With the joint declared* |
|---|---|---|
| whole, one leg | refused, zero chord | not a leg's job |
| whole, two legs | refused, turn is zero | closes, validates |
| wall, then head | refused, turn is zero | closes, validates |
| two heads, seam at a pole | refused, turn is zero | closes, validates |
| slot with two round ends | refused, turn is zero | closes, validates |
| two heads, seam at a wall–head joint | closes, validates | |
| head then wall; half and chord; bud | closes, validates | |

*Declared today by `.tangent().tangent_arc_to(p)`, which gives the same circular arc. It shows that such loops close and validate. It does not run the new check, nor an ellipse.

**Its reading of the cause is out of date** (`sure`). It says a leg whose data fix its departure can never be entered smoothly. That was the rule when `ellipse_to` was approved:

- PR 7251 (2026-11-22) let only `line_to` be checked after `.tangent()`. A designer's reason there was that an arc never needs it, since `tangent_arc_to(p)` "already says it without redundancy". Ev wrote: "i am a little surprised that only line_to has/needs a checked version, but that's fine".
- That reason holds for a circle, where a start direction and an end point fix the arc. It fails for an ellipse, which has two more freedoms and no such verb.
- PR 8631 (merged 2026-12-09) then made `Bulge`, `Via`, `Center` and `arc_onto` checked legs at any bound direction. §2 now states it for the whole class: "From a `Directed` tip the departure they derive is checked against it".

The `ellipse_to` spec was "checked against the ruled lattice on 2026-11-22", so it never met this rule. The PR 7451 question about a smooth joint into an ellipse is answered by it.

*Provenance:* PR 8631's body says it records rulings Ev made in a session. The sentence about arcs is agent-written, and I found no comment on the PR that approves it by name. It is on main, and its premise ("check, never re-author") is general.

**What the issue is evidence of:** the vocabulary has a whole-loop form for each closed curve, and a checked entry for each self-aiming leg. The ellipse was added as one verb and given neither.

## The final state

**The shape.** `ellipse(c, along, semi_along, semi_across)`:

- It has one vertex, at `c + semi_along·along`, and one full-turn segment. The profile format already stores that (PR 10355), with these same four values, so nothing is derived.
- Either length may be the larger. A rule that `along` is the long axis would fail when a slider crosses equality.
- Equal lengths draw a circle, by whatever Ev answers on PR 10422. On a no there, it refuses and names `circle`.
- Each length must be definitely positive, and is refused by name otherwise.
- `along` is an argument, although `rectangle` is axis-aligned and leaves a turned one to a chain. A turned rectangle's chain has only the corners it really has. A turned ellipse's chain would have two vertices nobody meant, and so two extra edges on every rim.

**The leg after `.tangent()`.** The hollow vessel's outer side, with a 2:1 head at each end:

```text
start((0, -h/2))
  .ellipse_to(Stretched { c: (0, 0), along: +y, factor: 0.5, winding: Ccw, p: (r, 0) })
  .tangent().line(L)
  .tangent().ellipse_to(Stretched { c: (0, L), along: +y, factor: 0.5, winding: Ccw, p: (0, L + h/2) })
  …                                        // here h/2 = r/2
```

- The check is an arc's: the sine of the angle between the two directions, times a lever, against ε. The lever is the ellipse arc's arm as PR 10355 defines it, the shorter of the semi-diameter conjugate to that end's and the chord. Past the band it refuses `DepartureOffDirection`, or `JunctionCusp` in reverse. In band it escalates.
- `.cusp()` before the leg, and `p: Start.arrives_tangent()`, follow from the same page with no new text.
- **The check does not fight rounding** (`sure` for `f64`). Over 200,000 slot ends turned to random angles, with centre and tip computed in doubles, the worst miss was 1.2e-14 m, against ε = 1e-9.
- **Its cost is that the centre must be right.** On a 2:1 end, a centre that is off by δ along the wall misses by 2δ. So the author writes the centre from the wall's own variables, as `Center` arcs already ask.
- *Not measured:* over a wide parameter box on a turned outline, a checked direction may be undecided where a constructed one would not be. `Center`'s own check of `p` has the same exposure.

**What it makes true.** Every row of the table can be drawn, from any starting vertex. Each act has one spelling: a whole ellipse is `ellipse`, an arc is `ellipse_to`, and a smooth joint is `.tangent()`. No refusal is loosened: a zero turn that nobody declared still refuses.

**What it leaves possible.** Two half arcs with smooth joints also draw a whole ellipse. So do two half circles beside `circle`. It is a different loop, with two vertices the author asked for, so I would not forbid it. It also makes an `ellipse_split` unnecessary.

**Still not drawable by its natural data:** an ellipse arc that leaves smoothly from a line that is parallel to neither axis (a bottle's sloped shoulder), where the author knows the direction, the end point and the proportions, but not the centre. The centre has a closed form, so it can be drawn, but only by working that out by hand.

## Alternatives

**A. `ellipse(c, r, along, factor)`, in the leg's words.** One way to say an ellipse in both places, and a stretch slider reads the same in each. It is a defensible second choice. It lost because the factor form was chosen for the leg on a ground that is absent here: the tip already fixes the size, so semi-axes would say it twice. With no tip, an ellipse 30 by 17 would be written with a computed factor of 0.5666…, where `crates/profile/README.md` VQ5 wants what was written. Easy to reverse until documents hold it. (lean `likely`)

**B. No shape; two smooth arcs draw a whole ellipse.** It is the smallest vocabulary. It lost because the author must invent a second vertex, which then becomes edges and names on the body, and because `circle` sets the opposite precedent.

**C. The leg closes on its own entry as a full turn** (`p: Start` from the entry). It adds no form. It lost because the same data mean "no arc" or "a full turn" with nothing to say which, and the circle's leg refuses it for that reason.

**D. A leg that takes the tip's direction: `ellipse_to(End { along, factor, p })`.** It is well defined: a stretch keeps tangency, so the arc is the stretched image of the one circular arc that leaves along the pulled-back direction and ends at `p`. It constructs the joint and needs no centre.
- *For:* it covers the sloped shoulder, and §1 prefers tangency that a verb constructs.
- *Against, today:* every outline in the row has a centre its author knows, usually on the axis or the slot's middle line. And it checks less there: a wall that ends at the wrong radius still draws, with a head that does not meet the axis squarely.
- It would join the same family later with nothing to undo (`[recipe.forms]`), so file it to wait for an outline that needs it. If it comes, `Stretched` is a poor name beside it, since both are stretched. Renaming that mode `Center` now would avoid this. It is optional, and I would leave Ev's name.

**E. Stretch a whole path or loop** (`stretched(along, factor) { … }`). The most general: every arc mode would get its ellipse. It lost because a radius written inside would no longer be one, a fillet inside would not be a fillet, and written points would leave the profile's own coordinates, against §2.

**F. Let `ellipse_to` accept a zero turn with no word.** It lost because §4 item 1 exists to stop exactly that.

**G. Leave it as it is.** It lost because an elliptic hole cannot be drawn, though the format stores it and `[surfaces]` has a kind for its wall.

## Text and work

- **PATHS-DESIGN:** §2a gains the shape as an item beside `circle`. §3's whole-loop row gains `ellipse`. §2's list of self-aiming legs gains `ellipse_to`, and its lever sentence ("the lesser of radius and chord") gains the ellipse's arm. No ratified clause is retired.
- **README V4:** its list of complete forms gains `Ellipse` (and so does `LoopProgram`).
- **The `ellipse_to` spec:** replace "junction-checked on a directed point" with the present §2 rule. Its "Check first" is answered, and its "heading-taking mode: not ruled" becomes state D's row.
- **Sequencing matters.** The checked arc legs are filed inside `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`, 40 points, parked behind three units. The ellipse need not wait. A row for this one verb at the two directed states, plus the refusal, looks independent of that rework (`likely`; read, not built). The lily bud needs neither part.
- **The shape's doors:** `profile`, `LoopProgram`, Python's `ellipse(...)`, the viewer's list of loops, and `lift`. It can be its own small unit on PR 10355.
- **What this does not give:** a body. An extruded ellipse still waits on the elliptic cylinder, and pairs with an ellipse on the planar reader.

## Found on the way

- **§2a says a circle is "one full turn at one vertex, at +x". The code draws two half turns**, with vertices at ±x (`circle_kernel`, `CIRCLE_PIECES`). The page's *Not yet* table does not list it, and I found no row for it in a text search. It belongs to PROFILE or PATHS. It matters here because `ellipse` should follow the page, and would then differ from today's `circle`. I have not filed it.
- **No errors in the brief** beyond the premise above.

**Not checked:** `ellipse_to` itself (its branch held no code of its own), the check at `Interval` or `Sym`, and the viewer's forms.
