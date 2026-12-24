# Review of PR 10408 (canal/band-contact), lane this-lane

Head `fb7a187534754e8270f5fa92a6a7baa32ad45b62`, diff `27b7d71c..fb7a1875`, 27 files, +2408 −33.

## Verdict: APPROVE-WITH-FIXES

I found no wrong body and no wrong class on anything that a body can reach. The read and the certificate held against every program I wrote. What needs settling:
- the restatement path in `attach.rs`: one deviation from ratified C7, and one arm that no test reaches (F1, F3);
- the `rekeyed` hunk, which is right but cures none of the unions I could build (F2);
- five small arms that no fast test notices losing (F4);
- one tangency known by description that is refused where the page says it reads under-determined (F5).

Probes and planted faults (each selected by a `REV_FAULT` environment variable) are in `/home/user/scratch-this-lane/probes.patch`. Nothing was pushed or posted.

## Findings

I rank nothing MAJOR.

**F1. MINOR. A band that cannot be certified again keeps its old description, where C7 says refuse.** `crates/topo/src/attach.rs:297-370` (`restate_bands_onto`). BY INSPECTION.
- When `certify_by` fails, the loop does `continue`. The band goes on naming the retired surface, and the edge is then measured.
- A chamfer measures as a crease, so the union passes with a stale description. A fillet refuses later, for another reason.
- C7 (`crates/geom-brep/README.md` ~618): the operation "restates the description and certifies the fit again, or refuses".
- The PR body describes the behaviour, but does not call it a deviation.
- Same class, DEMONSTRATED in `replace_face` (~3465). Moving a support inward by 0.05 drops the band row (`foot None`), and a true ball edge then reads `Crease{Convex, 0.312}`. That is honest, because the band is no longer tangent there, but it is neither "restates" nor "refuses".

**F2. MINOR. The `rekeyed` change is correct and cures none of the glues I built; the refusal beside it remains.** `attach.rs:2119`. DEMONSTRATED.
- I glued a D swept along an L (its joints are `SharedRow`s) flush to more of its plane wall, at either end, and to more of its round wall. All of these ran in both operand orders.
- With the swept body first, all pass. With the block first, all four unions refuse: "the shared row's image on surface … is not the edge: … map-residual check. There is no way through: this is a kernel defect; report it".
- The four refusals are word for word the same with the hunk planted back to its old form, so this PR neither causes nor cures them.
- The cause is that a shared row's image is stated in the retired record's chart, and nothing restates it in the kept one. `carried_spec` (~1250) drops a stale image for `Chart` descriptions only. `rekeyed` copies the images too.
- A plane kept record never reaches `rekeyed` for its shared row (traced). A curved one does.
- I grepped `work/` for this case and saw no row for it. It deserves one.

**F3. MINOR. The arm that flips the ball's side when the charts disagree is untested, and I could not reach it.** `attach.rs:357`. DEMONSTRATED unreached.
- I planted "never flip". Every fast row stayed green. So did two glues built to reach it: one operand mirrored, and one whose wall was made by a cut. The kernel re-frames planes outward, so the charts agreed each time.
- If the arm is live, nothing shows that it is right.

**F4. MINOR. Arms whose loss no fast row notices.** DEMONSTRATED by planting. I ran the 11 geom-brep rows and the 5 fast sweep rows, not the two slow ones.

| Fault planted | Fast rows | My cheap glue probe |
|---|---|---|
| `boolean/ops.rs:3979` describe skip removed | green | **goes from passing to refused** |
| `boolean/edge_join.rs:767` arm removed | green | passes |
| `pcurves/mint.rs:1354` arm removed | green | passes |
| `loop_joints.rs:371` arm removed (PR admits it) | green | not run |
| pair check in `topo/src/edge_wedge.rs:110` removed | green | not run |
| `geom-brep/src/edge_wedge.rs:587` `description` branch removed | green | passes |
| `certify.rs:7101` support read removed | green | not run |

- The describe skip carries every fillet union, and only a slow row can cover it.
- With the support read removed, my wrong-row probe still refuses everything it should. That read guards nothing I could construct.

**F5. MINOR. A known tangency is refused when only the bound on its bend is in band.** `described_contact.rs:124-171`, `:225`. DEMONSTRATED, narrow.
- For a ball in a tube with arm 1 and r = 1, the aligned edge reads `InBand(Bend, TubeMargin)` at ρ − r = −1e-8, 3e-9, 5e-9 and 1e-8. It reads a seam at |ρ − r| ≤ 1e-9, and `Determinate` from 3e-8.
- The class is certain there, and only the bend is not. The doc comment says a bound that does not decide gives `UnderDetermined`. Its own `# Errors` section says otherwise.

**F6. NOTE. `splitting/rules.rs:609`** drops `Mixed` into the arm that measures the fit at a point, which its own comment says must not be done for a described edge. BY INSPECTION; I found no body that gets there.

**F7. NOTE. "The fit answers whatever its error" rests on something the text does not name.** `described_contact.rs:109` and the PR body. DEMONSTRATED.
- I built a fit that the blend certificate accepts (hull 2.2e-10 to 6.6e-10) whose foot rows run locally backward. The stations read `Mixed{aligned 1, opposed 2}` for a true ball tangency.
- The edge certificate refuses that carrier through its speed bound, so no body carries it. The guarantee is the edge certificate's and the normal rung's, not the fit's.

**F8. NOTE. Refusal wording.** A bad band row refuses as "the shared row's image…". With the describe skip removed, a fillet's refusal reads "margin is invalid (NaN or a refused enclosure)", which would mislead whoever hits F1.

**F9. NOTE, base branch.** The kernel's fit refuses a ball between cylinders of 10 and 9.99 mm at every length I tried, with an internal-looking "weight 16 is negative" spline error. That belongs to canal/band-fit.

## The claims

1. **Read, never measured: HOLDS.**
   - Other side, neighbouring band and re-used slot key all read as not described. A replaced support and equal-value supports are covered by the author's rows, and "always read" turns 4 geom-brep rows red.
   - The one that holds and is still measured: `-0.0` against `0.0` in an origin, and the same surface in another frame. Both are safe, and I found no operation that produces the `-0.0` case.
2. **Tangent and bend: HOLDS**, apart from F5. 40 combinations matched an independent sliver-material oracle: plane, tube and sphere supports, ball inside and outside, both senses. No cusp or knife edge read as a seam.
3. **Stations: HOLDS in practice.**
   - For kernel fits of length 1e-4 down to 3e-9, the ball is right to 3e-8 and gives a typed in-band refusal at or below 1e-8. The chamfer is right to 1e-8 with no false refutation; at 3e-9 it refuses in band.
   - See F7 for what this rests on.
4. **Certificate: HOLDS.** Past the end, before the start, other row, wrong way, slid along itself, and wrong support were all refused for both forms.
5. **Operations: HOLDS where they run.** Same side, length and witness after each.
   - *Union:* both orders. The foot is restated on the kept plane.
   - *Subtract and intersect:* clear of the band and across a support both pass. A cut across the band itself refuses, typed ("approximated spline face may meet…").
   - *Offset* (not run by the author): a face away from the band keeps both rows. A cap moved in keeps both. A support moved in drops one (F1). Moves outward refuse, typed.
   - *Shell and offset of the band:* refuse, typed ("already a fitted offset").
   - *Move, mirror, split:* covered by the author's rows, which go red under "never read".
6. **Consumers:** my own search found none missed beyond those the PR lists. Vertex-sector readers still read the fitted normals at a band's corners. The PR does not say so, and I found no wrong answer from it.
7. **Shared row:** the change is right and matches `remapped`'s contract. The old code could give a wall the other wall's image when the kept key sorts differently. BY INSPECTION that ends in a refusal, not a wrong body. I could not build a union whose result the hunk changes (F2), and it has no test.
8. **Tests:** "always read" and "never read" each turn rows red, as do faults in slit against cusp, the bend, the chamfer span rule and the lapsed crease. The gaps are F3 and F4.
   - The slow rows took 126 s and 245 s here and are the only cover for the glue.
   - A kernel band between two *planes* of the block shows the same restatement. The ball takes 16–26 s per operand order and the chamfer 3–4 s, on a loaded machine. That could replace much of their cost.

## Deviations from the spec

- F1 (kept or dropped instead of "restates … or refuses"): behaviour reported for the glue, not called a deviation.
- "Lies on the surface" is narrowed to "the same stored numbers". The README states it, but only the dual and symbolic scalars are marked *Not yet*. The same plane in another frame is not marked.

## Style

**Idiom and structure: 3/5.** One reader, `DescribedContact`, serves every class query, which is right. The pieces around it are doubled.
- **S1 (matters most), `sure`.** `described_contact.rs:96`. "Is this the same surface" now has three mechanisms: `Surface::shares_content_by`, `surface_same_values` in `geom/src/surfaces/approx.rs`, and the new `one_content`. They compare a spline payload by address, by value, and by fit. A reader cannot tell which applies without opening all three.
- **S2 (matters), `sure`.** `topo/src/geometry.rs:352` and `attach.rs:342-362`. Two separate pieces of code restate a blend's supports and recertify. Only one goes through `with_supports_restated`.
- **S3, `likely`.** `described_contact.rs:184-225` and `least_over_spans`. The cone arithmetic and the torus, spindle and spline cases serve supports that the fit certifier refuses. It takes only planes, cylinders and spheres. No test covers a cone or a torus.
- **S4, `sure`.** `boolean/ops.rs:3979` and `splitting/finish.rs:2690`. Callers ask `is_described`, then read the wedge again with `else unreachable!`. The finish arm repeats the error mapping of the arm below it.
- **S5, `sure`.** `edge_wedge.rs:813-822`. `fold` takes `side` and `in_band`, and silently ignores both for a described edge. A caller that passes a policy there gets no sign that it was dropped.
- **S6, `sure`.** `attach.rs:309`. Every glue token walks every edge of the body, even with no band in it.
- **S7, `sure`.** `BandRow` already names a type alias in `crates/sweep/src/blend/open/planar.rs:1050`.
- Public signatures: `classify_neighborhood`'s bound moved from `ScalarLanes` to `AtRestPolicy`. The internal call needs it. I found only test callers outside `splitting`.

**Test quality: 3/5.** The geom-brep rows are sharp: 7 of the 8 faults I planted that change a class or the lapsed check turn a named row red. The exception is `restate_side` (F3). The sweep rows miss the arms in F4, and the glue's only cover is slow.

**Doc and comment honesty: 4/5.** The README text is short, true and links its tracker row, and the PR body lists most of what was not run. Points off for F5's contradicting comments, F7's unstated premise, and F6's comment against its own code.

Of the style lane's questions, only Q6 (not-yet items linked to a row) is recorded in the notes I kept. I cannot list the others reliably.

## What using the change showed about its scope

No operation makes such an edge yet, as the PR says; every body here is assembled by a test. On those bodies, moves, mirrors, splits, clear cuts and unions work. Shell, and any cut across the band, refuse for reasons outside this PR.

## Not checked

- The two slow rows under planted faults, other ε, the interval scalar, clippy, full suites.
- Whether F3's arm can be reached with cylinder or sphere supports.
- A union in which the `rekeyed` hunk changes the result.
- F1's failed recertification was not provoked by a program.

## Gate runs looked up

At `fb7a1875`: 21 check runs, and all those I listed are "skipped", because the PR is a draft. The workflow's "success" therefore means that no hosted test, lint or clippy ran. The PR body discloses this. It also says clippy ran only on `6f37594`, with seven base warnings that the gate makes errors.

## Housekeeping

- Isolation: I saw another lane's directory names (`this-lane`) in a listing and opened nothing. The PR had no comments when I started, and I have not looked since.
- `/home/user/cad` is untouched. My clone, `/root/.local/share/cad-work/this-lane/cad`, still holds the probes and planted faults, so do not build from it.
- One of my builds was killed for memory on the shared machine. I ran it again and it passed.
- Worth remembering (from my runs): a `sweep` test build can wait 20–40 minutes for the build slot. Putting many faults behind one environment variable in a single build saved most of that.

