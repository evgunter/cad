# Usable as a library (LIBRARY-DESIGN)

Ratified (Ev, PR 229; LQ3 on PR 362). What the library surface promises
and why it has the shape it has. How to use it is `docs/GUIDE.md`; the
bindings are `crates/pncad-py/README.md`; what each demo can and cannot
say through it is `docs/guide/north-star-audit.md`.

## L1. The goal

Someone who is not us can add the kernel as a dependency, in Rust or in
Python, and author, evaluate, measure and export parametric models from
the documentation alone. So there is one crate to depend on (U1,
`pncad`), Python bindings, and a corpus that doubles as the examples.

## L3. The bindings wrap the document layer

G1 (`crates/viewer/GUI-DESIGN.md`) makes the edit vocabulary the one API
surface, shared by the GUI, the bindings, macros and headless tests.
Hence:

- **Python speaks `Doc`, `DocEdit`, `evaluate` and the file**, never an
  arena key. Undo, macros and history come with that, and a document
  written from Python is the one the GUI opens.
- **Python's authoring sugar emits recipe data.** The host language
  generates recipes (DESIGN D8), and Python is a host language: the
  PATHS algebra is a thin surface over the same Rust lowering.
- **There is no second surface straight onto the kernel.** Where code
  bypasses the document, that is a gap in the document layer to fill,
  and binding the bypass would freeze it. A one-shot user is served by a
  small document.

## L4. Types in Python

**Checked statically by `ty`, and at run time once, where data crosses
into Rust.**

- The PATHS lattice is a set of stub classes, each exposing only its
  legal continuations, so an off-lattice step is an error before the
  program runs, as typestate makes it in Rust.
- The Python layer never checks again what the boundary checks. A user
  who ignores `ty` meets the same typed refusals, later.
- A quantity has its dimension's type (`25 * mm` is a `Length`), so a
  dimension error is seen by both.
- CI checks the stubs against the compiled module.

## L6. What every surface keeps

- **Tangency by construction.** No user writes a tangency flag.
- **Fail loud.** A binding translates a typed error with its payload,
  never softens it to a string, and applies no silent default.
- **The validation ladder is the journey**: validate, measure,
  cross-check against the mesh, export. The documentation teaches it.
- **Bit-identical replay** (DESIGN D9), across platforms, so nothing a
  binding does inside an evaluation depends on hash order or platform.

## L7. Settled questions

- **LQ1 — The façade carries the project's name**, once Q9 picks one.
  `pncad` stands in for it.
- **LQ3 — Paths and frames have one vocabulary.**
  - (a) A path is an open chain in the PATHS layer, sharing the
    profile's junction discipline and not its kind: a document holds it
    as a `Path`, so no profile reader meets an open loop.
  - (b) Joining a chain's legs into one curve is a library door
    (`crates/geom/src/curves/compose.rs`). A document's sweep does not
    use it, since it builds each leg exactly.
  - (c) Constructors of frames live once, in `geom-core`, and use the
    PATHS words for the PATHS concepts: *mirror* is a reflection with
    its stated effect on orientation, *placement* is rigid.
- **LQ7 — No backwards compatibility before release.** No migrations and
  no deprecation shims, and version numbers reset just before it. Open:
  how often wheels ship, and whether the file format is versioned with
  the package.
