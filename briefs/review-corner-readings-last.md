# Corner readings: the last read, of your own findings

You have read this unit three times. The rules of your first brief hold: your own clone and target directory, no push to the unit's branch, no trailer, no model named, and you do not look for another review of the unit.

**Read `oneround/corner-readings-main` at the FROZEN head `61aeba0e82cb8e8aa1f03027a931a9e8d717551f`** (main `e75c82f958` merged in; the code is that of `af61d020a6`, and what follows it is rows, comments and BODY.md). Your last read was of `4f111f1a35`.

**What changed**

1. No line's enclosure leaves a side open any more, however narrow. `ThinLine`, and the few roundings that `vacuous` kept past a cell's side, are gone. No body was lost by it.
2. A clip, and a cell read as empty of the face, each take a `joint::Behind`: "none of the face is behind this line, up to it". It is built in one place, and its door asks every line of the face that faces that one and whose edge may reach the cell, certain or not, at every copy round a turn. Its doc in `injective/joint.rs` gives the argument, in five cases.
3. The README's *Not yet* on this is gone, since the row is done.

**What to answer**

1. **Your last findings**: for each, cured, cured in part, argued down or not addressed, and how you know. Run again each random check of yours that found something in any round, with the same draws, on this head.
2. **Break `Behind`.** This is the one new claim, and a certificate stands on it. Take its five cases in turn and find a face that is behind the line all the same: an edge read left out or in part, a way that ends inside an end's joint, a hole, a slit, a second copy a turn on, an edge that runs along the cell's own side, a singular rim, a line that is curved or slanted in the chart. Then aim bodies at what you find, at 1e-9 and at the least ε. One false certificate is a MAJOR.
3. Is any body or right answer of main lost by it, beyond what BODY.md lists?
4. Are the README's section and BODY.md true of this head?

A short read, and not a fourth full review. The implementer's runs are in BODY.md, and need no repeating. Build one thing at a time: `topo`'s test build peaks near 14 GB, so `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0` and `-j 2`.

The report is `review/corner-readings/last.md` on your own review branch, pushed once when final: a VERDICT (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT), your last findings with what became of each, new findings (MAJOR, MINOR, NOTE, each with its confidence and whether you demonstrated it), what you ran and what you only read. Then send me the branch, the sha, the verdict, each MAJOR in one line and the counts, and delete your build directories.
