## For Ev

**Recommendation (likely): delete `sphere_pole_left`.** STEP import reads a pole's side through the point-in-face doors, the same doors tier 3 already uses. Props' closed form (`pole_side`) stays, as the sphere-face side reader that does not use the chart. It is decided at the band, with both of its poses re-posed. I now side with the other report on the one point where we differed.

**What moved me (sure).** I had said that tier 3 reads a pole's side through `locate`. On `origin/main` it does not. Tier 3 takes `place_on_boundary` from `locate` and then the face's door; the switch was PR 6307, which closed `the-sphere-door-has-no-two-leg-path…`. So `sphere_pole_left` serves STEP import's normalization alone (`normalize/singularity.rs` → `locate`).

DESIGN `[topology.tiers]` says "Whether a point lies in a face has one reading, the point-in-face doors'". Import's job is to make true the fact that tier 3 then checks: every chart singularity in a face's closure is a vertex. A producer that reads that fact with a different instrument from its checker can hand tier 3 a body it refuses. The open issue `import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave` (P2, cost M) already owes this move.

My earlier argument was that props and the pole reading should share one cusp premise. That survives, in a smaller form: the cusp switch goes either way. But it is answered at the level that matters. Import should not share props' reading at all. It should share tier 3's.

**Also checked and agreed (sure).** DESIGN `[topology.census]` reads two edges that share both their end vertices by the largest distance between them. A distance in band refuses; a definite one is legal however thin. So a lens narrower than the band is not a face a valid body holds. Its side is held by the band, and reading it loudly as unread is correct.

### The question underneath

**Two different questions had been answered by one instrument (likely).**

1. **Is this point in this face?** This is the point-in-face question. Import and tier 3 ask it, and DESIGN gives it one reading: the doors.
2. **Which side of its loops does a sphere face lie on?** Props asks this to measure the face and to cross-check its sense bit. DESIGN lets a reader that does not use the chart (Gauss–Bonnet) answer it, with the loop's own data and the face's singular vertices as its reference points.

`sphere_pole_left` was question 1 answered with question 2's machinery. It had looser premises (`Cusp::Rounding`, a plane test held against rounding, no on-loop test) so that it would agree with the doors on more inputs. The two rounding charges were the cost of that borrowing, not two decision rules waiting to be tuned. Once ownership is fixed, nothing is left to tune at import.

The closed form's own sites still need the band answer. Those are props' `pole_side` and `sphere_loop`, which both reports' shared ground covers.

### Final state

**Import** (`step-import` `normalize/singularity.rs`)
- It calls `place_on_boundary` (unchanged), then the face's point-in-face door over the specified loops.
- That door needs an entry that takes no keys, or the pass must run after a body exists. This is the issue's "Owed".
- A cone apex moves in the same change (`nappe`, `holds`).

**Removed from `geom_brep`**
- `sphere_pole_left`, `PoleLeft`, `Cusp`, `require_turn_read` and `plane_side` go, along with `locate`'s side arm and `Sides`.
- `walk_loop`, `holds` and `nappe` retire only if one more caller moves. Tier 3 still reads a spindle sheet's apex by `chart_singularity::holds`, which walks the loop, because "the sheet's door leaves a point on its axis unread" (`topo/src/validate.rs`, `sheet_unshown`). See the orchestrator section.

**Tier 3** is unchanged: doors for poles, props for check 6.

**Props**
- `sphere_loop` has one cusp premise, `props_sphere_loop_cusp`, decided at the band.
- I keep my earlier point that its lever should be the shorter arc's reach from the junction, per the README's rule for two directions out of one point, not the sphere's radius (likely).
- `pole_against_arc` decides the circulation on the pole's signed distance to the arc's carrier circle, along the sphere, at the band. It has three outcomes:
- **Definite:** its sign is the circulation.
- **Zero** (within ε of the circle, more than Kε from the arc): the circulation is left unread. The arc's sweep is then read from its start tangent and chord alone. That is sound because the image sweeps less than half a turn whenever the distance to the circle is at most 1/√2 of the distance to the arc (other report's derivation, measured over 99k arcs; ratio here ≤ 1/K; likely).
- **In band:** `Banded`.
- `pole_turning` keeps one caller.

**What three cases read:**

| Case | Import / tier 3 | Props |
|---|---|---|
| Lens narrower than the band | The door's nearest crossings tie inside the band, so `Side(Banded)`: loud, with `LOOP_SIDE`'s recourse. Tier 3's census also refuses the edge pair in band. (likely) | The cusp is in band, so `Escalated`. |
| Legal tangent junction (two edges leave a vertex tangent and part at second order) | The doors read it; no turn is read. (likely; not traced through the sphere door) | The cusp decides Zero and props refuses `props_sphere_loop_cusp` on a legal face. This is loud but is a gap in coverage. |
| Pole a band off an arc, between ε and Kε | `place_on_boundary` reads the distance in band, so `Boundary`: loud, with `ON_BOUNDARY`'s recourse. | — |
| Pole more than Kε off the arc, but within ε of the arc's carrier circle | The door decides. | Zero arm: no circulation needed, so it is read. |
| Pole within the band (ε to Kε) of the carrier circle | — | `Banded`. |

For the legal tangent junction in props: the turn there is ±π, and its sign is set by which way the arcs part. That sign could be read from that second-order separation, decided at the band. I am not sure that is worth building. It can stay a typed refusal until a body needs it.

**What this makes true**
- One reading of point-in-face. Import and tier 3 cannot disagree about a pole.
- No rounding charge at either site, deleted or re-posed.
- Props' circulation no longer defaults to +1 on its Zero arm. See the defect below; that change is needed whatever is decided about import.

**What it leaves possible.** The door may refuse a near-band pose that the closed form decided today. That refusal is loud, and it is the one tier 3 would give the imported body anyway.

**Reversal.** Restoring the deleted function means rebuilding it. The props re-posings are easy to reverse.

**What changes as a result.** The narrow rows of `thin_lens_far_from_poles`, and the closed-form counts in the `small_arc_stars…` fuzz tests, move to refusals. Those tests ask for readings that the census rules out.

**Text that changes.**
- The geom-brep README sentence on `locate` taking its side "from this lane's own stereographic turning (`sphere_pole_left`…)" is rewritten as a description of the code.
- The lens sentence and `Cusp::Rounding` came from an agent's fix pass (commit 96a64f2866), not from you.
- The one-reading sentence in `[topology.tiers]` came in an `[ev]` PR (commit c27480ff93, per the other report; I confirmed the text, not the PR).

**Confidence**
- Recommendation: likely.
- `sphere_pole_left` serves only import: sure.
- A sub-band lens should read as unread: likely. This is your call, since a test was written to demand the opposite.
- Props re-posing sound: likely.

## For the orchestrator

**Corrections to my round-1 report**
- Tier 3 does not call `locate`'s side reading. Only step-import does.
- My "unsure" about whether leaving the circulation unread in band costs anything is settled by the other report's half-turn bound for the Zero arm. The in-band arm still refuses.

**Checked on `origin/main`**
- The issue text and its "Owed" section.
- The step-import module doc, which already says it "is filed to follow" tier 3.
- `[topology.census]` wording.
- `[topology.tiers]`'s one-reading sentence (DESIGN, around the "surface boundary" paragraph).
- `pole_against_arc`: Zero → `circulation(arc, Sign::Zero)` falls through to +1 when the pole is not on the arc. The other report's suspected defect is real in shape. I did not reproduce its numeric case.

**Not checked**
- The door entry that takes no keys.
- Whether the sphere door reads a tangent junction.
- The other report's 99k-arc measurement.

I built nothing and made no worktree.

**Gap the other report missed (sure).** `walk_loop`, `holds` and `nappe` cannot all retire with the import move. `topo/src/validate.rs` (`sheet_unshown`) reads a spindle sheet's apex through `geom_brep::chart_singularity::holds` because the sheet door leaves an axis point unread. Either the sheet door learns its axis points, or the walk stays for that one caller. The walk's rounding charge (`chart_singularity.rs prod 1` in `bare-rounding-sites.tsv`) stays until then. This belongs as a ref on the importgate issue.

**Defect to file (P1-ish), against `props/curved.rs` `pole_against_arc` / `pole_side`.** `props_sphere_pole_plane` is decided on the pole's height in metres, which near a small circle is about the distance to the circle times ρ/R. On its Zero arm off the arc, the circulation defaults to +1. The symptom is likely a false sense-bit refusal for a notched small circle near a pole. Fix: the distance-to-circle pose above.

**Sequencing.** Deleting `Cusp::Rounding` is a strict step that can land now. Import would then refuse band-narrow lenses through the walk or `Straddle`. The pole-plane site in `sphere_pole_left` leaves with the function. If the import door entry is far off, the distance-to-circle pose can be the interim for both `pole_side` and `sphere_pole_left`.

**Possible further question, not for this PR (unsure).** Props' `pole_free_side` is, in substance, a point-in-face reading of a pole for each candidate side. DESIGN exempts readers that do not use the chart, so I leave it. If Ev ever tightens "one reading", it is the next candidate.
