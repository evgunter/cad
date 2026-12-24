# Designer A report: the reach the section value reads a pair at

## Recommendation (likely)

**Read each surface pair once per operation, over a domain taken from that pair's own faces, and have every consumer in the operation read that one value.** The domain is the set of points the two carriers' faces can share in this operation, taken from all of those faces together. A cone reads it as a window along its axis measured from its apex. The table stays keyed by surface pair. The operation-wide region ball stops being the domain of a pose reading.

This changes ratified text: the second bullet of CURVED-DESIGN C3 in `crates/geom-brep/README.md` ("cut by one region for the whole operation"). The owner approved that sentence in PR 6127 with a per-pair region named as the one real alternative and rejected. So this is an `[ev]` question that reopens an answered fork, not a re-wording. `[one-way.readings]` and C5's "the pose is decided once … every reader reads that one" stay as they are; the recommendation is what makes them true for this pair.

Reason in one line: a pose reading's degenerate answers are claims over a domain, so the domain is part of the value. The region ball puts a point into that domain that no face of the body reaches (the frustum's apex), and that point alone turns a buildable pair into a hyperbola or a refusal.

## Premise check

Terms: the *section value* is `PairSection`, the one held reading of a surface pair. A *virtual apex* is the apex of a cone carrier that none of the body's faces reaches. A *stand-in* is a degenerate curve (here the two generators through the apex) served in place of the true section where it lies within ε of it. The *reach* or *domain* is the set a reading claims its answer over.

1. **The two readings do not contradict each other geometrically** (sure). With the apex gap δ inside ε, the true section is a hyperbola. The line pair is a stand-in that `pair_bound` proves within ε only over points at least ρ from the apex. Over the region ρ = 0, so the stand-in fails and the closed form answers the exact hyperbola or refuses in band (`ApexStandOff`). Over the face ρ > 0 and the stand-in holds. Both are sound. The defects are that the join orders on a carrier the held value does not hold, and that a refusal comes from a point no face has.
2. **The closed form is already written over the right domain; only the value narrows it** (sure). `plane_cone_section_read` takes a `Reach`, and `pair_bound` reads the reach's window along the axis. `PlaneConePose::decide` is what forces `Reach::Ball(region)`. The item's "not expressible as built" is about the pose type and the table's door, not the geometry.
3. **The keying is not the obstacle; the domain is** (likely). A value keyed by surface pair can be read over a domain built from that pair's faces.
4. **It is more than two readings** (likely, read from docs and call sites, not run). Inside the Boolean the plane × cone closed form is read by the table (region), by `join::pair_at_the_face` (face, pivot at the cover ball's centre), by `chord_join::section_case` (face, pivot at each chord's base vertex, so per chord) and by `boolean/sectors.rs` (its own window). `pair_at_the_face`'s doc says the chord's lever and pivot differ from its own.
5. **This fork was weighed before, and the brief does not say so** (sure). PR 6127 (fork row 224 in `docs/DESIGN-FORK-LOG.md`) put "one per operation, or one per surface pair", defined the per-pair region as "the box of all faces on each carrier, intersected", and rejected it because "a value keyed by surface pair must not change when a face on that carrier is split or trimmed". One designer was unsure on that point. The owner's answer was "your recommendation for the last thing sounds good". That is approval of the designers' recommendation, not a rule in the owner's own words.
6. **It is the cone's question, not plane × cone's alone** (likely, read not run). Sphere, cylinder and torus pairs depend on the region only through a lever, where a larger domain decides "generic" sooner and the generic answer is exact and carried. A cone has a singular point. `cones.rs` reads the apex's stance on the partner (`apex_stance`, `PartnerApexOnCone`, the `Pinched` refusals) whether or not any face holds the apex, and "two cones through one apex" is unbuilt by pose alone.

## Why the earlier reason does not hold against this

- **Split.** The hull of a carrier's faces is unchanged when a face is split, and the table is read once at the glue door before any split.
- **Trim.** An earlier operation that trims a face also changes the operands' boxes, so the operation region is no more invariant.
- **What the reason does rule out** is a single face's extent inside a pair-keyed value (the retired `section_cert::Reach`). I keep that.

## The answers as final states

**1. One domain per surface pair, from its faces (recommended).**
- *What it makes true.* The value holds what the join builds. For the frustum, the window excludes the apex, the pose reads the line pair, and the existing "apex clear of the region" arm lists two cut generators with `Span` carriers, which ride the carried lane. `pair_at_the_face`, `face_line_pair`, `on_one_line`'s use there and the `Err` arm of `held_off_the_value` retire. An apex is read only where a face reaches it.
- *Means today.* The glue door gathers the served face pairs of each key before reading it. `pair_section` takes a domain value in place of `Option<ExtentBall>`. `PlaneConePose` holds that domain, levers from it and cuts spans by it. A pose whose bound is derived over a ball reads the domain's ball. Other cone pairs dropping their virtual apexes is a *Not yet* with its own row.
- *What it still allows.* Two sibling faces on one carrier share one answer, so a face far from the apex reads hyperbola if a sibling stands near it. That is the price of one answer per carrier, and it is the exact section. While the open conic has no carrier on the value, the plane wall lane must mint from the held section and not classify again.
- *Open detail, easy to reverse.* Whether the domain is the hull over face pairs of the two covers' meet (tightest, what the workaround reads today) or each carrier's occupied extent, met. The near-rim row may tell them apart; I did not run it.

**1b. Keep the operation region; add only the carrier's occupied window for a singular point.** This is the smallest edit that fixes the class. C3 would gain a clause and keep its sentence. It leaves two domain notions, and it leaves levers overstated for small pairs in a large operation (PR 9603 kept `route_pose` off the value for exactly that reason). Defensible; I lean to 1 because it is one rule.

**2. Key the table by face pair.** Rejected. C4 says an edge on two surface records is their intersection. Two edges on the same two records would then carry two descriptions (a line on one face, a hyperbola arc on its sibling), and chords meeting at a shared vertex would no longer cut the same bits.

**3. Keep today's shape and bless a consumer's narrower re-read.** Rejected. It is two readings of one fact, which `[one-way.readings]` forbids. The held value says hyperbola where the body has lines, and every later reader (the interior-loop guard, the vertex pierce's `apex_line_pair`, the section certificate) has to learn the exception.

**4. Give the open conic a carrier and change no domain.** This stays inside the ratified text and is wanted anyway (`two-cones-of-one-aperture-meet-in-an-open-conic-that-carries-nothing` and the plane × cone *Not yet*). It is not a substitute: the in-band refusal between ε and K·ε remains, caused by a point no face holds, and a user's plane through a frustum's apex comes out as hyperbola arcs with a vertex scale of about δ.

**5. A tighter operation region (a box, not a ball).** Rejected. With a tilted axis the operands' box overlap can still hold the virtual apex. Only the cone's own axial coordinate excludes it.

## Worked example

Numbers by hand from `pair_bound`'s formulas, not run. Half-angle 45°, ε = 1e-6, K = 10. A frustum runs from 0.5 to 1 along its generators. A box face stands δ = 2e-8 from the virtual apex, tilted so the discriminant D = 1e-3.

| Reading | ρ | Bound | Answer |
|---|---|---|---|
| Today, over the region (holds the apex) | 0 | far start δ/D = 2e-5, about 20ε | hyperbola, no carrier; the join re-reads at the face |
| Recommended, over the pair's window | 0.5 | asymptote offset about δ/σ ≈ 4e-7, below ε | line pair, two cut generators, carried |

At δ ≈ 1e-8 today's region reading refuses outright; the recommended one still reads the line pair.

## Ratified text I would change

`crates/geom-brep/README.md`, C3, second bullet. In substance:

> What is searched is always bounded, and never by one face's outline. Two analytic surfaces are read over one domain for the pair in the operation: a set holding every point the two carriers' faces can share there, taken from all those faces together. So two faces on one carrier get one answer, and a point of a carrier that none of its faces reaches is not read. *Today's means*: the pair's own ball where the pose gives one, cut by the hull of its face pairs' covers, which a cone reads as a window along its axis from the apex.

Unratified text that follows: the module docs of `pair_section.rs`, `plane_cone.rs` and `section_table.rs`, and `region_for`.

## Confidence
The recommendation: likely. Premise points 1, 2 and 5: sure. Per-face keying is wrong: likely. The rows in the item stay green under 1: unsure, nothing was run. Other cone pairs share the defect: likely, not demonstrated by a row.

## For the orchestrator
- I ran nothing. Every behavioural claim is from reading main at the checkout.
- Not filed (read-only checkout), each belongs in `work/sectcone/`: `chord_join::section_case` and `boolean/sectors.rs` classify plane × cone at their own reaches inside the Boolean, so the pair has several readings even in ordinary poses; the cone pairs' apex decisions in `cones.rs` are read at a virtual apex.
- If the owner keeps the operation region, 1b is the fallback. Answer 4 alone does not close the item.
- The `[ev]` PR should quote PR 6127's question 1 and its rejected alternative, and say this changes that answer and why the split/trim reason does not reach a hull over all faces.
- GitHub content read: PRs 9603, 6121 and 6127, bodies and the owner's comments only.
