# The examples

There is no folder of small samples. The examples are the demo tour,
which builds real parts, and the documents of the test corpus. CI builds
and checks both, so what you read here works.

Find the row nearest your problem and read that file. Its header says
what it shows, and what it checks.

## How to run them

```console
$ cd demos/tour && cargo run --release -- ../out    # every scene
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

The tour writes an STL and a STEP file for each body. Each scene goes
through the journey of the guide's section 2 (`run_body`).

## Where to start

| If you want to | Read |
|---|---|
| write a profile, with fillets | `bracket.rs`, then `rocker.rs` for every kind of corner |
| cut and join parts with flat faces | `bool_bodies.rs`, `crosslap.rs` |
| make a long chain of cuts, and section the result | `projectbox.rs`, `cutaway.rs` |
| cut and join round parts | `bossplate.rs`, `curvedcut.rs`, `snowman.rs` |
| round or chamfer edges you select | `diefillet.rs`, `diechamfer.rs`, `bud.rs` |
| hollow a part | `teapot.rs`, `fivewall.rs` |
| taper walls for a mould, and claim that the part leaves it | `heatsink.rs` |
| loft, sweep, or bend a tube | `skinned.rs`, `tube.rs`, `tubewall.rs` |
| loft between unlike sections, such as a square and a circle | `adapter.rs` |
| build a model from parameters | corpus `plate_param`, `heatsink.rs`, `impeller.rs`, `soapdish.rs` |
| repeat a hole in a sketch, or lay bodies out in a grid | `soapdish.rs` |
| extrude at a lean | `stool.rs` |
| cut several outlines from one sketch, such as the letters of a word | `stool.rs` |
| size screw holes from a table of threads | `stool.rs` |
| mirror half a part | `clevis.rs` |
| draw a profile up to a face of the part | `clevis.rs` |
| fit a part of your own to a STEP file | `bearingplate.rs` |
| study tolerances | `tolerance.rs`, `mcplate.rs` |
| ask how far a dimension may move | `tolerance.rs` (`spacing_range`) |
| ask whether a pin clears its bore | `clevis.rs` as drawn, `chain.rs` (`joint`) over a shop's tolerances |
| assemble parts | `docs/guide/assembly.md`, `assembly.rs` |
| work in Python | `crates/pncad-py/examples/bracket.py`, guide §2.8 |

## The demo tour, `demos/tour/src/`

The tour uses `pncad` and no other crate of the kernel, so whatever it
does, you can do. `demos/README.md` says more of each scene.

**Profiles, extrudes and revolves**

| Module | What it shows |
|---|---|
| `bracket.rs` | one outline with a fillet, as a document, then split across both legs |
| `rocker.rs` | every kind of corner a fillet can round, then edges rounded on the solid |
| `bodies.rs` | a plate with holes, full and part revolves |
| `ring.rs` | a revolved ring that is hollow all the way round |

**Booleans and splits**

| Module | What it shows |
|---|---|
| `bool_bodies.rs` | a die and a table, from boxes |
| `crosslap.rs` | two notched beams that fit together |
| `projectbox.rs`, `cutaway.rs` | a long chain of booleans on one part, and that part cut open |
| `letterforms.rs`, `az.rs` | solids whose shadows are letters, by intersection |
| `bossplate.rs` | a round boss standing out of a plate |
| `curvedcut.rs` | an engraved cylinder, cut by a tilted plane |
| `snowman.rs` | two balls under all three booleans, and the waist rounded |
| `twopeg.rs` | two plates that locate on two pegs, then become one body |
| `bearingplate.rs` | a bracket imported from STEP, measured and drilled, and a plate made to fit it |

**Fillets, chamfers and shells**

| Module | What it shows |
|---|---|
| `diefillet.rs`, `diechamfer.rs` | a die rounded, and the same die chamfered |
| `bud.rs` | fillets between round surfaces |
| `teapot.rs`, `torusvessel.rs`, `fivewall.rs` | vessels hollowed, over every simple kind of wall |

**Lofts, sweeps and tubes**

| Module | What it shows |
|---|---|
| `skinned.rs` | lofts, a sweep along drawn arcs, and one fitted along a spline |
| `adapter.rs` | a hollow square-to-round duct, in one loft |
| `tube.rs`, `tubewall.rs` | a tube from its radii, solid and hollow |
| `lily.rs`, `klein.rs` | a flower, and a Klein bottle with a wall |

**Documents, parameters and assemblies**

| Module | What it shows |
|---|---|
| `heatsink.rs`, `impeller.rs` | a row and a ring of copies, counted by a parameter, and how little an edit rebuilds |
| `clevis.rs` | half a part, and its mirror: an ear drawn down to the foot's top, which follows the foot when it is thinned; and a pin whose play is claimed |
| `soapdish.rs` | a loop repeated inside one profile, and a grid of bodies, both counted by parameters |
| `stool.rs` | a seat on splayed legs: screw holes sized by one thread from a table, pockets and letters each cut by one sketch of several regions, and parts assembled and not fused |
| `assembly.rs` | a bench on a turntable, from parts held in a store |
| `checks.rs` | the advisory checks, and how to read their report |
| `tolerance.rs`, `mcplate.rs` | one plate's tolerances: what can be proved, and what a sample shows |
| `chaintol.rs`, `mcchain.rs` | the same two for a four-link chain |
| `chain.rs` | that chain's document, and the fit of one joint: a clearance claimed and proved over the shop's tolerances |

Some scenes also try something that the kernel refuses, and check that
it still does (`walls.rs`).

## The document corpus, `crates/editor-core/tests/corpus/`

These show how a model is written as a document, one edit at a time. A
few to begin with:

| Document | What it shows |
|---|---|
| `plate_param` | one parameter that drives two holes |
| `heatsink`, `heatsink_union` | a row of fins, counted by a parameter and joined to a base; and the fins fused alone |
| `face_sketch` | a boss drawn on a face |
| `part_select` | one body picked out of a result that has two |
| `cup`, `vessel` | a shell with an open face |
| `die_composed` | cuts, then fillets chosen by selection |
| `loft_prism`, `path_sweeps` | a loft, and sweeps along paths |
| `symmetric_plate` | a mirror |
| `shaft_and_bearing`, `pin_in_bore` | parts made coaxial by one shared axis |
| `measured_web` | a measurement, and an assertion on it |

## Python, `crates/pncad-py/`

| File | What it shows |
|---|---|
| `examples/bracket.py` | the whole journey, and the STEP file read back |
| `tests/test_paths.py`, `test_traced_profile.py` | profiles |
| `tests/test_document.py`, `test_variables.py` | documents, edits and variables |
| `tests/test_selectors.py`, `test_readback.py` | selecting, and reading geometry back |
| `tests/test_mesh.py` | meshes and STL |
| `tests/test_workspace.py`, `test_assembly_author.py` | the store, and an assembly from nothing |
| `tests/test_measures.py`, `test_monte_carlo.py` | measurements, and sampling over tolerances |
