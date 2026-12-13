# Designer brief: where a searched crossing's root stands at f64 when the root is ill-conditioned

Read `docs/prompts/designer.md` in full first; it binds you. This brief states
a problem, not its answers. Work read-only: do not build, push or comment
anywhere. Where a measurement would decide something, name it in "For the
orchestrator" rather than running it. The tree is `/home/user/cad`. Main is
`origin/main`. The PR is `origin/scalar/the-composite-states-its-enclosure`,
frozen head `4c9c76dfddd8e5600e7020c5236ff764ce374d35`. Read it with
`git show <rev>:<path>` and `git diff origin/main...4c9c76dfdd`.

## What happened

PR 9147 builds `[ev]` PR 8145's ruling for the ring composite (a spline
curve walked against an implicit carrier:
`crates/geom-brep/src/curve_face/composite/walk.rs`). Its search now states a
bracket, two parameters it proved lie on opposite sides, as the crossing's
enclosure. The storing door admits the stored root only inside that bracket,
and readers read the crossing through it (`Place::decide_each` and
`decide_every` in `curve_face/cross.rs`; topo's `face_reading.rs`,
`joined_on_face`). The PR deletes the composite's earlier reach, a lever
read off the band. At `Interval` the bracket holds the model's exact root:
two independent reviews checked this with exact-rational oracles. At `f64`
the bracket closes on one or two adjacent floats and its reach is about
zero. The PR reads that through DESIGN `[simple.conditioned]` (an `f64`
value is treated as a real number), and files a P3 wording row.

## The evidence (measured by one review against an exact-rational oracle of the model's stored data)

At `f64`, the distance from the stored root to the model's exact root, in
zero bands, with the PR's stated reach:

| run ε | carrier | sine of the crossing | distance | stated reach |
|---|---|---|---|---|
| 1e-12 | cylinder, radius 1 km | 1e-3 | 55.9 bands | 0 to 3e-17 m |
| 1e-12 | cylinder, radius 1 km | 1e-2 | 5.09 bands | ≈ 0 |
| 1e-12 | torus 100 × 0.1 | 1e-3 | 5.18 bands | ≈ 0 |
| default | sphere, radius 1 km | 1e-3 | 0.0988 band | ≈ 0 |
| default | cylinder or sphere, 1 km | 1e-4 | 0.727 band | ≈ 0 |
| default | cylinder or sphere, 1 km | 1e-5 | 5.4 bands | 0 |

On main, the same cylinder at ε 1e-12 stood 16.3 bands off, but with a reach
of 1.0e-9 m (1000 bands), which covered it. That review's reading of the
consequence: a trim edge within one zero of the stored point reads `OnEdge`
"for every candidate" while the model's root is several escalations to one
side. This is shown by the distance and the readers' own rule; no body was
built.

The other review, on fixtures at the default ε with sines of at least 1e-3,
bounded the miss at about 0.06 band. It held the PR's reading: under
`[simple.conditioned]` the f64 bracket is the real-number reading, and
nothing waits on Ev. Both measurements stand; they cover different ranges.

## The question

What should a searched crossing state at `f64` about where its root stands,
when the root is ill-conditioned (the crossing is shallow, or the carrier is
large against the band)? And what do the readers and the storing door then do
with that? The composite is the case in hand. Every other crossing that
places a root by a search or a closed form is evidence of the class, and in
scope if the answer is a class answer. So is whether PR 9147 may merge before
your answer is built. If that is only sequencing, say so.

## Where to look (pointers, not answers)

- DESIGN `[simple.conditioned]` (`docs/DESIGN.md`) and the whole of
  `crates/geom-core/README.md`, "Float rounding".
- DL5.2 and DL5.3 in the geom-brep or geom-core README design pages (grep
  `DL5.2`), with PR 8145's body and `evgunter`'s comments on it, and PR 9134.
- How other crossings place a shallow root today: the conic doors' root
  slack (`crates/geom-brep/src/curve_face/conic_quadric.rs` module docs;
  `circle_torus.rs`, `line_quadric.rs`, `circle_roots.rs`), and
  `work/germ/circle-torus-certifies-shallow-roots-off-by-more-than-the-band.md`
  (closed P0, PR 4357).
- Work in flight on the same ground, owned by another program (ONEROUND):
  `work/oneround/site-rounding-charges-owed-a-re-posing.md`,
  `work/oneround/a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol.md`,
  `work/oneround/a-conics-walk-against-a-torus-a-sphere-or-a-wall-reads-its-distance-from-the-surface.md`,
  and the open `[ev]` PR 9001 (its body and comments; Ev has not answered
  it). Also `editor-core`'s `mate::value::past_rounding_reach` and
  `geom_core::tolerance::rounding_reach`.
- The readers: `Place`, `Each`, `decide_each`, `decide_every`
  (`curve_face/cross.rs` at the PR head); topo `face_reading.rs`; the storing
  door (`curve_face/store.rs`, `certify.rs`'s composite arm).
- Units stacked on the PR that read its f64 bracket: branches
  `scalar/a-legs-section-side-reads-every-candidate` and
  `scalar/the-door-takes-the-enclosure` (in flight; read only what helps).

## Deliver

The report `docs/prompts/designer.md` §5 describes (`## For Ev`, then `## For
the orchestrator`, ≤150 lines), as your final message. Write no file.
