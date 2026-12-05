## For Ev

**Recommendation (likely).** The refusal is a symptom of one thing: an edge whose geometry has not arrived yet is given a made-up carrier, the unit circle `self_loop_circle_at(p)`. The code already has a carrier-less representation for exactly this kind of edge (`CurveGeom::NullScaffold`, "no carrier by type"), which is used only by `mev`. I recommend retiring the made-up circle and using that one carrier-less representation everywhere a construction makes an edge whose geometry is not known yet: `mef`/`mekr` at a one-vertex site, the fusion of two coincident vertices (`fuse`, the seam zips, the full revolve), and the `Construct` chord sugar at a one-vertex site. Certification and the session box are never asked about such an edge, because there is no region to ask about. The box is asked when its geometry arrives (`set_edge_curve`), the way it is asked of any edge. The box clause stays as Ev approved it. The scaffolding convention goes. The cone row then builds as it does on main, and it builds because nothing invented is placed in the world, not because of an exemption.

### Correcting the premise

- **The finding is not about the box.** The box clause is doing what it says. What it caught is geometry that belongs to no body: a 2π m circle stands in for an edge that is either zero-length (a fusion joint, a lone-site self-loop in a split) or whose real curve arrives later (a blend's lone trim, which `set_edge_curve` replaces). The circle's doc calls it "honest data… deliberately arbitrary geometry". The edge it stands for does not have that geometry. (sure)
- **The code says twice that nothing marks this placeholder.** `chord_join::lone_site_placeholder`: "Nothing in the edge marks a placeholder apart from an honest whole-turn scaffold". The containment row reader says the same and refuses to read such loops. A second placeholder predicate, `null::is_placeholder`, already exists for the carrier-less kind. So there are two representations of one concept, each with its own predicate. (sure)
- **Two ratified-looking texts disagree.** `topo/src/null.rs` (F9, "ratified shape") says a null edge is "a distinct scaffolding representation, not a relaxed certification… zero length is representable only *by type*". The scaffolding convention certifies null edges on a full circle instead. (sure)
- **Certifying the circle does not establish what its callers rely on it for.** The docs of `zip.rs` and `fuse.rs` say the circle's endpoint-pin certification "*requires* the zipped vertex pairs to be bitwise coincident". In fact the pin is `|carrier(t) − end| ≤ ε` within the band. The circle's start is `(p + x̂) − x̂`, which is not bitwise `p` in general (at `p.x = 0.1` it is `0.10000000000000009`). So the check the fusions think they get is a tolerance read, not structure. (likely; read from `run_checks` and `self_loop_circle_at`, not run)
- **The refusal depends on direction.** The circle spans `x ∈ [p.x, p.x+2]` and `y ∈ [p.y−1, p.y+1]`. It refuses a vertex within 2 m of the +x face or within 1 m of a ±y face, and never one near −x or ±z. The same body built mirrored in x builds. (sure)
- **No fixed placement of a circle can fix this.** A circle through a vertex at a corner of the box cannot have that vertex as its extreme point in x, y and z at once: its tangent there would have to be perpendicular to all three axes. So any circle of fixed size leaves the box somewhere. Only a radius inside the band avoids that, and that makes the scaffold depend on ε and puts its own span check in the band. (sure)

### Provenance of the texts in play

- The box clause: PR 7140, agent-written. Ev approved it saying "i feel uncertain about this… good with proceeding", with the standing condition that a newly refused class is reported first. This report is that report. Under the recommendation the clause stands unchanged.
- The scaffolding convention (the `self_loop_circle_at` doc): the checkout is shallow and I could not find who wrote it. Treat it as agent text. Its claim to be "honest data" is the part I would retire.
- F9 (`null.rs`): it calls itself ratified. I did not trace it to a ratifying PR.

### The final states

**A. One carrier-less placeholder (recommended).** One `CurveGeom` entry for "no carrier yet", which is today's `NullScaffold` generalised. It optionally carries F9's side attribute (below/IN, above/OUT) where a split or a Boolean needs it, and carries nothing for a fusion joint or a lone-site self-loop. `mef`/`mekr` accept it as `mev` already does (`MevCurveMint::Null`).
- `fuse` decides "the two vertices are one point" structurally before it mints (one point key or equal bits) and refuses with a typed error otherwise. That is what the zip's docs already claim.
- `lone_site_placeholder` and the containment workaround merge into `is_placeholder`.
- Tier 2 refuses the placeholder at rest by name.
- What it makes true: no invented geometry is in the body, readers have to handle the placeholder by its type, and "where is this edge" has no false answer.
- Public API: revolve, blend and Boolean near any face of the box build exactly as on main. A `Construct` user who calls `mef_chord` at a one-vertex site and finishes the body sees a null-edge-at-rest refusal. Today they see `ScaffoldAtRest`, plus a `PlanarBoundaryResidual` against a circle they never drew. Once they call `set_edge_curve`, the box is asked of their real curve.
- What it leaves open: a blend's lone trim face has a boundary edge with no carrier between its `mef` and its `set_edge_curve`. Any reader in that window refuses loudly by type, where today it reads an arbitrary circle quietly.
- Reversible: yes, though it touches several construction paths.

**B. Keep the circle, exempt scaffolds from the check at certification.** The box clause gains "save a scaffold, asked at rest".
- Pros: a small change, easy to undo.
- Cons: `is_scaffold()` also covers real pushforward scaffolds (a swept profile point's arc). Those are the body's own geometry and should be asked. Exempting only the placeholder needs a mark that does not exist, which leads back to A.
- It also keeps the invented circle, its readers' workarounds and the false "bitwise" claim, and it adds an exception to a clause Ev approved as one predicate with no exceptions.

**C. Re-place or shrink the circle so it stays in the box.** This is not a final state (see the corner argument above). It only patches the row.

**D. Ask the box only at the finished-body gate, as on main.** This withdraws the unit and the clause's certification door to fix a fault that lies elsewhere. Every real far edge would again get pinned and sampled before anything refuses it.

**Worked example.** A cone of height 1000 at 45° has its rim vertex at (1000, 0, 0). The full revolve's seam zip fuses the rim vertex with its copy.
- Today: the circle is centred at (1001, 0, 0) and is refused as 2.0 m past the box, then killed in the same operation.
- Under A: the zip checks that the two copies are one point, mints a carrier-less joint, and kills it with `kev`. Nothing is asked, and the cone builds.
- The same cone placed with its rim at (−1000, 0, 0) builds today, and also builds under A.

## For the orchestrator

- **Brief check.** The brief is accurate. One addition: the open PR's body says "No production construction certifies a helper, scaffold or cutter edge past the box". This finding contradicts that. The PR body, and the report to Ev under PR 7140's condition, both need it.
- **Defect off the question (fileable on its own).** The `zip.rs` module docs, `fuse::fuse`'s docs and the scaffolding-convention doc in `certify.rs` all claim that certifying the circle forces bitwise coincidence of the vertex pair. `run_checks` check 3 is a band read, and the circle's `eval(0)` is `(p+x̂)−x̂`. So a pair within ε but not bitwise equal certifies, and `kev` then re-certifies the fan at the survivor. Belongs on topo's slate. I did not build a witness (read only).
- **Not verified, assumed.** Which readers run between the blend's lone-site `mef` and its `set_edge_curve` (`ring_move`, the `mekr` strut). Under A any reader that wants a carrier there now refuses by type, and that has to be checked on the blend's rows.
  - I assumed `set_edge_curve` accepts a carrier-less edge, because the test near `euler.rs` "M7-8 … no-move split" calls it on a `mev_null` edge.
  - I did not check that `mef`/`mekr` have no step that reads the new edge's carrier, such as face covers at a lone site. `cover.rs` already has `EdgeUncovered::Scaffold` for carrier-less edges.
- **Provenance not established.** The checkout is shallow, so `git log -S` landed on grafts and merges, and `--all` was refused in this sandbox. The authorship of the scaffolding convention and F9's ratifying PR are unknown. For PR 7140, Ev's own comment was read through `gh api`.
- **Naming.** Under A, `NullScaffold` and `NullEdgeAtRest` would cover self-loops whose final geometry has positive length (the blend's lone trim). The name should say "no carrier yet" rather than "zero-length". F9's side attribute becomes optional data on that entry rather than its definition.
- **Production mint sites to convert under A** (all mint then kill or replace): `sweep/src/revolve/full.rs` (×3), `sweep/src/blend/surgery.rs` (×2: `trim_chords`' one-foot arm, `lone_host_trim`), `topo/src/fuse.rs`, `topo/src/euler.rs` `NewCurve::spec` (`Chord` at one vertex), `topo/src/splitting/reassembly.rs`, `topo/src/seqgen.rs`. The reads that go: `chord_join::lone_site_placeholder` (used in `splitting/join.rs` and `section_loops.rs`) and the circle arm in `splitting/containment.rs`.
