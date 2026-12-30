# Review of PR 12344 at `a7fb19b94dd`, against `f8bad2875f1`

- `gen.py parts 420 1 | edit 150 2 | shift 160 3 | lateral 0 1`: cuts by an
  assembly, by the union of its parts and by the list of them. `foot.txt`: a post
  and a bar of one radius, the post's foot and the bar's start varied.
- `unite.py`: each point's name by the assembly against the union's.
- `jump.py`: whether a name stands elsewhere after an edit.
- The harness, with `A` for an assembly, is `../cut-apart-12180/zn.rs`.
