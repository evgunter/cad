# The corpus as the example set

This project does not keep a folder of toy snippets. The examples
*are* the test corpus: the demo tour renders real parts, and the
editor-core corpus documents are built and measured by CI. Both are
kept honest by assertions, so nothing here can drift away from the
kernel it documents.

Use this page as a lookup table. Find the row nearest your problem,
open that file, and read it — every one of them was written to
demonstrate something specific, and most also pin a pitfall that once
bit us.

## How to run them

```console
$ cd demos/tour && cargo run --release -- ../out    # all 47 stops
$ local-scripts/render-hosted.sh                           # + montage images (installs CI's render; see demos/README.md)
```

```console
$ cargo test -p editor-core --test all m4_pr8_corpus              # corpus rows
$ cargo test -p editor-core --test all                            # the whole suite, certified lane included
```

```console
$ ./crates/pncad-py/run-python-tests.sh             # the Python surface
$ PYTHONPATH=target/python-stage python3 crates/pncad-py/examples/bracket.py
```

The tour writes an STL and a STEP per body plus a `scenes.json`
manifest. Every scene runs the same `run_body` ladder that section 2
of the guide teaches — so reading any scene, you already know the
bottom half of it.

## Where to start

| If you want to… | read |
|---|---|
| author a profile with the PATHS algebra | `bracket.rs`, `paths.rs` |
| see the whole fillet-corner taxonomy | `rocker.rs` |
| do booleans on planar parts | `bool_bodies.rs` |
| chain booleans on a real part, then section it | `projectbox.rs`, `cutaway.rs` |
| glue parts that *touch* | `crosslap.rs`, `booleans.rs` |
| work with curved geometry | `bossplate.rs`, `curvedcut.rs`, `diefillet.rs` |
| loft or sweep along a path | `skinned.rs`, `tube.rs`, `lily.rs` |
| build a parametric recipe | `plate_param.rs`, `heatsink.rs` |
| target features by name/selector | `diefillet.rs`, `die_composed.rs` |
| assemble parts held in a store | `docs/guide/assembly.md`, `assembly.rs`, `tests/test_assembly_author.py` |
| write Python | `examples/bracket.py`, guide §2.8 |

## The demo tour — `demos/tour/src/`

47 stops across 23 scene modules, plus shared helpers (`paths.rs`,
`booleans.rs`, `scalar.rs`, `walls.rs`) and the non-scene lanes:
`probe.rs`, the K-telemetry sweep; `uvdump.rs`, the per-face UV dump;
`tessbudget.rs`, the per-face tessellation-budget sweep; `gallery.rs`,
which saves the document-authored scenes as `.pncad` files the viewer
opens; and `checks.rs`, the advisory-check registry run as narration.
The tour reaches the kernel through `pncad` and **nothing else**,
which is the façade's acceptance evidence: its `Cargo.toml` names one
kernel edge, `pncad` itself. Its polygons are said through the
façade's `authoring::polygon` door, which lowers a coordinate table to
the PATHS lattice and so classifies every corner at authoring; raw
`ProfileLoop` construction is off the presented surface entirely.

| scene(s) | module | demonstrates | pins |
|---|---|---|---|
| `bracket` | `bracket.rs` | A PATHS outline (polyline + constructive `fillet`) lifted into a recipe document by `LoopProgram::from_recorded` and extruded; `Node::Split` across both legs, its section chords named by their ends | The closed-form volume; the halves partition the body; chamfering the split half's chords by name builds, each chord's band cut off where it meets a side wall |
| `plate`, `vase`, `sheave`, `chute` | `bodies.rs` | The body ops on public API: a genus-2 holed plate, full and partial revolves, plane+cylinder+cone+torus on one part | — |
| `rocker` | `rocker.rs` | The complete fillet-corner taxonomy: arc×line, line×line, line×arc, arc×arc, through the PATHS fused fillet verbs (`fillet_arc`, `arc_fillet`, `arc_fillet_arc`, plus the plain line×line seam); and a keyhole's convex creases rounded after the extrude by `fillet_edges` | Not a corner typed by hand — every one is DERIVED from its two carriers; each declaration verified, `TangencyContradicted` on a lie. Branch choice read back with `ValidatedLoop::blend_arcs`. The 3-D creases are selected by description (`query` kind predicates on the keyhole's struts), the volume checked against the closed form |
| `diefillet`, `diepips`, `diecomposed` | `diefillet.rs` | Rolling-ball `fillet_edges`; a 21-ball closed-group cut; M6 in-place composition surgery | Sequential pip cuts would present a trimmed sphere as an operand — refused typed. A tilted ball pole makes plane×sphere non-polar — refused typed |
| `lily` (15 bodies) | `lily.rs` | `tube_along_arc` turtle chains, revolved sphere-zone lanterns, swept lanceolate (two-arc lens) leaves and lofted kite-section blades | `wall_probes()` is a live record of kernel refusals (coincident-planar glue). Findings 9 and 13 named in place |
| `tiltedcut` | `curvedcut.rs` | An exact `Curve3::Ellipse` section produced by `topo::split` | Three retire-on-closure frontier panics fired and were retired |
| `bossplate` | `bossplate.rs` | The first transverse curved boolean; seam of 3 exact `Circle` arcs | Shared chord ids asserted across the seam; a merely *touching* curved result refuses at tier 3′ |
| `loft_prism`, `nonuniform_loft`, `s_duct`, `twisted_duct` (+2 shadows) | `skinned.rs` | NURBS loft and sweep; the scene *asks* the kernel for its chosen parameters via `loft_parameters` | #207 (weight channel an ulp off 1.0); #210/#218; chord-length vs z-proportional parameterization is a 19% volume difference — DERIVED rather than measured, so nothing re-takes it because there is nothing to re-take: both volumes are `8 + 0.25/(t(1−t))` at the two `t` values (9.7219 vs 11.604 m³), and the scene pins the chord-length branch against the parameter the kernel itself reports |
| `tube_along_arc` | `tube.rs` | A tube built from intent parameters rather than a hand-built section | Stored `minor_radius` pinned bit-exact with `==`, retiring the profile→bulge→radius drift |
| `die`, `table` | `bool_bodies.rs` | Planar union/subtract chains against exact dyadic volume oracles | Coplanar touch and flush legs glue on their decided zero |
| `silhouette`, `silhouette3` (+3 shadows) | `letterforms.rs` | The first `intersect`, and intersect-of-intersect | Letters drawn in one block meet on shared planes, and each boolean glues those contacts on their decided zero. The 3-way is built C ∩ (H×T) because the other order refuses `JoinDesync` (a live wall probe) |
| `az` | `az.rs` | Counter-hole A × Z, gated on an exact oracle | Drawn in one block, its flush contacts glued; the oracle 38627/14336 is exact-fraction integration |
| `crosslap`, `crosslap_exploded` | `crosslap.rs` | Boolean-of-boolean joinery | The mate glues its contacts on their decided zero |
| `projectbox` | `projectbox.rs` | A 15-op boolean chain: four round bosses unioned, then bored through, with a per-op closed-form volume oracle | — |
| `projectbox` (sectioned half) | `cutaway.rs` | The first `topo::split`, on a boolean result, through two bored bosses: each boss section one face ringed by its bore; `topo::plane_section` read back against the closed-form areas; then `transform_rigid` | Split output carries no contacts, so it takes plain tier 3 — the 3/3′ rule in action |
| `heatsink5/7/9` | `heatsink.rs` | The recipe layer via `pncad::document`: one document, structural-param edits, downstream-only recompute, stable `Instance(i)` names | **Named gap F4**: a Boolean node could not consume a Pattern node's plural value (then an `Instances` payload; a family is now read spliced at a list seat, `…xs`), so the union step honestly lives outside the document |
| `bench`, `bench60`, `bench90` | `assembly.rs` | The assembly stop: three part documents in a `Workspace`, instances of them in two assembly documents — a mated stand whose near post is pinned to the world on a turntable — values on the world's axes, a spin by the document parameter `swing` and slides that turn its spot about the turntable's pivot — and whose other placements are SOLVED from the mates and values in their bundles, each value a formula of `swing` on the world's axes, with a crate resting on the shelf's top face, and a flat-pack layout that patterns a part, placed by values — through `SetConstraints`, `AddConstraint`, `SetVarValue`, `assemble`, `split`/`inline` and `update_to_store`. `docs/guide/assembly.md` is the prose | The stand's posts are seated FLUSH with the shelf's ends; the crate rests by a plane mate onto the shelf's top face, opposed, with values sliding and spinning it on that face; the A5 gate certifies all three at every swing. Three `SetVarValue` edits turn the bench to 30°, 60° and 90°, each re-running exactly the four instances on the turntable's chain — the near post and the three copies placed on it, each of whose values reads `swing`; every placed vertex is checked against the turntable's chain composed by hand. The layout is disjoint and passes outright. The stand's post sides name the posts' cap faces, so migrating both posts to a shorter version brings the shelf down with them; the crate names the shelf's top face, so a thicker shelf lifts it and the shorter posts lower it; the gate certifies each. Live library findings are commented at the site that meets each: #945 (mates and patterns do not compose), #946, #947 |
| — | `probe.rs` | The K-telemetry sweep (`cargo run -- k-probe out.csv`) | One process per ε row |

One deliberate exception worth knowing: the `bracket` scene is retired
from the montage in favour of `rocker`, which shows strictly more.

Note also where the bowtie lives: not in the tour (a broken-on-purpose
scene is not a use case — Ev's ruling on #413) but asserted in
`crates/profile/tests/rejections.rs`. The chain AUTHORS through the
lattice — the junction checks are local and all four corners are sharp
— and `validate` refuses it with the exact typed error.

## The document corpus — `crates/editor-core/tests/corpus/`

18 documents in 16 modules — `islands` registers three, every other
module registers one. Where the tour shows *kernel* usage, these
show **recipe** usage: each one is authored through the edit doors, a
`DocEdit` at a time from an empty document, never a hand-built graph —
so each is also a worked example of the surface Python speaks. The one
exception is `die_composed_tour`, which the corpus loads from the save
file the demo tour writes: a save holds the document's state, not the
edits that authored it.

Two properties make them a trustworthy example set. Several carry an
exact **dyadic mass pin**, so the arithmetic is checked to the bit,
not to a tolerance. And `vocabulary()` derives node-kind and edit-kind
tallies *from the documents themselves*, so adding a `Node` or
`DocEdit` variant fails `vocabulary_coverage_is_total` until some
document covers it — the corpus cannot silently fall behind the
vocabulary. (Only `Sweep` sits knowingly at zero: it reads its profile
and its path and stops at its frontier until the swept solid is built.
No document holds a `Path` either, and the hand-written roster does not
list it yet.)

| document | demonstrates | pins |
|---|---|---|
| `plate_param` | **The parametric flagship.** A plate whose two hole radii are one shared `FreeVar`; the first document where editing a parameter changes a profile's *shape* | Four rows: the volume moves by the right derivative; one parameter drives both holes; `r = 0` refuses at replay naming loop and step; overlapping holes refuse at *validate* — a different door |
| `die` | The M3 exact-oracle die (77 nodes) as a recipe, reused verbatim from the shared fixture so corpus and other suites cannot drift | Exact dyadic volume `7.8359375`, area `26.625`; a minimal-cone bump probe |
| `table` | Four legs whose flush contacts glue on their decided zero | The legs meet the top on one carrier each, recorded as coincidences |
| `heatsink` | Carries **both** shapes of "many fins": a `Pattern` whose value is a family of copies, and the explicit placement+Union chain | Why both exist: a Boolean could not consume the pattern's plural value (then an `Instances` payload). Fin bases sit 1/16 inside the base; flush, they would glue on their decided zero (D10) |
| `slots` | Crossing slots: boolean-of-boolean, with coplanar floors glued on their decided zero | Exact pins `6.5` / `32.0` |
| `islands` (×3) | The #93 doubly-nested island chain in general position, at two depths | `105` pins the exact `22.4375` that pre-#93 main silently returned as `22.5` — a fail-loud violation caught by an exact pin |
| `tangency` | Fillet-constructed tangency beside hand-constructed (`.tangent()`) tangency | Its constructed joints are verified and record nothing; the same bracket with no constructor builds too, its joints decided tangent from the carriers and recorded for the `unproven-coincidence` lint |
| `sink` | `kitchen_sink`: every v1 node kind and all 14 `DocEdit` kinds in one document | Its `SetTolerance` re-records the *ambient* ε — pinning any other value would refuse to load in every CI ε row but one |
| `cut_cylinder` | The first curved cut: an extruded disc split by a tilted plane read off its own geometry | Section edges carry the exact `Ellipse` carrier |
| `boss` | The first transverse curved boolean; the union seam minted as exact `Circle` arcs on both operands | No mass pin — the value is π-transcendental, and the corpus does not fake exactness |
| `die_fillet` | The first body with planes, cylinders **and** spheres at once (rolling ball on all 12 cube edges) | Documents a retired interval-lane blocker (`from_f64(INFINITY)` → NaI absorbed through `min`) |
| `die_pips` | The first sphere in the corpus | Cuts *one* pip, not 21, and records three honest deviations, including why a per-pole master ball beats a rotated copy (sin/cos of ±π/2 are not exact in f64) |
| `die_composed` | M6 composition surgery: box blends + pip cavity + a pip-rim torus band behind one `Fillet` node | The long-lived "unsayable, not unbuildable" note: cap meridians share one sphere, so there is no dihedral wedge and the fit refuses at margin exactly zero. M6-5 gave the node a 14-name selection so the refusal is *excluded*, not loosened |
| `loft_prism` | The first NURBS-walled solid: three sections skinned at v-degree 2, middle section non-affine so the walls are genuinely curved | Volume `9 m³` derived symbolically in the header, but `pin: None` — a quadrature midpoint is an enclosure, not a closed form, and the corpus says so |

## Python — `crates/pncad-py/`

| file | what it is |
|---|---|
| `examples/bracket.py` | **The Python flagship.** The one-shot journey — build a bracket, evaluate, validate, measure, export STEP — and then re-import its own output and compare volumes. Guide §2.8 walks the same model |
| `tests/test_document.py` | The document surface end to end: edit refusals, evaluation errors including poisoning, literal refusals, the D9 bit-replay seed, persistence round-trips, STEP export refusals, and a test that no arena key is reachable |
| `tests/test_quantities.py` | `25 * mm`, canonical units, and the typed `QuantityOpMismatch` family |
| `tests/test_stubs.py` | The stubs cannot drift: `pncad.pyi` is parsed and compared name-for-name against the compiled module |
| `tests/test_mesh.py` | The mesh door: tessellation budgets and their refusals, the mesh read-back, watertightness decided on shared indices, the mesh-vs-exact cross-check on planar, boolean and curved bodies, and STL. `docs/guide/meshing.md` is the prose |
| `tests/test_workspace.py` | The store: the header-only scan and its refusals, identity vs content pin (`sha256(canonical_bytes(doc)) == content_pin(doc).hex`), `resolve`'s Cargo.lock semantics, the write doors, and the two acts a save is |
| `tests/test_assembly_eval.py` | The document seam from the outside: `evaluate(doc, resolver=store)` over the tour's own bench scene — authored by `tests/bench_scene.py`, written into a temp store and read back through the resolver — the memo's `prior=` counters, the memo-before-the-gates contract, and the source guard holding that scene to `demos/tour/src/assembly.rs` |
| `tests/test_assembly_author.py` | The authoring half — the tour's bench written from nothing: instances, mates, the solve, the gather, the at-rest gate, split/inline and the pin-update door. `docs/guide/assembly.md` is the prose |
| `tests/test_guide.py` | Executes every Python block in this guide, read straight from the Markdown |
