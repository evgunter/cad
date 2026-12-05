# Design question: a lever read from below at a fixed resolution

You are a designer. Read `docs/prompts/designer.md` IN FULL before
anything else; it binds you, and it says what your report is. This file
states the problem. The options are yours to find.

## Terms

- ε is the tolerance (1e-9 m at the default); *the band* is ε to K·ε
  (K = 10). A reading in the band is refused as ambiguous.
- *The embedding question* (`topo::clearance::embedded`) asks whether a
  finished body's surface meets itself. Beside a cell two faces share,
  it cannot ask for distance (the faces meet there); it reads how they
  part: an angle, *levered* at a length, and the pair is certified where
  length × sine is past the band (`[topology.tiers]` in
  `docs/DESIGN.md`; `injective::parts`, `extent_of` in
  `crates/topo/src/injective.rs`).
- *The run*: the clause's lever is "how far the narrower face runs" out
  from the shared cell "to where it first ends". Tier 3 keeps a run per
  face and edge (`Tier3Facts`, `crates/topo/src/rest_facts.rs`;
  `geom-brep/src/extent.rs`) and the question reads it.
- *Far run / near run*: main keeps the far run (how far the face's
  boundary reaches from the edge at its farthest). An in-flight unit
  replaces it with the *near run*: a bound FROM BELOW on the distance
  from the shared edge to the nearest part of the face's boundary that
  does not meet that edge (a *stranger*). The far run over-reads: where
  the face ends sooner than its farthest point, the lever is longer than
  the face, and the product can pass the band for a pair that has not
  parted by it.

## What exists

- Main: the far run. `origin/main`.
- The unit: branch `origin/embed/near-run`, head `c96eff0be2` (main
  `2247d94daf` merged in). Its row:
  `work/embed/the-embedding-question-levers-beside-a-shared-cell-at-how-far-the-narrower-face-runs.md`.
  The reader is `geom_brep::Strangers::near_from_edge`
  (`crates/geom-brep/src/extent.rs` on that branch), generic over
  `T: SpanLocate` (a `Real`, so comparison-free: DESIGN's "`Real` trait
  surface" clause). It reads a line and a circle in closed form and
  every other curve as a fixed number of pieces, each piece its chord
  fattened by its bulge (`Chord::curved`): 64 pieces to a spline
  (`SPLINE_HALVINGS`), 32 to an ellipse or a spiric oval.
- The row that names the defect, on that branch:
  `work/embed/a-curved-edge-that-is-no-circle-is-read-through-its-pieces-bulge-so-a-strip-narrower-than-it-has-no-near-run.md`.

## What was measured

All at ε 1e-9, the gate's cargo profile (opt-level 1), each row alone.

1. **A count carries a verdict.** The tour's spring (a coil whose faces
   are strips 0.05 wide between two spline edges): at 32 pieces to a
   spline, 8 face-edge slots read a near run of exactly zero, and the
   body goes from `Embedded` to `Refused Budget { Pairs 65536 }`; at 64
   the slots read 0.0032 to 0.028 and it is `Embedded`. The count was
   set to 64 and a tour row guards it. How narrow a strip reads zero at
   64 is not measured.
2. **On the head merged with main, bodies main certifies refuse**, each
   `Uncertified { Departure }` at a pair levered at a run of exactly
   zero (with a lever of zero no cell parts, so the walk runs to its
   budget: 347 s for 5 s):
   - a hole a millimetre from a fillet strip: a trim circle 1e-3 from a
     shared line. The zero was a projection that read no distance off
     the middle of a long segment; a closed form (the clamped foot of
     the perpendicular) reads 1.000e-3 and the body holds. Not a
     resolution effect.
   - a band across a rod's seam: a strip about 1e-3 wide between two
     ellipse arcs; pieces' bulges 6.7e-4 to 7.3e-4 against sampled
     distances of 5.7e-4. The spring's shape with conics.
   - a rounded cylinder cut clear of its torus: a ruling 1.08e-4 long
     against an arc of a circle; a zero whose cause is not yet traced.
3. **In scratch only**: cutting again each pair of pieces that reads
   zero while the two pieces' sampled distance is well above the band
   makes every such edge pair positive by depth 8 on the cylinder and
   the band. As written it is control flow on the body's scalar inside
   the `SpanLocate` reader. It is not built, and the band's row had not
   finished at 420 s with it (main: 50 s).
4. Still being measured by the lane, in scratch: a bound for an ellipse
   read whole (no pieces of the ellipse; looseness only the other
   curve's piece); the cylinder's zero; counts of 64 for conics.

A zero here is not unsound. It refuses a valid body.

## What needs deciding

How the question should come by a lever it can stand on where part of a
face's boundary lies nearer the shared cell than the resolution at
which its curves are read: what the reading is, where its resolution
comes from, and who owns any decision that involves. As the unit
stands, whether a valid body passes depends on a piece count chosen
against the bodies in the suite.

## Where to look

- `docs/DESIGN.md`: `[topology.tiers]` (the lever, tier 3's facts, what
  the question may read); the "`Real` trait surface" and "Genericity
  boundary" clauses; `[tolerance.recourse]`.
- `crates/topo/README.md` and `crates/geom-brep/README.md` (design
  pages); `crates/geom-core/README.md` on `Decide` and enclosures.
- On `origin/embed/near-run`: `crates/geom-brep/src/extent.rs`
  (`Strangers`, `Chord`, `BoundaryStations`, `EdgeLocus`), 
  `crates/topo/src/rest_facts.rs`, `crates/topo/src/wedge_reach.rs`
  (`runs_from_edge`), `crates/topo/src/injective.rs` (`parts`,
  `extent_of`, `Opening`), the two rows named above.
- `work/embed/log.md` on `origin/embed/tracker`, the entry "near-run
  stops on the merged head".
- Ev's rulings that bear on it: PR 7456 (the lever's reading; the
  question reads tier 3's verdict and decides no class itself), PR 4335
  ("That extent (about Kε / sin α) is a level set, not a decision.
  Nothing should read it"), PR 7994 (between faces that meet, distance
  only clears). Find the text with `git log --all -S'<short phrase>'`.

## Mechanics

- Work read-only against the branches above. If you want a tree, make
  your own worktree outside `/tmp` and outside `/home/user/cad`
  (`git -C /home/user/cad worktree add --detach /root/design-<your
  label>-near origin/embed/near-run`), with your own
  `CARGO_TARGET_DIR` outside it. A cold build of `topo` is 16 to 20
  minutes: build only if a measurement would decide between answers,
  and say what you ran. Do not push, commit to any shared branch, or
  message any other session.
- Scratch files go under `/root/design-<your label>-near-scratch/`,
  never the session scratchpad.
- Your report is your final message, in the two sections
  `docs/prompts/designer.md` names, ≤150 lines. Do not name yourself or
  a model.
