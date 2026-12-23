# PR 9890's fix pass (a moved body's trim read at its own error)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/moved-trim-bound`, PR 9890, head `b2657dcfcd`. Merge `origin/main` first.

**The review**, approve-with-fixes with no MAJOR: `git show origin/analysis/reviewer-compare/embed-1222:analysis/reviewer-compare/embed/PR-9890-R1.md`. Read it in full; read no other file there. Its probes (`p1` to `p8`) and its mutant switch are on `embed/moved-trim-bound-review-fe7e77` (`crates/topo/src/cell_region_review_probes.rs`, `REVIEW_MUTANT` in `cell_region.rs`). Take what you need, adapted; the branch does not merge.

The reading holds. Its one fault: inside a sphere or a cylinder the form that is decided, `F = (ρ² − r²)/2r`, is less than the distance, so *within* admits a carrier up to about `ε(1 + ε/2r)` off. At the least radius the band mints that is about 5%, on the unsafe side of placement.

## Code (`crates/topo/src/cell_region.rs`)

1. **The error is a distance** (M1). Placement needs a bound on the distance and is handed a bound on a form. Turn the one into the other where the error is made, for BOTH arms: the read arm's `decided_miss` has carried the same since before this PR. My reading: on a carrier of radius `r`, `|F| ≤ m` gives a distance of at most `r − √(r² − 2rm)` inside and no more than `m` outside, rounded up; the band's mint keeps `r` clear of `2m`, and where it does not the stop is `Band`.
   - Check first which carriers' forms understate (a cone's and a torus's too), and read `implicit.rs` for each. Say what each does.
   - If a form of `geom-brep`'s own already turns a form's bound into a distance, use it. Put the conversion where the forms live if that is the better home.
   - Do not change what the certificate or its limb 2 decides. If another reader of `decided_miss` takes it as a distance, file that as a row and name the reader; do not mend it here.
   - A row at `r` a few times the least radius: the error is at least the measured distance, red with the conversion taken out.
2. **The read arm's gate is the certificate's own** (N5): a certificate is read where its SUPPORT is bit-identical, which is the carrier and the parameters as well as the surface. `LocusCertificate::reads` (`crates/geom-brep/src/locus_certificate.rs`) compares them. Use it if it fits; what fails it is derived, which costs a reading and loses nothing. If it does not fit, say why.
3. **One lift, and named halves** (style): the carrier and its parameters are lifted twice, in `of` and for the arc stop; and `of` returns two errors told apart by order alone. Lift once; give the pair names.
4. `upper` reads `hi.max(-lo)`, and `f64::max` passes over a NaN. Make a bracket with a NaN at either end read as none, or say what already rules it out.

## Rows

5. **The arms the rows do not reach** (M2). Each named mutant goes red: one end's distance alone (6), the pose reader (8), the parameters swapped (9).
   - `p5`, the drum with no seam, still and moved, as a row: conics against a plane and a cylinder, closed edges, the non-line branch.
   - A vertex with no point gives the band to itself and to a line's arc.
   - A circle on a cone, at either nappe. Mutant 8 (the whole double cone read) may be no fault, since a cone's chart covers both: if so say it is equivalent, and why, and write no row for it.

## Sentences

6. The three stale comments (M4): `lift_boundary` and `of` "read no bracket but…", and "the lift decides nothing of the body". The derived reading is a decision placement rests on. Sweep the same phrase over the file.
7. **The dropped run's reason** (N6). Say that the outcome is read, what it can only do (widen a stop to the band, never the reverse), and that a still body's log and a moved one's stay the same.
8. **Cost** (M3): measure at opt level 1, per outcome (within, gap, past), warm and cold, for the carriers the row names, and write that in the row in place of one figure each. If a body that lands in the gap pays seconds, say so with the figure and file a row. "Once per window" is once per question a face appears in: say that.
9. The edge order the pin rests on (`params.0` with the start's vertex): name what gives it.
10. The tracker row's title and opening still state the defect as present for all three cases. Say what is left.
11. `of`'s and `derived`'s docs are long for what they do. Cut them as you correct them.

NOTE 7 asks for nothing: placement does not catch a face swapped past the band, and is not asked to.

PR 9896 changes `placement_band` in the same file and calls `lift_boundary` with two arguments from a new test file. Whichever lands second is mended by me. The README's row is re-worded by both: change it only where a sentence of yours becomes untrue.

I do the PR body. Do not edit it. Give me the sentences your changes make untrue in it.

## Checks

topo and geom-brep at the `ci` profile (sweep too if what you change reaches a verdict it asks); the slow rows of the files you edit; the placement rows at ε 1e-6, 1e-9 and 1e-12; clippy with all features, fmt, `scripts/gates/`, `work.py lint`, and the endpoint census by name (`cargo nextest run -p geom-core -E 'test(certified_endpoint_census::)'`; the `ci` profile skips it).

**Marker:** `MOVED TRIM BOUND FIXED <head>`, then the common report, each item above answered by number. Then hold the head still.
