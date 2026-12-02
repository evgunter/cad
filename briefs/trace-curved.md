# EMBEDCHART — trace what a curved row is missing (trace lane brief)

You are a **trace lane** for EMBEDCHART. You change no production code
that lands. Your deliverable is the reading that is missing — named,
located and sized — for one P0 row, so the orchestrator can cut the
unit that builds it (or put a design question to designers) without a
second trace.

Read first, in full: `docs/prompts/implementer-discipline.md` (its
verification, local-run and shared-box rules bind you; §3, §4 and §8
mostly do not apply), `docs/prompts/designer.md` §1 and §3 (how to
question the framing and find the semantics; you are not writing a
designer's report, but the same stance applies), `CLAUDE.md`,
`work/embedchart/program.md`, your row (whole body, including its
2026-12-02 re-measure section), and the module docs of
`crates/topo/src/injective.rs`.

## The re-measure you start from

`measure/remeasure-main-b.md` on `origin/embedchart/remeasure-main-b`
(main) and `measure/remeasure-stuck-b.md` on
`origin/embedchart/remeasure-stuck-b` (EMBED's stuck-typing head): per
witness, its exits, with the harness that took them (the census door
`TMP_GATE`, the departure trace `TMP_TRACE` / `TMP_TRACE_ALL`, per-site
stamps, and on main-b a note naming an unread corner's edges: carrier,
chart image, shared). Port what you need onto your tree as
`MEASUREMENT ONLY:` commits.

## What to answer

For a representative witness of each distinct shape in your row
(several tests per shape where they differ in any way that might
matter; say how you chose):

1. **The exit on your tree**, and whether it is the row's cause.
2. **What the face is, near the refused cell**: the edges meeting
   there, their carriers and their chart images, what each face's
   presentation says, and what is true geometrically (are the two faces
   apart near the corner, tangent, at an angle; how far apart at the
   cell's scale).
3. **What reading would certify it**: what quantity it would read, on
   which chart, what makes it sound (what it must check so it cannot
   certify a crossing), and where it belongs (an extension of an
   existing reading — name it — or a new one). Where an existing
   reading on a plane or a non-periodic chart already does this, say
   exactly what stops it on yours (periodicity, the image's kind, a
   missing carrier, the scalar).
4. **Whether the shapes are one class or several**, with counts, and
   which witnesses each would turn.
5. **Any design question**: two defensible readings that would certify
   different things, or a ratified clause (`docs/DESIGN.md`, a crate
   README's design page) in the way. State it as a problem, not as a
   choice of answers.

Do not build the reading. A probe that checks a hypothesis (a mutant, a
printed quantity, a throwaway reading on the `MEASUREMENT ONLY` branch
to see whether it turns a witness) is in scope, and is reported as a
probe.

## Mechanics

As `briefs/trace-then-fix-common.md`'s Mechanics (same branch), except
that you open no PR: push your probes and your results file
`measure/<your lane>.md` to your branch, after each finding. The OOM
note there binds: dev profile at opt-level 1 for the `all` crates.

## The report

≤150 lines, your final message: per shape, the answers to 1–4 with
counts and confidence (`sure` / `likely` / `unsure`); then 5; then the
branch and the sha of your results file, and total wall time.
