# Review A
**APPROVE-WITH-FIXES.** I found no certified pair past ε and no plausible valid body lost. The fixes are to text, one dead flag and one threshold that lacks an argument.

"Main" below is this tree with the ends switched off, not a build of the merge base.

## Findings

**1. MINOR, sure (by inspection, and run): an unread end is reported and nobody hears of it.**
- `one_spread` returns `Unread` for it (`injective.rs:30266`). Every caller treats `Unread` as `Within`: `pieces_parted`, `parts()` and `slipped_apart`.
- `past` drops the flag (`:30385`). So do `with_ends`' two levels, and `miss` skips such ends (`:5883`).
- So it is conceded once a face, beside a spread already near ε. That is no worse than main, but the text should say so.
- An edge with no `over()`, or with no uses, is skipped with no flag at all (`edge_ends`, `:30394`). I am unsure whether a built body can have one.
- **The body's mutant "an unread end refused", listed as killed, did not reproduce.** I made `(true, false)` answer `Past`. All 1,202 `injective::` tests passed, and so did 23 of the 27 other topo tests with `embedded` in their names that had finished. An unread end was logged nowhere. That fits "no corner in the fast sets comes to that", and does not fit "killed". Say what the mutant was, or drop it.

**2. MINOR, sure at the reader, unsure for a body: the left-out vertex has the wrong radius** (`:30364`).
- The doc says that a vertex decided to be more than ε off "says nothing of how far they overlap". Between ε and 2 ε it can.
- Demonstrated on `EdgeEnds::over`: vertex 1.05 ε off, one end at 1.5 ε and the other at 0.06 ε, each within ε of it. Both read as 0, though they are 1.44 ε past each other.
- I found no body. A vertex that a plane or carrier is built through is within ε of it. The case I could not close is a plane chosen for a spline edge, which holds that edge only to the band: its end may be up to ε off, and the vertex ε past that.
- The row's 1.2 ε case (`:84575`) puts one of its two ends 2.15 ε from the vertex. No body has that, so the row pins the rule without testing its risk.
- State the argument, or count vertices out to 2 ε.

**3. MINOR, sure (inspection and arithmetic): "need not ask" at order two is argued wrongly** (`:30289`, the body, the row).
- A sine whose depth is within ε is not thereby small: it is `√(2·depth·κ)`. The ends' share is beside the depth and in no sum.
- At depth 0.95 ε and ε 1e-6, a 1 mm radius adds 0.04 ε, 0.1 mm adds 0.14 ε, and 0.01 mm adds 0.44 ε.
- At ordinary sizes this is negligible, so the code may stay. The text should give that reason and the size, and the class row should say "not summed" rather than "it need not". I planted no contact.

**4. MINOR, sure (inspection): the stored vertex does enter one sum.**
- `beside_into_corner` takes `f0` at the stored vertex (`:4569`) and adds the larger of it and the ends to the depth.
- The body says "The stored vertex enters no sum", and the README that such a vertex "adds nothing" (`README.md:1155`).
- It only refuses more. Exempt this arm in the text, or read the ends alone.

**5. MINOR, sure (inspection): the table headed "every arm that signs a corner" leaves two out.**
- `flat_walls_part`, through `wall_at_its_ends` (`:30722`), parts two flat faces whole. It reads each edge's own end at the shared vertices, so it is sound, but it is in neither the body's table nor the row's.
- Where a zero has no value, `one_spread` returns before any end is asked (`:30255`). The row's table lists this; the body has it only under "Not yet".
- The quadric and the pencil are both named in the row. The quadric's 1.9 ε is given, and the pencil is honestly "no body was built".

**6. NOTE, sure (run): pairs with badly placed ends are lost although some plane holds them within ε.**
- Planes with ends up to 0.95 ε off, drawn to overlap: 128 of 2,400 pairs that main certifies are refused, though their overlap along the best plane is under 0.95 ε. The cause is the README's own "not yet": one plane is read at a vertex shared alone.
- With ends up to 0.5 ε off, none of 500 was lost; at 0.7 ε, 8 of 500. The body's one real case, ends 0.75 ε apart, is therefore not far from where losses start.

**7. NOTE, sure: "Read once for a pair of cells" (`:30297`) is false.** An `EdgeEnds` is built per piece pair in `pieces_parted`, per separator in `first_order`, and again in `slipped_apart`. Each reading walks every edge of the face.

## What the oracle said

It was written before I read the diff's rows closely. It takes the least overlap over all normals that part the two corners' headings.

| Corners at one vertex, ends up to 0.95 ε off | Asked | Past ε | Main certifies | Head certifies |
|---|---|---|---|---|
| Two plane corners in random poses, lines and arcs, both orders, at 1e-9, 1e-6, 1.37e-12 | 2,400 | 253 | 48 | **0** |
| Slab, `F` and `G`, all edges slipped in 3D, posed at random, the 1e-6 run 30 units out; in-plane overlap; same three ε | 104 | 28 | 9 | **0** |
| Slab, any two of its six faces at the vertex (planes and cylinders, sharing a vertex or an edge), 1e-9 | 159 | 0 | 0 | 0 |

The third row never got past ε, so it tests cost and not soundness.

## Claims that held

- **One direction.** Each `Implicit` is a distance with unit gradient, so value over norm is metres. `ended * grad` cancels with the division after it.
- **Which end.** Evaluating the image on the surface makes lifts and poles harmless, and closed or twice-used edges give both ends (inspection).
- **The tie.** `level`, `level_at` and `miss` are the fields that hold the vertex. I found no other.
- **Rows go red for what they say:**

| Mutant | Rows red |
|---|---|
| No ends | 10 |
| First face only | 6 |
| `past` zero | 3 |
| `away` always on | 9 |
| `away` off | 1 |
| Tie's ends off | 2 |

- **The strip row's four fifths is a repair.** Its geometry is scaled as a whole, the old slips are kept as a refusal at one of the five places, and it still goes red when the cut corner is not moved.
- **Valid bodies.** The slab with nothing slipped, at 1.37e-12: 30 bodies tried up to 3 units out, 25 passed tier 3, and head and main agreed on all 25. Only 6 of those were embedded, so this is weak evidence. I found no modelling step past 0.41 ε.

## Ratings

- **Idiom and structure: 3.** One reader is asked in four arms, but it copies an existing one and carries a flag nobody reads.
- **Test quality: 4.** Each arm has a row that goes red. Order two and the unread end have none.
- **Honesty of docs and comments: 3.** Costs and gaps are disclosed unusually well, but findings 1, 3, 4, 5 and 7 are sentences the code does not bear out.

## Style

- **Matters most (Q1), sure: `edge_ends` (`:30394`) is a second copy of the closure in `ends_apart` (`:29006`).** The loop over uses, the `plane_chart`/`image` choice, the `chart_curve` match and the end test are the same. One returns chart points and refuses on none, the other returns space points and falls back to the carrier. Neither names the other, and `wall_at_its_ends` is a third reader of the same thing. The class is "where a face's edges end at a vertex", which has no home.
- **Q7, sure: `slipped_apart`'s ends do nothing** (`:29801`). `over` already certifies the zeros' spread past ε, so `held == Past` follows with or without them. The `held` test was redundant before, and now also costs a reading.
- **Q7, likely:** `[EdgeEnds::none(), EdgeEnds::none()]` is written out on 18 lines of `injective.rs`. `tied_parted` needed a lint allowance for eight arguments.
- **Q2, likely:** `EdgeEnds`' doc is a hand-kept list of its callers, the body and the row hold two more, and the three already differ (finding 5).
- **Q4, sure:** `beside_into_corner`'s proof still names only "the vertex's own offsets" as added to the depth, and not the ends.
- **Q3, likely:** the reader's row uses ends that no body has (finding 2).

Exercised: Q1 to Q5 and Q7. Q6 only for the tracker row, Q8 only around the arms.

## Not checked

- Spheres in the oracle, reflex corners in it, spline faces, and any body for finding 2 or 3.
- Sweep, fillet chains and shallow cuts, the 426 slow tests, and the body's counts, times and gate results.
- Far-out bodies beyond 3 units at 1.37e-12.
- The unexplained 0.96 ε refusal at 1.37e-12 that the body discloses.

Tracked files are restored and `target` is deleted.
