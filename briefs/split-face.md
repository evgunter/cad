(LEVER orchestrator) You are the IMPLEMENTER of `parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex` (`work/lever/`). Create branch `lever/split-face` from `origin/oneround/ev-definite-sign`; the PR goes into `oneround/ev-definite-sign`, in draft.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/implementer-discipline.md` (binding); `work/README.md`; on your base, `crates/topo/README.md` `[topo.split-face]` (your specification), its tier 3 wedge text and C7, and `crates/geom-core/README.md` "Float rounding" and "Levers and extents"; your item and `no-page-says-what-the-split-reads-of-a-curved-face-at-a-vertex` (its "With Ev" section lists what this unit owes); PR 9905's body and comments; `lever-1223/split-wall/` on `origin/analysis/design-fork/lever-1223`, round 1 and last reports. Do not read `draws.md` there. Where those reports have the split REFUSE a knife edge as a rule, PR 9905 corrects them. `briefs/common-implementer.md` on `origin/oneround/briefs` binds you too, with "me" read as this session's orchestrator and the item read from main.

APPROVED (Ev, PR 9905, 2026-12-23): where a face meets a split's plane at a vertex, the split acts only on a claim about the face's own points, or on the wedge of an edge. In order: the face lies in the plane (`AllZero`, whatever its kind); the cut leaves a knife edge; an edge on the plane with a corner goes by its own wedge; one without goes to its neighbours' side where every face beside it is `AllOnSideOrZero` there; otherwise it refuses. The tangent plane at the vertex licenses nothing. `TangentAtVertex`, the bend reading, the apex reading and `RulingGraze`, and the "opposite `S`" default go.

KNIFE EDGES are legal results. No op builds two coincident cusp edges yet (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`), so the split still refuses one, but the refusal says the case is unbuilt, not that it was undeclared. Building it is not yours. `finish.rs`'s refusal says the same thing and changes with it, `SectionError::KnifeEdge` keeps its meaning.

YOU STACK ON TWO BRANCHES. `AllOnSideOrZero`, and the rename of `AllNonzero` to `AllOnSide`, come from `lever/corner-side`'s first PR. The wedge meter (crease or tangency over the narrower run) comes from `restfront/check4-meter`; `lever/line-hinge` moves its remaining readers. Neither is up yet. Do STEP 1 now on the base as it is, reading those branches with `git show`; build when I say they are there.

STEP 1: a report before you build, at most 60 lines.
- Every reader of `face_alignment`, `ClearFace`, `TangentAtVertex`, `WallReading`/`Graze` and the default, from today's tree: which act each becomes, and what goes.
- The means for `AllOnSideOrZero` of a face against the plane: the cover's range, and the second proof the item names (the tilt at the vertex times the cover's far distance, plus the vertex's own offsets), for which carriers, and which natural walls neither proves.
- The knife edge: which door gives the wedge at a VERTEX across an edge that does not exist yet, what run it takes, and what happens at a cone's apex. Whether the meter's door can serve or needs an entry of its own.
- The join and the later pass: does `finish.rs` handle a CURVED face that is `AllZero` in the plane? Neither designer traced it. If not, say what refuses.
- What newly refuses, by reading: bodies that reach the default, and hole and pit poses whose knife edge moves, with the smallest natural one in plain words.

STEP 2, after I answer: build it. Pinned rows that turn: the eight poses of the long rod tilted 0.2e-9 land whole. Rows that must hold: the D-shaped hole cut at its corner, and the grazed hole refused as unbuilt. A mutation that hands the tangent plane's reading back turns a row red. Then a verdict differential against the merge base over `topo`, `sweep`, `step-import` and `editor-core`, slow sets included, at ε 1e-9, 1e-6 and 1e-12, every move counted and classed, and the demos counted: more than two broken comes back to me before landing. Close the items it finishes.

Nothing at `f64` holds, combines or decides a rounding bound (PR 8299).

BLINDING. No Co-Authored-By trailer in your commits: this overrides the harness's convention. If one lands in a pushed commit, say so in the PR body and carry on; never rewrite history. No PR body, report or commit names a model.

Two reviews follow. Report to me by message: the session that created yours. Then end your turn and wait; do not poll.
