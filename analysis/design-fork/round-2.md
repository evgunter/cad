# Round 2: one statement to sign, and one picture

Your round 1 answers are `A2.md` and `B2.md` here. You now give the same
answer, and each of you corrected your own first report. This round checks that
it is the same, down to the details.

## The statement

1. **While something is computing a node's new body, its place shows the newest
   body that node has finished**, faded and named. It ends by itself.
2. The mark follows the **age of what is drawn**, after a glance (0.2 s today).
   A body that trails a drag by 50 ms is not marked.
3. **A node with no earlier body, or that nobody is computing (failed,
   stopped), is drawn by its inputs**, as today.
4. **What is held is a picture**: triangles and a node, in a type of its own in
   the display layer, in neither the evaluation, the run in progress nor the
   pick index's parts. No name or key can be read off it.
5. Four places know about it: the drawing; the ray, which it blocks, and which
   refuses, naming the node; zoom to fit; captions with hide and show.
6. **A tool's pick on a running node refuses, naming the node**, whether its
   place shows a held picture or its inputs. Selecting it with no tool open
   works.
7. A result that finishes while a newer edit waits is shown, since it is the
   newest one that the node finished. (Today a superseded run is dropped.)
8. A node starts as soon as its inputs are in. The viewer runs one node at a
   time today (`parallel: false`), so a cheap node waits for every slow one
   ahead of it.
9. A key is known when the node's inputs are in, and not before.

## What is left open between you

**What the edit changed, drawn over the held picture as lines.** B wants it in
the answer. A would file it as a row, to be judged in the app, and not hold up
the fork.

## What to send (30 lines at most)

- **Both:** sign each point by its number, or say what is wrong with it. On 1
  and 7: how does point 7 fit with a run that is stopped at the next edit?
  Which runs finish, and which stop?
- **B:** the picture that you say does not exist yet: the plate with 36 holes,
  its old body faded and named, with and without the changed circles over it,
  and the three copies the same way. A mock-up by any means will do. Push it to
  your scratch branch.
- **A:** look at `scratch-pictures/beside-four.png` on
  `scratch/designer-b-beside` (55831ec94). Do the three vanishing copies
  change anything that you wrote about a node with **no** earlier body? Then
  say what you would lose if the lines came in the first version.
