# The problem

The kernel writes a finished body to a STEP file and can read files back,
its own and other programs'. A file can hold several solids: the parts of
an assembly, or the several pieces of one part. A cut can also leave two
pieces that touch. When such a file is read, the importer builds each solid,
puts them into one body, and has the kernel examine what lies *between*
them: where two of them touch, where they overlap, and where the kernel has
no way to look. Today any outcome other than a touch that it can record, or
nothing, refuses the whole file.

What a file with several solids gives, on main:

| The file | Import |
|---|---|
| two blocks sharing an edge, part of an edge, or a corner | comes back, the touch recorded |
| a rod cut in two by a rod of its own radius: two halves touching at two points | refuses |
| two rods side by side; a rod resting on a block | refuses |
| two blocks 3 ε apart | refuses (at 30 ε it comes back) |
| two blocks that overlap | refuses |

The first three refused bodies are built, exported and accepted by the
kernel itself. An assembly made natively with such meetings is also
accepted, with what was found reported beside it (`docs/DESIGN.md`,
`[assertions]`, "The at-rest census is each ⊔'s door"). At least five public
third-party assemblies refuse at the same place.

**The question.** What should become of a file in which the kernel finds
something, or cannot tell, between two of its solids? Say what the result
is, what a person or a program that imported it is told, what later
operations and a saved document may rely on, and what still refuses and why.
Say what it means for the promise that a body we export comes back as it was,
its records included.

# Where to look

- `docs/DESIGN.md`: `[import]` (all of it, with `[import.document]` and
  `[import.revision]`), `[assertions]`, `[coincidence]`, `[assemblies]`,
  `[tolerance.boundary]`, `[loud-failure]`, `[topology.tiers]`,
  `[intrinsic.no-guess]`.
- `crates/step-import/src/lib.rs`: the module docs, `gate3`,
  `gate3_findings`, `StepImport`; `crates/topo`: `finish_assembled`,
  `record_at_rest`, the census.
- The rows: `work/importgate/a-pressed-assembly-we-export-is-refused-at-import.md`,
  `work/importgate/dm1s-touching-instances-refuse-at-the-aggregate-gate-unrecorded.md`,
  `work/export/a-document-cannot-hold-an-imported-body.md`, and
  `work/importgate/a-rod-cut-by-a-rod-of-its-own-radius-does-not-re-import-its-pieces-touch-at-points.md`
  (on branch `importgate/marched-results`:
  `git show origin/importgate/marched-results:<path>`).
- Who consumes an import: `crates/pncad`, `crates/pncad-py`,
  `crates/editor-core`, the viewer.
- Recent rulings nearby: PRs 9881, 10783, 11360 (their bodies and Ev's
  comments, by `gh api repos/evgunter/cad/pulls/N` and
  `.../issues/N/comments`).
