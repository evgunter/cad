# Review of PR 8994 at frozen head `d9d5a7e59f`: full review

**Verdict: NOT-MERGEABLE-AS-IS.** One MAJOR: the carve drops an unrelated contact record from a finished body, silently and depending on request order. Everything else I probed either builds to the closed form or refuses typed.

Probe branch: `band/line-contact-review-8a7b66` (commit `7b96c979d7`, off the frozen head), file `crates/sweep/tests/review_line_contact_probes.rs`. `p15` is red at head; the other rows print what the door did.

Isolation: no other lane's branch, PR comments, `work/band/log.md`, `docs/*-LOG.md` or `analysis/` was read. No accidental glimpse.

## MAJOR

**M1. A contact fillet consumes another contact's record on a shared plane support.** Sure. DEMONSTRATED (`p15_a_contact_fillet_keeps_the_other_touch_on_its_support`, red).
- Where: `crates/sweep/src/blend/open/contact.rs:836` and `:857` (`fates`), `:923` (`rest_of`).
- Cause: the two trimlines cut a plane support into two rest faces, one each side of the band. `rest_of` returns the first one it finds, and the fate is `Divided { pieces: vec![held] }`. The carry then sees a touch on the unnamed piece as landing on no piece, and consumes it.
- Scenario: a plate over x ∈ [−2, 6] with unit rods resting at x = 0 and x = 4, fillet one contact at r = 0.2.
  - Naming the rod at 0: 6 records → 3, and the other rod's `FaceFace` line record survives.
  - Naming the rod at 4: 6 records → 2. The other rod's line record is gone, though it is still its own solid resting on the plate, and its two end records remain.
- Consequence: the result passes every finish gate. The remaining contact can no longer be requested (`Unrecorded`), and the lineage misstates the plate top to every other reader of `contact_fates`.
- This breaks claim 2 ("the contact record is consumed through the lineage") and the parent rule's "no other touch is consumed".
- The PR's own pins cannot see it; see S1.

## MINOR

**m1. `ContactCapRing` puts an area through the metres door, and reads a vertex polygon rather than the loop.** Sure. DEMONSTRATED (`p20`).
- Where: `open/contact.rs:583` (`Margin::of(loop_turn(..))`), `:612`.
- `Margin::of`'s contract excludes quantities whose metres-ness needs a root or lever; the decision's own description says "square meters". Claim 4's "it is levered" is false.
- Scenario: the bridged-tubes pin scaled down, ball at 0.05 × the tube radius. The plain kiss builds at every scale tried.
  - 1 m, 1 cm, 1 mm tubes: builds.
  - 0.3 mm tubes: `Escalated` at `fillet3_contact_cap_ring`, margin −6.4e-9.
  - 0.1 mm tubes: `BodyNotIntact` ("two faces turn one each way"), a kernel-defect class refusal on a sound body.
- It does escalate rather than guess, so it is not unsound in band; it is mis-dimensioned.
- BY-INSPECTION: `loop_turn` is the polygon through the loop's vertices, so a loop of two arcs reads exactly 0. At `:589`, `source_turn == Zero` with one face Zero and the other definite picks a cap, not a refusal.

**m2. Whether a contact builds depends on where the circle's chart is split.** Sure. DEMONSTRATED (`p03`, `p11`).
- Where: `open/contact.rs:378-397`. Step 2 looks for the foot only on rims of the one support face, so a seam of the same surface under the band refuses `UnsupportedGeometry` "its trimline runs into another face".
- Scenarios:
  - Kissing tubes, r = 0.05, tube a's seam at 0.2 rad: refused. Seam at 0.35 rad: builds.
  - Seam at 60°, r = 2: refused.
  - Rod of radius ½ in a unit bore, r = 0.2 or 0.4: builds with seams on the line, refuses with seams at π/2. The rod's foot sits at 98° there, so with two half-turn arcs only the seam-on-line chart builds.
- The rule calls the seam's place "an accident of where a circle's chart is split". The refusal is typed, but it is undisclosed, mis-worded, and no `work/` row covers it.

**m3. Two contacts that share a piece refuse in one request, with defect-class errors.** Sure. DEMONSTRATED (`p06`, `p07`, `p13`).
- Where: `crates/sweep/src/blend/surgery.rs:587-595` plans every contact off the source; `:900-917` carves them in turn on a body the earlier carve already changed.
- Scenarios, all of which build one contact at a time with the right ΔV:
  - Three tubes in a row, both contacts: `UnsupportedGeometry` (foot on no rim).
  - Three mutually kissing tubes, two or three contacts: the same.
  - Two rods on one plate, both: `BodyNotIntact` "strips and slivers merge into one annulus" in one order, foot-on-no-rim in the other.
- I found no silently wrong build here, but the refusal is by luck of the stale plan, not by a check. Undisclosed and unfiled.

**m4. Three unscheduled narrowings (Q6).** Sure. BY-INSPECTION of `work/band/`.
- m2 and m3 have no row.
- "A feature wholly inside a contact's band refuses" is disclosed in the body and has no row either.
- The filed row covers only Transverse, Caps, Line and Ends.

## NOTE

**n1. A kiss with one seam on the line and one off holds no line record at all.** Sure. DEMONSTRATED (`p14`). `topo::union` of tube a (seam at 0) and tube b (seam at π/2) records two `VertexEdge` rows and no `EdgeFace` row, in either operand order. That is topo's code, not this diff's, but the user has no contact to name for that kiss. It wants an issue row.

**n2. `touch_line` does not check what its refusal text promises.** Likely. BY-INSPECTION. `contact.rs:160-184` takes any two cylinders without checking parallel axes, and any cylinder–plane pair without checking the axis lies along the plane. `end_point` (`:270`, `:277`) divides by `dir·n` and `1 − b²` undecided. I could not build a fixture that reaches these; later stages (`Ends`, `SpineUnsupported`) probably catch them.

**n3. Defect conditions reported as the user's geometry.** Likely. BY-INSPECTION. `contact.rs:122` maps an `edge_sides` failure to `ContactUnbuilt::Line`; `:327-341` maps a missing half-edge to `Ends`.

## Claims

1. **Lowering: holds.** Supports, direction and ends are right on every fixture that builds, with ΔV to ~1e-10. No public door takes a verdict, so no caller can ask for one side (`blend_surgery` is `pub(super)`).
2. **Topology: holds, except M1.**
   - Seam at 0, π/2 and 1 rad give the same census (`p12`).
   - The solid count comes from the finish: three tubes go 3 → 2 → 1 in sequence, and the third step is a self-contact with an arc-sided cap.
   - ΔV = 2 × horn for the kissing tubes at r from 0.05 to 50.
3. **Refusals: hold.** No identity and no wrong build found. Typed refusals seen: `Repeated`, `Unrecorded`, `NotALine`, `Transverse` (rod on a plate's edge), `Ends` (eight unequal-height forms), `NoRoom` at r = ½ exactly, `ChamferArmUnsupported` at the kiss, `FaceClearance` (bridged tubes past r ≈ 0.1547, a narrow plate, a notched plate).
4. **Decisions: partly.** The new files spell no bracket read and no raw comparison on `T`. `ContactCapRing` is m1. The generic `straight_reach` is unchanged for edges (the `edge_key()` test short-circuits to the old path).
5. **Types: hold.** The remaining `unreachable!`s (`contact.rs:106`, `:325`; `open/contact.rs` plan arrays) are structurally unreachable.
6. **Edges unchanged: holds as far as run.** 246 existing tests pass; the test diffs are mechanical re-spellings plus the four guards the body names.

**The ruling** (one link per crescent) looks right to me. Likely: an internal crescent index is the smallest shape, and nothing public carries it into a request. `BlendSite::Link.crescent` and `ContactSite.crescent` are public, but only on the refusal and verdict side.

## Style

Questions exercised: Q1 (prose grep and helper grep over the diff), Q2, Q3, Q4, Q5, Q6, Q7, Q8 (`open/contact.rs` and `contact.rs` read end to end). Q2's `git blame` step was not run.

- **S1 (Q3). The consumption pin is monotone the wrong way.** Sure. `crates/sweep/tests/a_blend_names_a_line_contact_as_its_site.rs:153-164`: `consumed` asserts the record is gone and `after.len() < before.len()`. Over-consumption makes it easier to pass. No pin holds a touch that must survive; M1 is what that let through. Class: any "record consumed" row elsewhere in sweep's tests.
- **S2 (Q1). Local copies of existing helpers.** Sure. `open/contact.rs:253` `faces_of` has the same signature as `trihedron.rs:94`; `:242` `loop_of` beside `surgery.rs:6172` `loop_of_half`. Undisclosed in prose.
- **S3 (Q7). Whole-body scans inside loops.** Likely. `open/contact.rs:209` `half_edges_of` walks every half-edge of the body per call. It is called per face in the annulus build (`:530`) and per iteration in steps 5 and 6. That is at least faces × half-edges per contact.
- **S4 (Q1). Three carriers of (meet, crescent).** Likely. `LinkAt`, `BlendSite::Link` and `ContactSite`, plus `Meet::entity()` beside `Meet::cited()`.
- **S5 (Q5). A contact refusal names a face.** Sure. `Meet::entity()` returns "the contact's lesser cell", so refusals read `UnsupportedGeometry { at: Face(..) }` or `FaceClearance { at: Face(..) }`. The reader cannot tell the site is a contact, or which.
- **S6 (Q5). Stale names and docs.**
  - Sure: the test's `line_contact` doc cites an `at` parameter it does not take (test file `:67-69`).
  - Sure: `pncad-py/src/tags.rs:1608` keeps `Repeated` on the tag `repeated_edge`, which now also fires for a contact.
  - Likely: `ContactUnbuilt::Caps` says "square to the line", but `contact_ends` checks only one stored plane; squareness is decided later.
- **S7 (Q7). An `Option` standing in for the site's kind.** Unsure. `LinkSite::edge_key() -> Option` is read as "is this a contact" in `reach.rs` (`:1439`, `:1479`), inside the function the type parameter was meant to keep kind-free.
- **S8 (Q2). The orientation argument is longer than the code it defends.** Unsure. `ContactPlan::plan`'s doc derives the arc turn for three cases in prose and nothing checks it. The rod-in-bore case had no building pin until `p03`, which agrees with it.
- **S9 (Q6). "The same result either way" is pinned by ΔV and solid count only.** Likely. The two seam forms are never compared to each other. `p12` does that by census and they agree.

## Probes and tests run

- `review_line_contact_probes` p00–p20: an oracle check, then unequal radii, rod in bore, bridged tubes (both seam forms, four radii), three tubes (one, two, three contacts, and in sequence), two rods on a plate, narrow plate, mixed edge-and-contact requests, unequal heights, seam under the band, form agreement, rows of three, notched plate, far-edge mix, big balls, scaled cap ring.
- Existing suites, 246 pass, 0 fail (plus `p19` in the same run): `a_blend_names`, `a_knife_edge`, `blend_band_reach`, `review_fillet_t_r1`, `a_blend_reads_the_wedge`, `recourse_roster`, `blend_recourse`, `m5_pr12`, `verbs_rim`, `closed_chain`, `band_planar`.

## Not checked

- No mutants were run.
- `Interval` and `Sym` lanes: every probe is `f64`.
- The full `sweep::all` binary, clippy, the lint gate, `bounds-allowlist.sh`, the pncad-py census and the demos. The body's CI claim is taken as stated.
- `topo`'s `carried_through_removing` internals.
- A self-touching cap built from one profile (only union-built ones), and a rim that is one closed edge (see `reaches_line`'s two-feet test).
- The transverse and oblique-cap refusals beyond the one `Transverse` row.
