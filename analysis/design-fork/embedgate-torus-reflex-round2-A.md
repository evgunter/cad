# Designer A, reconciliation round one

**Two corrections to my first report.**
- "Not reached: a partner that runs straight on" was wrong. The report's rule 2 was only run as a stand-in, a rounding tolerance. I have now built the real frame (columns along the next edge) in a probe, and it reads S3, O1 and O2.
- "Every edge's certificate decides it over the whole span" was too broad: answer 5.

## 1. Position

**Held, and wider.** What moved me is a measurement. At S3 the plane's corner is straight, but the *torus's* is convex, about 154°. So the roles swap: present the torus, separate by the plane's surface. One rule covers both:

> Where two faces cross at an angle, at most one holds the ray continuing their shared edge past its end. Present the other, whose corner is under a straight angle, in a frame whose columns run along its next edge. Separate by the first face's surface.

Probe, same settings as before (main, f64, ε 1e-9), D∖B unless named:

| Body | fact + real frame |
|---|---|
| statement's bar; rolled; 20°, 60°, 130° wedges; end cap; half-round rod; wide bar D∩B | all `Embedded` |
| S3: D∖B, D∩B, D∪B | all `Embedded` |
| O2: D∖B, D∩B, B∖D | all `Embedded` |
| O1 | `Embedded` |
| 3° off axis-normal | **refuses**, torus/plane, 729 cell pairs discharged; not traced |

The probe trusts the fact for any row and does not check a curve's copies a turn on. It is evidence that the reading reaches, not a sound build.

## 2. Against B, and for B

**Best case against B.**
- It reads the face that needs no reading. Three pieces, a cover argument, and one separator per piece pair prove what the torus's surface shows alone.
- It needs *both* faces presented, so it inherits the partner's corner. B flags this itself at the obtuse corners.
- As scoped, it does not reach S3 or O2: neither corner there is reflex.
- B's reasons against its alternative D are that the partner may have no implicit surface, or its corner may be a run. The surface needed is the *reflex* face's, not the partner's. The frame removes the run.

**B's strongest point.** It needs no implicit surface and no fact from tier 3. The body where only B's could work is **a reflex face on a spline surface**, whatever the partner. It has no closed form to separate by, and the partner's surface cannot sign it unread. I know of no such body refusing today, and B's quadrants would still have to be argued on a spline chart.

I looked for a second case, an analytic reflex face where mine fails, and found none at first order: the ray argument always leaves one convex face. Tangent faces are second order's, for both of us.

So: build mine; keep B's sector rule as the recorded answer for a reflex spline face, built when a body asks.

## 3. Flaw 2

**A unit of its own, and I would land it first.** D∖B with each part alone:

| | main | fact alone | frame alone | both |
|---|---|---|---|---|
| S3 | refuses | not run | `Embedded` | `Embedded` |
| statement's bar | refuses | `Embedded` | not run | `Embedded` |
| rolled bar, 60° wedge | refuse | refuse | refuse | `Embedded` |

B probably needs it too (likely, not run): B's strip needs the partner presented without a run past V, and a rounding on a turned bar makes that run. The real unit must also hold apart the curve's copies by whole turns, and lean the frame off a curved next edge.

## 4. The concession, as one sentence

> *Beside a shared edge whose zero is tier 3's fact, two faces may meet unread only within a strip along the edge, no deeper off the separating surface than the presented face's image of the edge lies off the edge's curve plus that curve off the surface, each decided within ε on its own and not summed, and no wider than that depth over the least sine at which the presented face leaves the surface.*

So the depth can reach two residuals. The graph separator's total is the same: each face's image off the curve. If the README's "held within ε separately" is meant to bound the *sum*, both break it, and that is a question about the README, not about this reading. The surface residual also understates distance slightly inside a tube; `distance_within` gives the metres.

## 5. Where the fact is decided

Read off `geom-brep/src/certify.rs`, not run.

| Edge | On both surfaces between samples? |
|---|---|
| `Intersection`, two analytic surfaces | **Yes**: `analytic_limbs`, limb 2; kept as `LocusCertificate` |
| `Intersection`, analytic × spline | **Yes**: the lane's limbs (`hull_sup`); no certificate object kept |
| `Intersection` named by a shared row | **Yes**: `PcurveCache::certify` on each wall |
| `TangentIntersection` | **Yes**: `tangent_witness_limb` on each. Not first order, so not this arm's |
| `OnPair`, plane × spline | **Yes**, but an approximated wall is metered against its fit |
| `OnPair`, two analytic surfaces | **I found samples only** |
| `Chart` | **Its own chart's surface only**, and samples only where the image is derived |

The page's C2 says limbs 1 and 2 are owed by *every* carrier, so the `OnPair` row looks like a gap between page and code. Someone should confirm it and file it.

**So the rule must be:** tier 3 keeps the fact per *edge and face*, only where a reading over the whole span decided it. For the last two rows it takes that reading itself (`geom_brep::edge_operand`, which `EdgeErrors::derived` already calls). No fact, no signature.

- **Imported:** `step-import` ends in `topo::finish`, so tier 3's check 2 certifies the edge again. Same table; nothing is trusted from the file.
- **Moved or mirrored:** two precedents disagree. `Tier3Facts::moved` carries facts by key; `EdgeErrors::of` derives again, because the certificate's support no longer matches and the move rounds. I would derive again: it covers the rounding.
- **Restated:** `LocusCertificate::reads` compares carrier, interval, surfaces and band. The same support is read, any other derived again. An edge restated as `OnPair` or `Chart` falls to that row of the table.

**Still open on mine:** no crossing body built, nothing at `Interval`, and the 3° pose untraced.
