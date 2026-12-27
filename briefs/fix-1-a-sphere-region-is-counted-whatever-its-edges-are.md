# PR 11763: the review's findings, and the merge of main

Report: `briefs/reports/review-pr-11763.md`. Its row is commit `f2a14550d2c` on
`scalar/review-a-sphere-region-is-counted-whatever-its-edges-are`. Verdict: approve
with fixes. The count itself stands.

## 1. Merge main first

`origin/main` now holds PR 11325 (`4c95acf205e`) and PR 11362 (`0baf723a35c`), and
conflicts with your branch in seven files.

- PR 11325 changed the function you renamed. Its rule: where a region's boundary has a
  closed rim (`rim_closes`), a count is given only where the count of the turned region
  differs; two faces stay `SeamRegionCoverUnresolved`. Read its PR body before you
  resolve. Keep the rule whole for a torus, and pass it for a sphere too, unless you can
  show that a sphere's region cannot meet the case. If you show that, say it in the code
  where the choice is made, and in the PR body.
- Compare the names of the test functions with both parents after the merge. None may go.

## 2. Finding 1: a slot across a seam whose mean width is in the band

**Decided: the refusal stands.** Main's yes there is no knowledge, since it passes the
turned body too, and the same slot inside one face is refused on main already. Do not
look for a reading that tells the bits. What is owed:

- The PR body's "none is newly refused" is false. State the class, with the reviewer's
  widths at each ε, that main passes the turned body, and that a cut which would have
  swallowed the slot is lost with it, where the other order builds.
- The README rule (`crates/geom-brep/README.md`, about 1135) says it for a sphere.
- Take the reviewer's row.
- File a tracker row in `work/scalar/` (P2, `python3 scripts/work.py new`): the sound
  body refused, what tells it from the turned one, and that this is unread for faces
  split at the equator, where each holds one pole. Look first at whether
  `two-torus-faces-that-close-across-a-touching-rim-are-refused` has the same mend
  (`curved_overlap_sides` at the paired edges). If so, name each in the other.

## 3. Findings 2 to 4

- **2.** A row that goes red when a sphere census's refusal is dropped, and one for the
  door's arm alone. If no body reaches an arm, take the arm out, or make the case
  unrepresentable; do not leave it without a witness.
- **3.** The contract on `seam_refusals` says what its match does.
- **4.** `References::of` says that a sphere's region counted by areas is skipped too.
- The neighbour-count check in `region_cover.rs` that a mutant turned into a pass with no
  red: a row, or say in the code why nothing reaches it.

## 4. Style

- Q5: the module head and lines 167-169 say what the caller gives; a spheroid is refused
  by kind in `chart_of`.
- Q1 and Q7 in `seam_refusals`: one mapping from a `SeamCover` to a `PropsError` for both
  kinds, if that comes out shorter, and `parsed` as a value of the match and not a late
  `let`. If one mapping comes out worse, leave the two and say so in your report.
- The two `work/` notes that use the old names, and the ragged comments.

## 5. Verify

After the merge, on one head: `a_torus_is_claimed_once` and PR 11325's rows; your
census suite and the reviewer's row at 1e-6, 1e-9 and 1.37e-12; topo's and geom-brep's
fast sets; the Interval and Sym rows of the readers you touched (the review ran neither);
clippy on the three crates; the gates; `scripts/doc-gate.sh`; `work.py lint`. Your 113
random sound bodies against the new main: verdicts and volumes equal, but for the class
above. Leave the PR a draft. Report the head, what ran and what did not, in at most 30
lines, to session_013QoYWWipGnSARtA4ZMo9P8. I read the delta myself.
