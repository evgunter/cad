Review report, PR 12028

**Review report, PR 12028** (head 796708a3fed, against 2ff978d5abe)

**Verdict: APPROVE-WITH-FIXES.** I found no pair certified past ε beyond the item 2 cases the author already knows. Findings 1 and 2 are sound readings that are newly refused.

Runs were at f64, ε 1e-9, except where said. "Main's reading" means this tree with the spread check and `slipped_apart` switched off at run time, not a build of the base.

## Findings

**1. MINOR (sure, run). `injective.rs:28640` (`one_spread`): a pair within ε is refused at a reflex corner, and embeds if the two slips are swapped.**
- Body: a floor X that runs on past both ends of the shared edge (270° corners), with a wall Y climbing from that edge.
- "Under Y" is X's offset plus Y's, taken along Y's normal.

| Rise | Slips X, Y (ε) | Under Y | Across the bisector | Main's reading | This PR |
|---|---|---|---|---|---|
| 1 | 0.95, 0.30 | 0.972 ε | 1.155 ε | Embedded | **Refused** (Departure) |
| 1 | 0.30, 0.95 | 1.162 ε (0.972 under X) | 1.155 ε | Embedded | Embedded |
| 4 | 0.95, 0.50 | 0.730 ε | 1.143 ε | Embedded | **Refused** |
| 0.5 | 0.80, 0.27 | 0.986 ε | 1.041 ε | Embedded | **Refused** |

- A convex wedge with the first two rows' slips embeds.
- Likely cause (by inspection): X's side runs through its reflex corner, and the carrier arm does not read such a side. Only the bisecting plane is left there, and its spread is larger than the carrier's.
- `slipped_apart` is not the cause: the refusal stays with it off.
- So the refusal depends on which face slipped, not on how far the two overlap. If that is accepted, the README bullet and the PR body should say so. Both read as though only pairs past ε refuse.

**2. MINOR (sure, run at unit level). `injective.rs:3842` and `:3998`: the check at the contact's point uses the whole cell's bend sign.**
- `against(…, kappa)` takes the cell's `kappa`, although the point's own (`here`) is known.
- Where a wide cell's bend has no one sign, a side off the carrier *with* the bend is charged `|v|`, and the pair refuses at once.
- Unit cylinder, side 0.6 ε off with the bend, depth 0.6 ε: a cell 0.01 rad wide reads `Within`. Cells of 1.6, 2 and 3 rad give `Refuse(Deep)`; without the added place they give `Split`.
- This breaks the function's own argument that a failure at the point fails on every cell holding it. `end_parted` passes such a `kappa` in.
- The corner has the same code (by inspection). I built no whole body for this.

**3. MINOR (sure, run). Two of the new sums have no row that goes red.**
- Dropping `past` in `corner_depth` (`:3998`) and dropping it over the cell in `contact_depth` (`:3867`) both survive. I ran `slipped_plane_rows`, the cut-corner, corner-on-its-edge, contact-depth and crease rows, and every test whose name contains `contact` or `corner_point`.
- The PR body lists `corner_depth` as done.

**4. MINOR (sure, run). The PR body is wrong about 10264.**
- It says a pair near two shared edges "is parted through `read_apart`, which holds the spread". That reading goes through the rim's graph, where `zero_off` is `None` for both faces.
- Traced in `two_sides_along_one_of_two_shared_rims_are_parted_by_its_graph`: torus against torus, and cone against torus. The row goes red if `None` refuses.
- So each face still concedes ε there. The doc at `:31121` says as much: "conceded for itself".
- 11495 holds by inspection: `beside_into_corner` adds the vertex's offset to its depth.

**5. MINOR (sure, inspection). Docs that are now false.**
- `:3779` still says the depth is "never summed with the shared edge's certified error". The paragraph added below it says it is.
- The README says that where a depth is conceded at the same points "the code adds the two". The quadric between two spline faces does not (`injective/quadric.rs:378-379`): depths and heights are each held to ε, up to 2 ε together, as its module doc says. Neither the README nor the new rows mention it.

**6. NOTE (likely, inspection). `:28726` (`recorded_off`): its doc claims more than the residuals give.**
- "Each residual is a bound on that zero's distance off the cell the separator is built through" fails in two cases:
  - a side that runs on past its edge's end, since check 5 reads the edge's span only;
  - a corner spelled from another edge under a plane through E, since E's own end pin is left out.
- I found no wrong certificate from it. Between planes, the piece on E itself holds the same spread, and past the end the overlap is linear between boundary points that are asked separately.
- That argument belongs in the doc. It rests on both faces being planes, the only faces with these residuals.

**7. NOTE (sure, inspection).** The tracker row being closed says pairs "are refused at once (`slipped_apart`)". That holds only for one shared line, one piece per face and one side on it. Finding 1's bodies are refused by the ordinary walk, in 2 to 4.5 s against 0.1 s.

## What held

- **Item 1.** 599 random notched bodies, slips and tilts drawn at random, all passed by tier 3.
  - I compared each verdict with the least of three spreads: under X, under Y, across the bisector.
  - No body past ε under all three was certified.
  - Two were refused within ε (finding 1), and one at 0.9994 ε, which is my printed rounding.
  - 60 random wedges showed nothing certified wrongly. A wedge turned, and one a hundred units out (that one also at `Interval`), gave the right answers.
- **Item 3.** By inspection, every `Clear` is on its own side by more than the band, so the overlap is at most the other face's own offset. An unnormalised `ψ` does not change that.
- **Item 5.** Sign, `toward` and the hull over a run are right. Opposite sides cannot overlap along the parting. No short, sign flipped, by size, and applied on opposite sides each turn the row red.
- **Item 6.** The sign is right for each bend. The fault is which bend is asked (finding 2).
- **Item 7.** The `slipped_apart` argument held in what I ran: with it off, the refused bodies I retried were still refused, two scan bodies and the wedge of 30 ε by running out of cell pairs.
- **Mutants that go red:** no spread, spread by size, `slipped_apart` off, and the place not added, added by size, or with its sign flipped. Without the recorded residuals, the corner-on-its-edge rows ran past 60 s; I did not see a red.

## Ratings

- **Idiom and structure: 4.** One reader for the spread and one for the depth, both used at every caller.
- **Test quality: 3.** Good both-ways rows for planes and ties. Two sums are unguarded, and there is no reflex end, unequal slip or tilt.
- **Honesty of docs and comments: 3.** Open gaps are marked and tracked, but findings 4 and 5 are false statements.

## Style

- **Q1 (likely; matters most).** The quadric's height and depth, `lens_bends` (`:23305`) and `bends_onto_face` (module doc, about `:255`) still concede a depth "not summed" with the vertex's gap. They are the class this PR fixes, and the body's sweep covers open PRs, not these.
- **Q2 (likely).** `slipped_apart` has 14 lines of argument for a cost guard, and repeats `read_apart`'s opposite-sides test by hand.
- **Q3 (sure).** `held_to_one_eps` slips both faces equally, which is why finding 1 was missed.
- **Q4 (sure).** Finding 5, and `:31121`.
- **Q5 (unsure).** `one_spread` answers yes when it has read nothing. A three-way answer would have shown the item 2 cases at the call.
- **Q7 (unsure).** `(rate, past)` and `(level, level_at, off)` are bare tuples of like types, easy to swap.
- **Q8 (likely).** The closed row now holds a "Measured" paragraph that its "Fixed" section overturns, so a new reader meets the wrong conclusion first.

## Not checked

- Curved pairs as whole bodies: my plane-and-cylinder wedge ran out of time at 0.6 ε each, with no verdict. Tori and spline walls were not built.
- Tied vertices and tangent contacts beyond unit rows.
- `slipped_apart` over wide `Interval` families. Slots were not built.
- ε 1e-6 and 1.37e-12, sweep, the slow set, the gate scripts, and the PR's sampled table.
- The base commit was not built.

**The clone is not clean**, as you asked. `/home/user/rT1/cad` has run-time switches (`R12028=…`) in `crates/topo/src/injective.rs`, one line in `lib.rs`, and `crates/topo/src/r12028_rows.rs`. Finding 1 reruns with `R12_N1="1 0.3 0.95 0 0.3 0" /home/user/rT1/r12028_bin3 r12028_notch_one --nocapture`, and finding 2 with `r12028_wide`. None of my processes are left running.
