# PR 9299 — fix pass, from the adjudicated union of both reviews

Frozen head reviewed: `94984909c17452125572838101b844861b2145a5`. Both
reviews: APPROVE-WITH-FIXES, no MAJOR, no false pass, no false refusal.
The two reports are beside this file, whole
(`PR-9299-review-first.md`, `PR-9299-review-second.md`); read both.
"First"/"second" are dispatch order and nothing else. Where this file
and a report differ, this file rules; where a report shows something
this file misses, tell me rather than drop it.

`docs/prompts/implementer-discipline.md` binds as before (foreground
only; a job that outlives 600 s goes `setsid`-detached and is polled in
the foreground; hosted CI is the verification of record; poll it in the
foreground and report in the same turn). Do not edit existing `work/`
files and do not post on GitHub; new items you file are yours to add.
Push as you go. When you are done, report: what changed per item below,
what you did not do and why, the hit list of the sweep in F6, the items
you filed, and the head.

## Taken (do these)

**F1. A refusal says where, truly, at every scale the read accepts.**
Both reviews show a wrong report at subnormal scale: crossing boxes
scaled by 1.12e-44 refused with `at` eighteen orders off the mesh; 50
of 12,000 soups at 2^-149 reporting `Side 0/0` or `1/1` where the
unscaled mesh reports winding 2 or −1. Cause as both traced it:
`Iv::enclosing` clamps magnitudes under 1e-290, `HPoint::estimate`
divides midpoints, and `held_by` culls candidates by a box about that
float with `v.abs() * 1e-6 + 1e-200`. Wanted, as a final state:
- no float chooses a candidate set except through an enclosure whose
  soundness is argued where it is used. Cull by the point's enclosure,
  or by something else sound by construction, not by a midpoint and a
  slack;
- `at`, `stack`/`tris` and `line_failure` are right at subnormal scale,
  with a row from each review's demonstration;
- the constants `1e-12`, `1e300`, `1e-290`, `1e-289`, `1e-6`, `1e-200`
  are named, and whatever relation between them the argument needs is
  written at the site or made unnecessary;
- `estimate`'s doc says what it is used for; the refusal's doc says
  `at` is a float reading of an exact point.
The verdict path was sound in both reviews' reading; keep it so, and
say in the report whether the change touched it.

**F2. The avoidable cost goes; the rest is stated and filed.** Both
reviews measured quadratic shapes: time through a pole fan (8,000-fan
57 s), time and MEMORY along one line (4,000 wedges about one edge
killed at 15 GB), and time in the number of components (1,331 cubes
15 s).
- Fix what is only a scan: `seen.contains`, `tris.contains`,
  `skip.contains`, `solids.contains` inside loops, and `count` walking
  every live triangle beside a tree the struct already holds. Re-take
  the components and fan timings after, and report before/after.
- For what remains quadratic by the method (contacts along one line or
  through one point), say in `solid.rs`'s module doc what the cost is a
  function of, and file ONE item for it with both reviews' figures and
  your after-figures: `python3 scripts/work.py new <name> --kind issue
  --title "..." --program tesslane`, priced and banded by `work/README.md`
  (an out-of-memory kill on the export door is not a typed refusal; say
  that in the item).

**F3. One box tree.** `bounds/bvh.rs` duplicates `crates/bvh` (both
reviews). Use `crates/bvh` through a direct dependency and delete the
copy. If it cannot serve (built over a subset, no query site, NaN
poison), extend `crates/bvh` rather than keep a second tree, and say
what you added.

**F4. The exact arithmetic's second home is disclosed and filed, not
rebuilt here.** `arith::Dy` is a fifth BigInt dyadic and the first
shipped one (`geom-brep/src/exact_dyadic.rs`, `geom-core/src/test_support.rs`,
`topo/src/props.rs`, `topo/src/props/quad_lane.rs`); `Iv` stands beside
`interval-transcendentals/src/round.rs` and `geom_core::Interval`;
`pred::line_side`/`orient` beside `geom_core::exact::line_side` /
`triple_product`. Moving these is cross-crate work this PR should not
seed. Do: evaluate each existing home honestly (one paragraph each:
could it serve, what is missing), put that in the PR-body material you
report to me, and file ONE item, P1 (two implementations of one
underlying logic), on the slate `work.py territory --files -` names for
geom-core, saying where the shared home should be and what each copy
needs from it. Where an existing home CAN serve with no cross-crate
change, use it now.

**F5. Inside the unit.**
- the `class` closure written twice (`solid.rs` ~567 and ~914), and
  `wedges`' comparator against `before_in_turn`: one order, one home;
- `o2` and the inside/separated tests re-made in `coplanar` and
  `overlap`; `holds` against the `flat` closure: one containment, or
  say why two (closed against open);
- `along_diff` and `cross_held` move to `pred.rs`;
- `Along::Interior(Box<([LinePt; 2], [P; 3])>)` gets named fields;
- `bounds.rs` `unwrap_or(u32::MAX)` and `arith.rs` `unwrap_or(0)`
  become loud (`unreachable!` with the reason), as the rest of the file is;
- `pncad-py/src/py/mesh.rs` ~230: `filter_map(position(..))` silently
  drops a face with no patch. Make it loud;
- the search for a class point "on no other triangle" (`solid.rs` ~775):
  both reviews' mutant weakening it survives every row and 1,500 fuzzed
  soups, and one review argues it is equivalent given the wedge check.
  Either remove it with that argument written, or add the row on which
  it matters. Say which.

**F6. The old understanding is a class; sweep it.** The retired premise
is "a positive signed volume shows the winding is outward, so the mesh
can be exported". Sweep for the SHAPE (signed volume used as an
orientation or export pre-flight; prose saying the writers take a
`Mesh`; guide text showing an STL door with no word of the refusal) and
report the hit list with one disposition per hit. The reviews' hits, to
start from: `docs/GUIDE.md` ~926; `pncad-py/src/py/mesh.rs` ~397;
`pncad.pyi` ~6058; `docs/guide/meshing.md` ~190 and ~205–250;
`docs/guide/fail-loud.md` ~538–573; `pncad/src/export.rs` ~21;
`stl/src/lib.rs` ~179; `crates/mesh/src/trimmed.rs` ~5006;
`crates/stl/examples/export_acceptance.rs` ~46;
`demos/tour/src/lib.rs` ~570; `demos/wild/src/main.rs` ~240;
`docs/renders/band-2026-11/scenes.rs` ~149 (no longer compiles; fix it
or say why it is outside every build); stale counts at
`pncad-py/src/tags.rs` ~441 and `errors.rs` ~856. Also
`pncad-py/src/tags.rs` ~25 and ~442 and `py/mesh.rs` ~198, where "the
boundary's own" means the language boundary beside the new
`boundary_failure_tag`: one of the two needs another word. Say what
your pattern could not match and look there too.

**F7. Sentences that are false.**
- `bounds.rs` `# Errors`: not "the first solid in patch order" (the
  index and finiteness sweep covers every patch first; a bad index in
  solid 2 pre-empts solid 1's failure) and not "the least unbalanced
  edge" (it is the least coordinate-id pair). Say what happens,
  including that the failure named follows triangle order.
- `validate.rs` ~310–314 and `reach_probes.rs` ~182, ~257: "the bound
  admits any mesh at all, one turned inside out included" is false;
  `|got − V| ≤ δ·area` admits an inside-out mesh only once δ·area ≥ 2V.
- `Bounds`' doc says exactly what the type proves: this mesh, as given,
  was read. `Mesh::chordal` and `FacePatch::solid` are public, so it
  does not prove δ as asked or solids as the body's.
- which arms carry the "a finer δ may separate the faces" sentence:
  one review reads it on the three geometric arms only, the other on
  `Edge`, which a mesh closed by index cannot reach by narrowing. The
  clause is the authority; make code, Display and pncad-py agree with
  it (pncad-py sets `chordal` on the two corrupt-mesh arms whose
  Display names no δ) and say what you found.
- `stl/src/lib.rs` `compile_fail` doctest carries its error code.

**F8. Rows.**
- `reach_probes::geometry_reading`: a branch that could go red was
  replaced by `stood_down`. Put an assertion that can go red there
  (`check_volume`'s band still fails an inside-out mesh while
  δ·area < 2V, or the read itself), and say which and why.
- `snowman.rs` ~1549–1579: the two remaining cells assert the read's
  answer, not discard it; the row's name says what it now asserts. This
  row ran 0.24–0.39 s raw on hosted runs (0.196 scaled): with the added
  reads, put it in `.config/nextest.toml`'s `ci` slow filter in this PR
  unless its scaled reading stays clear of 0.25 s, and say the reading.
- new rows, each one a mutant of the reviews' that survived or was
  caught by a single row: a crossing that only the exact arm decides,
  at mesh level (midpoint decision; no outward widening; the product
  floor); −0 against +0 matching; a cavity that passes; two components
  of one solid sharing an area of a plane, refused as `Side`; winding 2
  as well as −1 through the stl families (`refused_crossing` accepts
  only −1); which arm is reported when `Winding` and `Side` both fail;
  a collinear triangle of three distinct coordinates through a writer
  (the read passes it; pin what the writer then does);
- two touching components whose touch f32 narrowing turns into a real
  crossing (two grid tetrahedra touching at scale 1 overlap by 4e-9 at
  scale 0.1): pin what the read says, and file ONE item for it on this
  program's slate, since the clause's sentence about narrowing does not
  cover a touch becoming a crossing and the refusal's tail is not true
  of it. Do not change the clause.
- a differential row: one review's oracle is exact (i128 on integer
  grids, no shared code with the read) and found nothing in 27,000
  soups × 8 reads. I have asked for it to be pushed to
  `tesslane/review-boundary-oracle-first`. If it is there when you
  reach this, add it as a seeded counterexample search under
  `CAD_FUZZ_EFFORT` (implementer-discipline §8: logs its seed, env
  replay, `gated_to!`), at a count that keeps it in the fast set or
  else in the slow filter. If it is not there, say so and go on.

## Argued down (do not do)

- The `unreachable!`s that carry the proof's steps stay: a step failing
  is a defect in the read, and a typed refusal there would tell a user
  their mesh is at fault. Both reviews checked the bounds behind them
  and none fired in 467,000 soups.
- Empty meshes passing, and the writers' `DegenerateTriangle` being
  decided on f64 while the read is on f32: not changed here. I add both
  reviews' evidence to `work/export/stl-writes-a-solid-for-a-mesh-with-no-triangles.md`
  at state-sync; file the f64/f32 split as ONE new item on export's
  slate if no row there covers it (grep first).
- Python `StlError`'s seventeen optional fields: noted, no change.

## Not yours

- `gate ok` is red on the frozen head for two rows neither review
  traced to this unit (the football row at ε 1e-12; the prose census
  naming `geom/src/curves/one_foot.rs`). Bring main in before your last
  push and say what the gate shows on your head.
- The tracker row and the log are mine, at state-sync, after you report.
