# Demo tour

The tour is a set of models built with nothing but the kernel's public
API, the way a user would build them. It tells what each one does,
checks it, and writes it out as STL and STEP. CI draws the pictures.

![The demo corpus](renders/montage.png)

This directory is outside the cargo workspace, so that nothing used to
draw a demo can become a dependency of the kernel.

## Run the tour

```sh
cd demos/tour
cargo run --release -- ../out                  # build, narrate, export STL + STEP
cargo run --release -- gallery ../out/gallery  # the same scenes as .pncad documents
cargo run --release -- certified               # the certified cells: plate, chain, one joint
cargo run --release --example embed_walk       # is every finished body embedded? one WALK line each
cargo run --release --example edge_cover_soundness  # does every stored edge lie inside its cover's box?
```

The first writes the bodies and `scenes.json` into `demos/out/`. The
certified cells take minutes, where a scene takes seconds, so they have
their own command. They ask what a designer asks of a part: whether a
requirement holds over every size the shop may cut (`plate` and
`chain`), how far a dimension may move before the part stops being the
part (`plate`), and whether a pin has at least so much radial play in
its bore (`chain`, with the two drawn on one axis: a pin in service
leans to one side and touches). The header of each example says what it asks and how.
None of these renders a 3-D picture.

Each body is checked at tiers 1 to 3, and a body that its verb finished
at tier 3′ with the contacts it recorded. Its volume and area come from the exact
surfaces, and the mesh's volume is compared with them. A scene with a
closed form is held to it.

## The stops

`crates/pncad-py/pncad.pyi` is measured against this list: see
`docs/guide/north-star-audit.md`. Each scene's module, in `tour/src/`,
says how it is built and what its numbers are held to.

| scene | what it shows |
| --- | --- |
| `bracket` | an L with one inner fillet, split across both legs, and the corner piece chamfered along names |
| `spacer` | a block with all twelve edges chamfered |
| `plate` | an extrude with two holes |
| `vase` | a full revolve of a profile that touches its axis |
| `sheave` | a pulley: planes, cylinders, cones and a torus from one revolve |
| `chute` | a channel swept through a 270° revolve |
| `rocker` | fillets between every pairing of line and arc, drawn in the profile, and then two creases rounded on the solid |
| `diefillet` | a cube with every edge rolled |
| `diepips` | 21 balls cut from a cube as one group |
| `diecomposed` | the filleted cube, the pips and the rolled pip rims in one body, with the edges chosen by selectors |
| `diechamferblank` | the cube with every edge chamfered |
| `diechamfer` | `diecomposed` with its twelve box edges chamfered, at the same size |
| `budfillet` | three kinds of fillet between coaxial surfaces, in one call |
| `tiltedcut` | an engraved cylinder cut by a tilted plane, so its section is an exact ellipse |
| `bossplate` | a round boss joined to a plate, where the two faces share each seam edge's chords |
| `snowman` | two balls under each boolean, and the union's waist rolled |
| `tube_along_arc` | a tube that keeps the radii it was given |
| `lofts` | three lofts of the same sections: one plain, one with the middle section moved, and one twisted |
| `hollowring` | a ring with a cavity, from one revolve |
| `hollowelbow` | a bent pipe, open at both ends |
| `hollowtorus` | a closed hollow tube |
| `fivewall` | one part with every kind of analytic wall, hollowed in one call |
| `teapot` | a pot and its lid from one document, hollowed by `shell`, with a tapering spout made by a loft |
| `torusvessel` | a vessel with a torus wall, hollowed |
| `torusvesselcup` | the same vessel, opened at its mouth |
| `torusvesselquarter` | a quarter turn of the same vessel, hollowed, with a wall behind each flat side |
| `s_duct` | a square swept along the two arcs of an S |
| `twisted_duct` | a square swept along a twisted cubic, which no set of revolves can make |
| `twisted_tube` | the same spine as a loft, whose sections also taper, roll and are hollow |
| `die` | 21 pockets cut one after another |
| `table` | a top and four legs, whose faces touch |
| `silhouette` | an intersection that looks like an H from one side and a T from another |
| `silhouette3` | the same with a C from the third side |
| `az` | an A and a Z intersected, with the A's hole kept |
| `crosslap` | two notched beams joined where they rest on each other |
| `crosslap_exploded` | the same joint, taken apart |
| `twopeg` | two plates joined on two pegs, whose round faces touch |
| `projectbox` | a box with slots, bosses and bores, cut open to show them |
| `lily` | a fairy lantern (*Calochortus pulchellus*): a stem of tubes that run smoothly into each other, a lantern, a bud and leaves |
| `klein` | a Klein bottle, as a thin wall round the surface |
| `heatsink5/7/9` | one document whose fin count is edited, rebuilding only what reads the count. The fin is drafted once, and the document claims that its walls have a least draft, that the part leaves its mould, and that it is one piece |
| `impeller6/8/12` | one document whose blade count sets both the number of copies and the angle between them |
| `clevis` | half a part, mirrored and joined to itself, whose ears are drawn down to the foot and follow its height; and its pin, which the document claims has play in the bore |
| `bench` / `bench60` / `bench90` | an assembly placed by mates, turned by one parameter |
| `bearingplate` | a motor bracket that somebody else drew, imported from its STEP file and drilled, and a bearing plate made to the measurements read off it |
| `soapdish` | one document with two counts: slots repeated inside a profile, and pegs laid out as a grid of bodies |
| `duct_adapter` | a square duct joined to a round pipe, in one loft between unlike sections, each with its bore as a hole, so the wall's thickness is set in the section's plane |
| `springs` | two springs of one square wire: swept along a helix, where the wire rolls against the axis, and swept along a screw, where it keeps a face to the axis |
| `stool` | an oak seat screwed onto aluminium legs that lean, each level at both ends. The holes for the screws follow one thread's size, and the pockets and the word cut in the seat are each one sketch of several regions |

Five more stops draw `silhouette3` and `twisted_duct` along one axis, to
show a shadow.

A body can carry a `transparency` in `scenes.json`. It belongs to the
scene and not to the renderer, because for `klein` it is what makes the
shape visible: the neck runs inside the body.

## The document gallery

`demo-tour gallery [dir]` saves each scene that is built as a document,
as a `.pncad` file: `bracket`, `checks`, `ring`, `diefillet`,
`heatsink`, `teapot`, `impeller`, `clevis`, `soapdish`, `s_duct`,
`duct_adapter`, `spring`, `stool`, `plate`, `chain`, and the assembly's
workspace in `assembly/`. It uses the functions that the tour itself uses. The other
scenes call the kernel directly, and have no document to save. The
folder is a store, as the viewer's Save makes one, so it also holds a
`.pncad-store`. A rerun writes these files afresh, at any ε, and leaves
the other files in the folder alone, but for `assembly/`, which it
clears whole. Open one with

```sh
cargo run -p viewer --features app
```

and the toolbar's `Open…`. Two of them need a word:

- **`plate.pncad`** shows a slab with no holes. The tolerance study
  reads the web between the two holes from the extrudes that would cut
  them, and does not cut them. *Not yet*: the certified study of the cut
  plate
  (`work/tally/a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound.md`).
- **`chain.pncad`** has findings from the check registry about its bars
  and pins: the bars have no bores, so each pin stands inside the ends of
  the bars that it joins.

## The STEP lane

Each body is written as AP214, and every surface and curve in it as its
own kind: a cylinder leaves as a cylinder. STEP has no word for one of
our curves, the spiric, so that is written as a close spline. A body
with a cavity is one `BREP_WITH_VOIDS`, and the scenes with one read
their file back and compare it. A body that belongs to a document leaves
through the document's export, and the tour checks that this writes the
same file as exporting the body. The header of
`crates/step-export/src/lib.rs` has the rest.

## Rendering the montages

The committed pictures are the ones that CI draws. A renderer's pixels
depend on the machine's graphics libraries, so a picture means the same
thing from one change to the next only if one machine draws them all. So
**do not commit a picture that you drew**. The text sheets (`uv`, `mc`)
come out the same everywhere, and go through CI with the rest.

To have CI draw a branch, put `[render]` in the subject of its head
commit:

```sh
git commit -m "scene: widen the bracket [render]"
git push        # CI draws the branch and commits what changed back to it
git pull        # look at the pictures
```

- **When it counts.** The tag is read on a pull request that is not a
  draft, as a word of its own in the subject of the last commit. Marking
  a draft ready reads it again. A pull request from a fork cannot be
  drawn this way.
- **A neutral check** names the pictures that changed. If the change is
  the one you meant, it is a pass, and needs nothing more. If you
  changed no geometry, the machine's graphics library was probably
  updated, which happens about once a month.
- **`render refused`**: the branch moved while it was being drawn. Push
  again with the tag.
- **`render incomplete`**: some lanes failed after another had
  committed. Push again with the tag.
- **`lost cells`**: a committed picture was not drawn this time, so that
  lane committed nothing. If its scene is gone, delete the picture in a
  commit and push again with the tag. Otherwise the render dropped a
  scene, which is a fault to fix.

The nightly draws `main` the same way.

### Off-box: the hosted lanes

Where `gh` may start workflows, one command does the same, waits, and
installs the pictures:

```sh
local-scripts/render-hosted.sh                        # dispatch, wait, install
local-scripts/render-hosted.sh --lane wild --verify   # prove the artifact path is byte-exact
local-scripts/render-hosted.sh --run <id>             # take a specific run, no re-render
local-scripts/render-hosted.sh --lane uv --no-install # leave the artifact in a temp dir
```

It draws what is pushed, so it refuses when your last commit is not. An
agent's token usually cannot start workflows; use the tag. The header of
`.github/workflows/render.yml` says how the lanes run.

### Preview mode: the local override

While you shape a scene you can draw it yourself:

```sh
# from demos/, with the tour already built into demos/out (see Run the tour)
export CAD_RENDER_LOCAL_OVERRIDE=i-accept-local-render-drift
./render.sh                     # kernel-tessellation montage (renders/montage.png)
./render.sh --freecad           # FreeCAD/OCC STEP-lane montage (renders-freecad/montage-freecad.png)
./render.sh --matplotlib        # FreeCAD-free preview ONLY (renders-preview/renders/, gitignored)
./render-uv.sh                  # UV trim-loop sheet (renders-uv/montage-uv.svg)
./render-mc.sh                  # density sheets (renders-mc/*.svg)
./render-gui.sh                 # the VIEWER, photographed (renders-gui/montage-gui.png)
```

Without that variable the scripts refuse. Its value is a sentence so
that nobody sets it out of habit. All but `--matplotlib` write over the
committed pictures, so put those back before you commit.

`render.sh` needs `freecadcmd`, or its path in `FREECADCMD`, and
`--matplotlib` needs only Python. `CAD_RENDER_JOBS` draws several scenes
at once, and `CAD_RENDER_BATCH` puts several in one FreeCAD process. The
script's header says what each one risks.

### Outputs

The tour writes to `demos/out/`, which git ignores. Each lane has one
committed directory:

| lane | directory | drawn by |
|---|---|---|
| kernel | `renders/` | FreeCAD, from the kernel's own triangles |
| freecad | `renders-freecad/` | FreeCAD, from the STEP files |
| wild | `renders-wild/` | matplotlib |
| uv | `renders-uv/` | the tour itself, as SVG |
| mc | `renders-mc/` | the tour itself, as SVG |
| gui | `renders-gui/` | the viewer, on a virtual screen |

A lane draws everything to one side, and replaces its directory only
when every picture is there (`publish_lane.py`). In the freecad lane, a
scene that cannot be drawn counts as there: its cell says why. A failed
pass therefore leaves the committed pictures as they were. Timestamps
and paths are stripped from the PNGs, so a changed file means changed
pixels.

## Provenance: no matplotlib frame can be committed

A picture in a FreeCAD lane has to have come from FreeCAD, or the two
montages below compare nothing. So the scripts never fall back to
another renderer: a missing one fails the pass, and `--matplotlib`
writes to a directory that git ignores. `check_render_provenance.py`
then reads the stamp that each renderer leaves in its files, and refuses
a picture from the wrong one. It holds each PNG lane to that lane's own
renderer. The montages are put together by matplotlib in both FreeCAD
lanes, and are checked for that. A montage that is older than its cells
passes, because nothing in the file shows it.

## The montage sheets

### The comparable pair: kernel vs FreeCAD/OCC

`renders/montage.png` shows the kernel's own triangles.
`renders-freecad/montage-freecad.png` shows the same scenes, from the
same cameras, as FreeCAD reads and meshes our STEP files. So the two
sheets can be compared cell by cell.

Flat facets and a slightly smaller outline on the kernel's side are
expected, since its triangles are coarser. A missing wall, a moved
feature or a different outline is a fault in our mesher or in our STEP
writer, and the cell that looks wrong says which. When FreeCAD cannot
import or draw a scene, its cell says so.

A scene is on the sheet when it is a part to look at (`montage: true` at
its `Stop`). One whose point is a comparison, a number or a shadow, or
that another cell already shows, is left off, and says why beside the
field. It still has its own picture and all its checks.

### The wild-corpus montage (`renders-wild/`)

These are STEP files that nobody here wrote, imported by `step-import`
and meshed by the kernel. `docs/WILD-CORPUS-LICENSES.md` says which
files may be drawn. `demos/wild/src/main.rs` lists them, and lists each
file that the importer refuses, and fails when either list stops being
true.

```sh
local-scripts/render-hosted.sh --lane wild   # the default path

# preview only: see "Preview mode: the local override"
cd demos/wild
cargo run --release -- out    # import + tessellate + STL + scenes.json
cd ..
CAD_RENDER_LOCAL_OVERRIDE=i-accept-local-render-drift ./render-wild.sh
```

A file that gains a cell gains its paragraph below in the same change, and so
does one that a tour stop models on: `bearingplate` draws the bracket too, on
the tour's own sheets.
`crates/step-import/NOTICE` carries the notices that the audit requires
separately.

#### Third-party source geometry — attribution

> **Third-party source geometry.** The bodies in this montage were imported from
> STEP files authored by others and tessellated by this project's own kernel; the
> rendered images are our derived work, the underlying models are not.
>
> **Adafruit parts** (`1982 MPR121`, `328 2500mAh battery`, `64 Halfsize
> Breadboard`, `805 slide switch`, `931 OLED 128x32 I2C`) from
> <https://github.com/adafruit/Adafruit_CAD_Parts>, used under the MIT License:
> *Copyright (c) 2016 Adafruit Industries. Permission is hereby granted, free of
> charge, to any person obtaining a copy of this software and associated
> documentation files (the "Software"), to deal in the Software without
> restriction… THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND.*
> Full text: `crates/step-import/tests/fixtures/wild/adafruit/LICENSE-adafruit.txt`.
>
> **NIST model** (`nist_ftc_09_asme1_rd`) from the National Institute of
> Standards and Technology's MBE PMI Validation and Conformance Testing project.
> Produced by an agency of the U.S. Government and not subject to copyright in
> the United States. Acknowledgement is given at NIST's request. *Neither NIST
> nor the U.S. Government endorses, recommends, or has any connection with this
> software; no NIST name or logo is used to imply endorsement.*
>
> **NIST model** (`nist_ftc_11_asme1_rb`) from the same NIST MBE PMI Validation
> and Conformance Testing project, on the same terms as above: a U.S. Government
> work not subject to copyright in the United States; acknowledgement given at
> NIST's request, and the same no-endorsement statement applies.
>
> **CadQuery test model** (`cq_red_cube_blue_cylinder`) from
> <https://github.com/CadQuery/cadquery> (`tests/testdata/red_cube_blue_cylinder.step`),
> used under the Apache License, Version 2.0 — full text committed at
> `crates/step-import/tests/fixtures/wild/occ-oss/LICENSE-cadquery.txt`. The
> geometry was modified only by our own tessellation (the rendered facets are
> this kernel's chordal approximation of the model's exact surfaces); CadQuery
> ships no NOTICE file (verified in the license audit).
>
> **build123d example model** (`b123d_nema17_bracket`, and the bracket of the tour's `bearingplate` stop) from
> <https://github.com/gumyr/build123d>
> (`docs/topology_selection/examples/nema-17-bracket.step`), used under the
> Apache License, Version 2.0 — full text committed at
> `crates/step-import/tests/fixtures/wild/occ-oss/LICENSE-build123d.txt`. The
> geometry was modified only by our own tessellation (the rendered facets are
> this kernel's chordal approximation of the model's exact surfaces), except in
> the tour's `bearingplate` stop, where we also drilled two dowel holes in it
> and drew it beside a plate of our own. Upstream
> NOTICE, reproduced: "Copyright (c) 2022-2025 The build123d Contributors.
> Licensed under the Apache License, Version 2.0. build123d originated from,
> and was inspired by, the CadQuery project."

## The UV trim-loop lane (`render-uv.sh`)

A face is a patch cut out of a surface by loops, and the kernel stores
those loops in the surface's own `(u, v)` coordinates. That is already a
flat drawing, so the tour draws it with no renderer. It is a diagnostic,
and not a picture of the part. `tour/src/uvdump.rs` says what each cell
prints.

- **A loop that does not close, or winds the wrong way**, shows. The
  tour fails if a loop's winding contradicts its face. Closing is
  measured in space and not on the sheet, because at a sphere's pole a
  whole line of the sheet is one point.
- **Every face can be drawn**, including one that the mesher refuses,
  since that is the one worth seeing. If its loops cannot be followed at
  all, its cell comes first and says why.
- **The sheet shows a selection**: for each body, one face of each
  curved kind, and every failure. `out/uv/` has them all.

Most cells are rectangles. A sweep makes each of its faces with
coordinates that run along the sweep and along the profile, so the edges
are lines of constant `u` or `v`. A face has a curved outline only where
something cut it at a slant to those, as in `tiltedcut`.

## The viewer lane (`render-gui.sh`)

This opens each document of the tour's assembly in the real viewer and
photographs the window. The header of `render-gui.sh` says how, and what
it needs installed.

## The MC density lane (`render-mc.sh`)

Each sheet draws 512 parts, built with sizes drawn from their
tolerances, over one another. It shows the trade between the two kinds
of tolerance analysis (ERROR-DESIGN E11). The certified one is exact
over a box of sizes, which can be smaller than the tolerance. The
sampled one covers the whole distribution, and proves nothing.

- **`plate-density.svg`**: a plate with two holes. The sheet shows
  where the walls may stand over the widest box that certifies whole,
  0.625 of each tolerance, beside a cloud that runs past it. A wider box
  has a corner where the web is under its asserted floor.
- **`chain-density.svg`**: four bars joined end to end, with an error in
  the angle at each joint. The error grows along the chain. The sheet
  shows the certified box beside the cloud, for the default ε only,
  because the box changes with ε.

What is drawn is read back from the bodies that the kernel built, and
the tour checks that the samples are the ones the reported numbers
summarize. The seed is recorded, so a changed sheet means that the study
or the kernel changed. `tour/src/mcplate.rs` and `tour/src/mcchain.rs`
say the rest.
