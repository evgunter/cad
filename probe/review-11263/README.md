# Review of PR 11263: probes (never merged)

- `crates/sweep/examples/ring_hunt.rs <family> <from> <to> [orders]`: one line
  per Boolean, and `VOLBAD` where the six volumes of a pair do not agree
  (U + I = A + B, and so on). Families: `arcplug` (frames and plugs with arcs
  for sides), `corners` (pieces of a grid that touch at corners), `tilt` (lumps
  cut through their own corners), `holes` (holes in both plates), `tubes`
  (tubes and forks through a cylinder, a ball, a cone and a torus). On main,
  empty the body of `arm`.
  - `REVIEW_SHOW=1` prints each profile, `REVIEW_VOL=<tag end>` a volume,
    `REVIEW_ARM=<tag end>:<n>` turns the join's list of that one step.
  - `arcplug 48 49`: a plug of arcs alone refuses `RingHomingAmbiguous`.
  - `holes 139 140`, `210 211`, `759 760`: `EdgeInFace { gap: Shared }`, which
    main builds. `holes 195 196`: `CoincidentShell`, which main builds.
- `REVIEW_M=<switch>` in `chord_join.rs`, `loop_side.rs` and `join.rs`:
  `outplaced`, `facefirst`, `faceout`, `firstpartner`, `pendingplaced`,
  `openout`, `flipseg`, `openmid`, `vband`, `allfaces`, `chordmid`, `nokeep`.
- `crates/sweep/examples/ring_box.rs <half width>`: the flush frame and plug
  over a box of one length, against four members.
- `crates/sweep/examples/ring_reader.rs` (and `loop_side::tests::review_a_box_answers_as_every_member`): the one reader over
  drawn boxes of margins, against drawn members.
- `cmp.py`, `first.py`: `<family>.<from>.m` (main) against `.h` (head).
- `REVIEW_ORDER="<tag end> <op>:<order>"` joins one operation in one order, and
  `REVIEW_M=trace` prints each division's rings and segments.
  `ring_hunt arcplug 4 5` with
  `REVIEW_ORDER="4/pab Union:16,6,7,18,9,5,19,11,10,0,14,17,12,8,13,20,15,3,2,1,4"`
  refuses `RingHomingAmbiguous`, and builds with `REVIEW_M=allfaces`.
- `crates/sweep/examples/seam_wedge.rs [all]`: a drilled ball less a wedge with a
  side on its seam, `all` in every turn of the join's list. With debug
  assertions the holes `near` and `in` panic in `ring_in_face`. For main at
  1a06ae75cf take out the two `join_segments_in_order` lines.
- `crates/sweep/examples/ball32.rs`: ball 32 at all 16 pairs of first corners.

## The second read, at 32bc56d313

This tree is that head with new switches; those listed above are at b55b6dbb84.
- `REVIEW_M=audit` prints at each division whether every point of a ring says
  one side, whether the middle of each segment to come agrees with where its
  ends went, and what each group reaches: `AUDITBAD` where two part.
- `flipgroup`, `flipreach`: a group put on the other side, by its middles or by
  a placed ring. `third`: an end on a third face counts. `bothold`: a group that
  reaches both pieces stays.
- Fresh seeds against main at 3dffda8e3f: `arcplug`, `corners`, `tilt`, `holes`
  5000 to 5900. Lost: `holes` 5015, 5071, 5572, 5617, 5737, 5807, 5838, 5886 and
  `tilt` 5158, each `EdgeInFace`.
- `ring_reader` and `ball32` are of the first read (`ring_reader` copies a
  function that is gone).
- `crates/sweep/examples/lip.rs`: the thin lip of `verbs_shell`, whose refusal names another edge than on main, since its block is a union.
