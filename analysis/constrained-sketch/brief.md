# The problem: how a person sketches by constraints and dimensions

You are one of several designers given this same statement. Read
`docs/prompts/designer.md` in full first; it binds you. The checkout is
`/home/user/cad` (read only for you: write nothing in it, and change no
branch). Do not look at `origin/analysis/*` branches, at
`docs/DESIGN-FORK-LOG.md`, or at any other designer's directory.

## What needs deciding

A person cannot say "these two are parallel", "this is tangent", "these
are equal", "this is 20 mm" of a sketch and have the rest follow. A
profile is a chain of steps, each a closed form over typed numbers
(`docs/PATHS-DESIGN.md`), and that algebra solves nothing, by design.
What should this kernel's answer be, as a final state? It has to cover:

1. What the document stores when a sketch is authored by relations and
   dimensions, and how that relates to a profile written as steps.
2. How it meets variables, the names of a sketch's pieces, expressions,
   and the lanes that evaluate at other scalars. Which of several
   solutions an edit keeps.
3. What does the solving, and where it stands relative to the certified
   core.
4. What a person is told when a sketch is under-, over- or degenerately
   constrained.
5. What the GUI's first useful version is, and what waits.
6. What a person writes in Python (and Rust).

Question 1 shapes the rest. If you think these are the wrong questions,
or that some are already settled or need no answer from Ev, say so.

## Why now

A survey of what stands between the kernel and everyday use put this
second. Ev asked for the track. The tracker disagrees with itself about
the need: our row is P1, and two older rows about the same gap are P2,
saying "nobody is known to need it yet". Weigh that.

## Where to look

- `work/sketching/how-a-person-sketches-by-constraints-and-dimensions.md`:
  the row. Its lists of possibilities, and DESIGN's "leading answer",
  are what somebody wrote down once, and no menu.
- `docs/DESIGN.md`: the principles; `[recipe]`, `[recipe.forms]`,
  `[variables]`, `[variables.poses]`, `[placement]`, `[assertions]`,
  `[coincidence.structural]`, `[determinism]`, `[identity]`; Band 2; and
  `[open.sketch-solver]`.
- `docs/PATHS-DESIGN.md`, and `crates/profile/README.md`.
- `crates/editor-core/README.md`, W1 to W9: a *ratified* witness
  mechanism for constrained sketches, which the row does not mention. Only
  the document's side of it exists (`crates/editor-core/src/witness.rs`),
  and nothing produces or reads one. It is text to question like any
  other: check its provenance.
- `crates/editor-core/VARIABLES.md` and `ASSEMBLY.md` (how mates place
  parts, with no witness).
- `crates/viewer/GUI-DESIGN.md` (G2 and G4), and
  `crates/viewer/src/sketch.rs` and `src/pane/profile.rs` (what a person
  has today; large files, so skim).
- `work/doctail/a-sketch-has-no-constraint-solver.md`,
  `work/doors/the-viewer-has-no-sketcher.md`, `work/refs/S40.md`,
  `work/msolve/mates-that-need-a-numerical-solve-refuse.md`, and
  `work/selfref/`, `work/repeat/`, `work/faceloop/`, whose tracks are
  changing the profile now.
- How sketchers elsewhere behave is fair evidence. Say what you know from
  memory and what you looked up.

A separate lane is measuring solvers on real sketches at the same time.
You will get its numbers in a later round, so name what you would want
measured and what each outcome would change, and do not benchmark.

## The report

At most 150 lines, by `docs/prompts/designer.md` §5, written to the file
your dispatcher names. Include at least two worked examples carried all
the way through (what the person does, what is stored, what an edit
upstream then does): a rounded slot or bracket dimensioned from its edges,
and a sketch with two solutions where a dimension change could flip it.
End with what you were missing. Your final message is a 10-line summary
and the path.
