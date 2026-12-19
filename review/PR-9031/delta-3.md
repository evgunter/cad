# PR 9031 — delta read 3

Frozen head `164193d64e49ff5b791b50379edc2c26eab35239` (main `289bf39827`
merged on lane tip `aa4cccb8ac`), reviewed detached. Scope: what changed
since `313142f4ce` and what it touches. PR thread re-read first and again
before writing: 0 comments, 0 review comments, no reviews.

## Verdict: APPROVE-WITH-FIXES

The ruling is implemented and its safety claim stands under attack: no
mint path I could reach stores a frame past 8u, the round trip stays
under the 32·u·D floor on every input I found, the re-pins are forced by
this change, every hosted red is main's, and the merge loses nothing.
What does not stand is the lane's account of *why* and *how tightly*:
the idempotence claim is false on two public mints, no row holds the
normalized `v`, the round trip's quoted worst is not the worst, and one
golden that moved is not reported. None is a wrong answer; each is a
claim in the body or the docs that a reader would rely on and that the
tree does not back.

## Findings

**M1 — MINOR, DEMONSTRATED, sure. The keep is not idempotent on
`gram_schmidt` or `quarter_turned_renormalized`.** Both still store a raw
`cross_of_orthonormal` third column at `f64`
(`crates/geom-core/src/linalg/rigid_motion.rs:2018`, `:1644`; the pass
normalized only `squared_square_to`, `:1469`). Over 40M draws each:
`gram_schmidt` stores exact Gram entries up to 9.720u, 5 frames past the
9u keep; `quarter_turned_renormalized` up to 9.535u, 15 past. Every one
of the 20 changes bits when measured again (`check_rigid(to_affine())`,
`compose(world)`). First `gram_schmidt` inputs:
`[-0.34105013460207334, 0.9267354175988427, -0.6337415849747059]`,
`[0.8309647000253491, 0.7665769100557316, -0.352198366481296]` (9.423u).
The 8u invariant is not breached (worst polar distance among them
4.860u), so this is the claim "re-measuring keeps bits on every path
that mints a frame", not the bound. `gram_schmidt`'s callers are in
`mesh`, `step-import`, `editor-core`. The idempotence row draws door
frames only and does not reach either mint.

**M2 — MINOR, DEMONSTRATED, sure. No row holds the normalized `v`, and
the idempotence row is not red at the old keep.** With the `Inexact` arm
of `squared_square_to` returned to `cross_of_orthonormal`, all 12
`mint_rows` rows are green (round trip 20.01u, door edge 7.18u, chains
6.37u). With the old keep planted (margins at their charge, exact Gram
off) four rows red — the chain row, the round-trip row (69.26u), the
door-edge row (25.63u), the every-mint row — and
`a_stored_frame_measured_again_keeps_its_bits` stays green. The body
lists that row among those red at the old threshold and says the
normalization is what makes the keep idempotent; neither is shown by a
row.

**M3 — MINOR, DEMONSTRATED, sure on the figure, likely on the cause.
The round trip's worst is 26.8 u·lever, not 20.6.** A coordinate climb
over frames the door keeps as given (entries started at 8.8u, 400,000
flips, several starts) reaches 26.4–26.8 u·lever at Gram ≈ 8.9u, polar
≈ 7.2u. The row's 32 holds on everything found. By inspection the frame
term alone can reach 27u (six Gram entries aligned at 9u), leaving about
5u for the arithmetic; the 32 is a measured bound with ~5u of room, not
a derived one, and "20.6" in the body and the docs is a random-draw
figure.

**M4 — MINOR, DEMONSTRATED, sure. `swept_elbow`'s sidecar volume and
pad move under a row already red on main, unreported.**
`kernel_sidecars::kernel_sidecar_fields_match_live_kernel` (slow, not in
the hosted selection) is red on main and on head with the same
`cut_cylinder`, `boss_union`, `loft_prism`, `nonuniform_loft` lines, but
its `swept_elbow` line differs: main wants
`KERNEL_VOLUME_MM3=1178109327.1662161`, pad `1.55431223447522E-5`; head
wants `…327.166216`, pad `1.58021743838314E-5`. The body says nothing
else moved and attributes that row to the `cut_cylinder` pad alone.

**N1 — NOTE, DEMONSTRATED, sure.** The measured mint maxima are
understated: at 300,000 draws per mint I read 7.616u (door, jogged),
7.547u (inverse of a door frame), 7.331u (chain), against the body's
"every mint within 6.21u" and door edge 7.18u. All under 8u; the room is
0.4u, not 1.8u.

**N2 — NOTE, DEMONSTRATED, sure.** C5 reproduces exactly (92 and 168
Interval decided→refused of 96,672) and every move is where the lane
says: coaxial offsets of exactly ±ε or ±10ε (40 / 78), and planes with
normal exactly square to the cone's axis (52 / 90). The second group is
described loosely: the refusal is `pn_axis_normal`, whose margin
`s·arm` has `s = 1` there; it refuses because `c = axis·normal` encloses
zero and the would-be circle's reach `|δ/c|` is unbounded, not because
that decision sits on its zero. It is not new: on main the Interval lane
already refuses 696 of 768 such planes off the apex at ε 1e-9 where
`f64` decides all but the 384 both refuse; head refuses 716. This PR
only moves which few decide (+52 −32). A cone cut by a plane along its
axis is a natural body, and its near-total Interval refusal is main's; I
found no row in `work/` naming it (searched for the configuration's
wording; unsure a row is absent).

**N3 — NOTE, BY-INSPECTION, sure.** In the merged
`envelope_lemma_fuzz/projected.rs` the constant is main's seed
(`0xbb3d_a7f6_656d_a9e2`, `:299`) under the branch's row and a doc that
still gives the measured draw as seed `0xe36d1e24280147a5` (`:284`). The
row passed in the hosted slow set, so main's pinned refusal certifies
here; the branch's own seed is replayed by no row.

**N4 — NOTE, DEMONSTRATED, sure.** The hosted `tier_gate` red
(`TAIL_TURBINE.stp`, entity #170) is main's, and no GREEN row names it.

## Claims

- **C1** bound: stands (300,000 draws on each of 14 mint and re-measure
  paths; worst 7.616u). Idempotence: false, M1.
- **C2** stands, by inspection plus the green hosted kernel job: the
  `Exact` arm is unchanged, and the Interval lift encloses the polar
  factor of whichever `f64` columns are stored, so the lanes cannot
  disagree on which frame is stored. Not attacked by a dedicated probe.
- **C3** bound stands, quoted worst does not (M3); four of the five rows
  named are red at the old keep, one is not (M2).
- **C4** forced: with both changes reverted the two `swept_elbow` mesh
  digests return to `ca972f708e56d5a9` / `e8f8263bc3406dd9` and
  `committed_fixtures_are_byte_golden` reds on `swept_elbow.step`.
  "Nothing else moved": false, M4.
- **C5** stands, N2.
- **C6** stands. `mutants.rs` SITES 56 is main's 57 less the branch's
  deleted `frame`, main's two new sites kept; `conic_quadric.rs` takes
  main's rewrite and keeps the branch's removal of the frame-defect
  sentence; `projected.rs` as N3. `GATE_BASE=289bf39827
  scripts/run-gates.sh` exits 0 on the merged head.

## Hosted run 50517036575

Head sha matches. Eight reds, each replayed on main `289bf39827` with
the same message, digest or count — all main's:
`enclosure_mints::every_variant_of_held_is_a_named_mint`; three
`m10_bulge_interval` rows; the two `d9_mesh_goldens` rows on
`wide_barred_wall` (`1db3e932f2c5847b`, `e7b09df8c2108a33`);
`tier_gate::every_corpus_import_passes_the_shared_gate`; the topo
square-search row at `CAD_FUZZ_SEED=0x2c6d0ebbcd6917f7`. Lint, app,
corrupt input, mesh meter, freecad green. None is this PR's.

## Style lane

Questions exercised: does each figure in a doc or the body match a row
or a run (no: M3, N1); does each "every" name its domain (no: M1's
"every path", M4's "nothing else"); does a doc cite what its code reads
(no: N3; N2's "decision's own zero"); is each new mechanism held by a
row that reds without it (no: M2). The new module doc states the
invariant before its means and marks 9u and 8u as measured-and-derived
respectively; the three new rows' names say what they assert.

## Executed and read

Executed: the mint survey and the two 40M-draw raw-cross searches
(`zz_d3_probe.rs.txt` beside this file); the round-trip climb; the two
planted mutants against `mint_rows`; the revert against
`d9_mesh_goldens` and the STEP fixtures; the sidecar row on main and
head; the section probe (`zz_delta_probe.rs.txt`) on main and head at
ε 1e-9 and 1e-12, joined by case id; the eight hosted reds on main;
`run-gates.sh`. Read only: the full `rigid_motion.rs` diff of the pass,
the three combined-diff files of the merge, the hosted logs, the PR
body; C2; the other files main brought in were not read.
