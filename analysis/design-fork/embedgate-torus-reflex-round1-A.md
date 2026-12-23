# Designer report: a torus face's reflex corner

## Recommendation

**Read nothing at the torus's corner. Part the pair by the torus's own surface, on the plane face's side.** (likely; the cause is sure)

At a reflex corner, the other face is convex. A face lies on its own surface. So if the partner's part of the cell stays strictly on one side of the torus's surface off the shared edge, the two faces meet only on that edge, whatever the torus face's angle. `first_order` already has this separator: `Psi::Carrier`, one face's surface as ψ. It needs no presentation of the face whose surface it is.

Two things stop it here. Both are flaws in their own right:

1. **The question does not use a fact tier 3 already decided.** The carrier arm must know that ψ is zero along the partner's shared side. For a projected row it has no value to read (`Form::Row`, so `Curved::psi` is `None`), and it refuses at every depth. But the edge's certificate has already decided that the section curve lies within ε of *both* surfaces over its whole span (`LocusCertificate`, limb 2, `decided_miss`). `cell_region.rs`'s `EdgeErrors::of` already reads that fact for the distance walk.
   **Rule:** *a shared edge is on each of its two faces' surfaces, by tier 3's verdict.* The carrier arm takes the zero from there.
2. **The partner's convex corner is read alone only by luck of its chart.** A row stops at its vertex. The fold-back (`graph_read`) then reads the curve alone and stops the region at V, but only where the next edge's step across the columns is *exactly* 0.0 or decided back (`stays_behind`). Turn the bar, and a perpendicular edge's step is a rounding, so the corner becomes "one run" past V, which no carrier signs.
   **Rule:** *read a convex corner in a frame whose columns run along its other edge.* The edge then bounds the region by construction, at any angle below 180°.

`unsigned_by_row` rests on "the partner's carrier … signs no side a row bounds". That becomes false, so it is deleted for edges holding the fact.

## Corrections to the premise

- **"No reading takes that corner" is true, but it is not why the pair refuses.** The partner is presented. `first_order` types it stuck through `unsigned_by_row`, because the row has no value.
- **The angle is not "just past three quarters".** The next edge leaves onto the far side at any reflex angle. Bars I tried have torus corners from 232° to 343°, some between two section rows with no spiric.
- **The bar's corners**, recomputed from the surfaces: torus 270.19 with partner 89.58; 269.79 with 89.58; 269.91 with 90.20; 270.10 with 90.19 (each twice). The statement's 90.42 is the supplement of 89.58.

## Measured

Throwaway probe on main `64e4cd14c0`: f64, ε 1e-9, depth 40, 65,536 pairs, `clearance::embedded` on whole results. (1) is a switch that trusts the fact for any row. (2) is a stand-in: a step under 1e-13 counts as zero. Neither is the design's code.

| Tool through the donut (R 2, r 0.5) | torus corners | main | (1) | (1)+(2) |
|---|---|---|---|---|
| the statement's bar: D∖B, D∩B, B∖D | 269.8–270.2° | all refuse | all `Embedded` | – |
| five times wider bar: same three | 269–271° | all refuse | all `Embedded` | – |
| oblique bar, rolled 20°: D∖B, D∩B | 258–284° | refuse | refuse | `Embedded` |
| 60° wedge: D∖B, D∩B | 293–311° | D∖B refuses | D∖B refuses | `Embedded` |
| 20° wedge: D∖B, B∖D | 271–343° | D∖B refuses | – | `Embedded` |
| 130° wedge: D∖B, B∖D | 232–336° | D∖B refuses | – | `Embedded` |
| wedge whose end cap cuts the tube: D∖B, B∖D | 294–309° | D∖B refuses | D∖B refuses | `Embedded` |
| half-round rod (cylinder partner): D∖B, D∩B | not computed | D∖B refuses | – | `Embedded` |

- D∪B for the statement's bar is `Embedded` under (1); main not run. "–" means not run.
- With (1) alone, the rolled bar's refused cells show the torus `Structural` and the plane "curve run on past V": flaw 2.
- D∖B on the statement's bar takes 785 splits, against 1,191 and a refusal.

## Why no crossing pair passes

F is the torus face, S its surface, ψ the signed distance off S. G is the partner, E the shared edge, V its end, O is G's other edge at V.

1. G's part of the cell is inside its region P = {x ≥ 0, y ≥ g(x)}: x along E from V, y along O, g the graph of E. The part at x < 0 holds no boundary of G and touches G's outside at V, so it is outside G. This is the existing fold-back argument, and it needs O and E each decided to stay in x ≥ 0. A corner of 180° or more cannot be put in this form.
2. Every column of P starts on E **within E's own span**. There |ψ| is within tier 3's residuals.
3. ψ's rate along the columns has one decided sign over all of P (`sign_on`, unchanged). So ψ has that sign on all of P off E.
4. F lies on ψ = 0. A common point off E would be in P with ψ = 0, against 3.

The torus's corner never enters. Tier 3's turn at the edge is still checked (`held_to_turns`).

**Why the partner is always convex there.** The two surfaces cross at E, so their tangent planes at V share only E's line. If both corners were 180° or more, both faces would hold the ray that continues E past V, and would cross along it. So on a valid body whose faces cross at an angle, at most one of the two is reflex or straight.

**What it concedes.**
- *Beside E*: a strip whose depth is the shared edge's own error, two residuals each decided within ε: the partner's row off the curve, and the curve off S. Its width is that over the sine between the faces (0.89 and 0.87 here). The graph separator already concedes the same by membership.
- *At V*: O's start off E's end, within ε (`on_vertex`, existing).
- *Past V*: nothing. No row is read past its end, which keeps EMBEDCHART's decision of 2026-12-03.

**Neighbours that must keep refusing** (sampled in a script, not enclosed; all four corner types):

| Partner | What happens |
|---|---|
| the bar's side as it is, 1 and 5 mm cells | one sign, least sine 0.86 to 0.89 |
| crosses on E's continuation, 2 mm past V | ψ changes sign (about +7e-5 to −1e-4); its corner is over 180°, so it has no P |
| past V, tilted 5° off the continuation | the corner is again over 180°, so no P. My two sample points both read negative, so refusal rests on step 1, not on ψ's sign |
| convex at V, bends back out through the tube 4 mm on | ψ changes sign: the cell at V may certify, a cell holding the crossing cannot, and that one is split and read by distance |

I built no crossing *body*. That is the main gap; see the rows below.

## How far it reaches

- **The reflex face:** any surface with an implicit form (`implicit_of`: plane, cylinder, sphere, cone, torus), any chart, any angle over 180° up to a full turn, any next edge.
- **The partner:** any chart its convex corner is presented on. Measured: plane and cylinder. If O is curved, lean the column axis off O's tangent, as `leaned_axes` does.
- **Section curves:** every edge carrying a locus certificate, which is an `Intersection` of two analytic surfaces. Others keep today's reading.
- **Not reached: a reflex spline face.** It has no implicit form. It needs the alternative below, and no body asks for it.
- **Not reached: a partner that runs straight on at V.** The half-space poses S3 (plane `x = 1.8`), O1 and O2 of the same test still refuse D∖B under (1)+(2), as on main where it finished (S3, O2). At S3 and O2 the trace shows both faces' curves running on past V where the section crosses the donut's seam. That is a straight corner, a different contact. **So this repairs the bar's bodies, not all eight.** The 3° pose had not finished.

## Where it lives

- **Tier 3** keeps the fact. `Tier3Facts::on_plane` holds only *line* edges on *planes*; make it every certified edge on each of its faces' surfaces. A moved body derives it again, as `EdgeErrors::of` does. One source for both readers.
- **`injective.rs`**: `Curved::run_zero` takes the zero from the fact, for the shared edge only, never the run's next edge. The fold-back gets its frame. `unsigned_by_row` goes.
- Keep the value reading for closed forms, or use the fact for them too: I lean to the fact everywhere (likely).

## Ratified text

**None changes.** DESIGN `[topology.tiers]`: the question "decides nothing tier 3 decided, and reads those facts from the verdict". This applies it. One descriptive addition to `crates/topo/README.md`, "The embedding question", which can land with the code:

> An edge's class, a tied vertex, a pole, **and that an edge lies on both its faces' surfaces**: the question reads them from the verdict.

I see no `[ev]` question unless the designers disagree.

## Alternatives

- **B. Cut the torus face by a ray into it, in two convex pieces**, as `present_plane` cuts a plane's reflex corner. Piece one: E up to the ray, zero on E, no continuation needed. Piece two: the ray to O, zero at V, parted by a plane through V. Coherent, and it works at any reflex angle, since each half is under 180°. It loses because it adds a presentation, a cover argument and a second separator to prove what the surface already shows, and piece one *still* needs a separator along E (flaw 1, or the graph past its end). It is the right answer for a reflex spline face, if one ever appears.
- **C. Extend `present_notch`.** It needs E continued past V. A projected row has no such form, and inventing one was rejected on 2026-12-03.
- **D. Evaluate ψ along the row.** This decides again, per cell, what the certificate holds, and an enclosure of a projected row may not decide at ε. (I did not measure that.)
- **E. Leave it.** Valid bodies refuse. Not coherent once the gate asks.

A is reversible: it adds a fact and deletes a special case.

## Confidence

- Cause, and that (1) clears the statement's bar: sure (measured).
- Soundness: likely. The argument is the carrier arm's own with one premise moved to tier 3. Have a reviewer attack the two-residual strip: `corner_on_its_anchor` *sums* two residuals and decides them once, while the graph separator holds them apart. I follow the graph.
- (2) as a frame along O: likely. Only its stand-in was run.
- `Interval`, `Sym`, other ε: not measured.

## For the orchestrator

- **Rows to require:** the bodies above; a crossing fixture for each neighbour in the table; a row whose edge has no certificate must stay unsigned; a mutant that lets the fact cover the run's next edge must go red.
- **Re-measure** `a-torus-face-cut-by-a-planes-spline-section-is-presented-in-no-deep-cell` (the random rods): same pair kind, likely the same cause, not run.
- **May become unneeded** (unsure): `present_notch`, whose partner is always a plane. Measure after this lands.
- `embedgate/gate` has the same `run_zero`, `stays_behind` and `unsigned_by_row`, so the finding holds there. I measured main only.
- The gate branch's README has no "The embedding question" section yet; its text is in that branch's DESIGN.md.
- **Independence:** I fetched only main and `embedgate/gate`, and saw no other designer's work, open PR, `work/embedgate/log.md` or `analysis/design-fork/*` branch.
