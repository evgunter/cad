# The problem: a drawn leg that meets a line at a shallow angle

Read `docs/prompts/designer.md` in full first; it binds you. You design an
answer; you build nothing and edit nothing in the tree.

**Where to look.** Two trees, neither to be changed:
- `/home/user/cad`: main as of 2026-12-25, with the tracker (`work/`), and the
  current `docs/DESIGN.md` and crate READMEs. Read design text here.
- `/root/.local/share/cad-work/lever/shallow`: PR 11210's first head with its
  reviewer's probes (`git log`, `git diff origin/main...HEAD`). The code is
  `crates/editor-core/src/trace.rs`, `reach` and `ray_to`.

**What is wrong.** Read
`/home/user/cad/work/lever/a-shallow-drawn-legs-end-is-fixed-only-as-well-as-its-pen.md`
in full: it has the measured cases. In short, a sketch step that says "go
along this heading until you meet that line" ends at a quotient by the rate at
which the heading crosses the line. Where the angle is shallow, rounding in
the pen or in the heading, of about 1e-13 m, comes out at the end multiplied
by one over that rate. Main says something false of some of these legs,
builds others exactly, and builds others far more than ε from the corner that
the written numbers give, without a word.

**What needs deciding.**
1. What a document promises of the place of such a corner, and so when a step
   may build it, when it has to refuse, and what it tells the author.
2. What that rule is a case of, and who else is under it. List the readers
   yourself, in `editor-core`, `profile`, `geom-core`, `topo` and `sweep`:
   other steps that end at a meeting, a fillet's trims, a turn, a point
   computed from a chain of others.
3. What the same document does at `f64` and at `Interval`, and how the two
   agree or are allowed to differ.
4. Which ratified text your answer keeps, contradicts or shows to disagree
   with itself, and the text that you would write in its place.
   `crates/geom-core/README.md` has the most of it ("Float rounding", with
   "Re-posing, never charging", "Stored lengths" and "No site holds a rounding
   bound"; "Levers and extents").

**Bounds that Ev has already set.** Nothing at `f64` holds, combines or
decides a rounding bound (PR 8299). A class of drawings that newly refuses
goes to Ev if someone would draw it naturally (PR 8299). A lever is read from
the geometry that its verdict is used over (PR 7141). All of it is open to
challenge under section 2 of `designer.md`.

Check the numbers that you lean on. Small programs of your own outside both
trees are fine; a build of the kernel is slow, and is not expected.

**Report** as `designer.md` section 5 asks, at most 150 lines, as your final
message. Do not name your model anywhere in it. Work through at least these:
0.1 m rising 10 µm; a canal bed at 1:5000 over 900 m; the 1 m leg at slope
1e-6 whose pen came back from 900 m; a leg onto a drawn or a traced line at
slope 1e-6; and a case of your own where your answer is least comfortable. Do
not read any branch under `analysis/`, nor `docs/DESIGN-FORK-LOG.md`, nor the
comments of PR 11210.
