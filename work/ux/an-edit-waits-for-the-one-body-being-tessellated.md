---
id: an-edit-waits-for-the-one-body-being-tessellated
kind: issue
title: An edit during one long tessellation is drawn once that has ended
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-cheap-result-waits-for-the-slow-one-beside-it]
---


## What a person sees

After an edit of a body with many triangles, a second edit made while that body is tessellated is
drawn only when the tessellation has ended, however small the body that it changes. The wait is what
is left of the tessellation. Of a plate with round holes beside a plain block (release build, 4
cores, single runs):

| Holes | Triangles | The plate's tessellation | The block's own picture |
|---|---|---|---|
| 400 | 197,000 | 0.9 s | 16 ms |
| 400 | 491,000 | 2.7 s | 22 ms |
| 400 | 978,000 | 7.3 s | 31 ms |
| 900 | 990,000 | 8.6 s | 49 ms |

The last two are near the budget of a million triangles that an opening keeps to.

## Why it is P2

It takes two edits, the second within the tessellation of the first, and the first of a body with
hundreds of thousands of triangles. An edit of the block alone does not wait: the plate's mesh is
kept. Nor does one made while the plate is still evaluated, since what is cheap is handed out before
what is long to tessellate. For a plate of 200,000 triangles the longest wait is under a second.

It is not small near the budget. If documents of that size are found to be common, this is a P1.

## Where it is

`crates/viewer/src/pickindex.rs`, `PickIndex::build_in_steps`, asks whether it is given up between
two bodies and not within one, and `crates/viewer/src/evalseam.rs`, `ThreadIndexer`, has one worker.

## What would help

Asking within a body, between its faces: what was tessellated of it is lost, unless the kept meshes
are by face. Or a second worker for what is short, beside the long one.

## Read 2026-12-26 (nothing run)

Would asking within a body cure it? Not alone. The question that
`PickIndex::build_in_steps` asks between bodies is `Steps::given_up`
(`crates/viewer/src/evalseam.rs`), and it answers yes only where the picture
wanted is another state of the *same* run (`PictureKey::same_run`: one
generation, tessellation and shows). A second edit makes a new generation, so
the build of the first is not given up between its bodies either, and
`ThreadIndexer::submit` says so: the build the worker holds "runs to
completion".

That is on purpose: the comment on `given_up` says that a drag has a new run
at every step, and would never be drawn. So a cure by asking also has to
change that rule, with something that keeps a drag drawn. The second worker
does not touch it, but the memo of kept meshes lives on the one worker's
thread (`ThreadIndexer::spawn`), and would have to be shared.
