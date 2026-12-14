(lattice-node-out) Why the digest and byte rows pass while the meshes they cover move. Read in code (TRACED), one paragraph:

`r1_probe_hash::r1_probe_corpus_hashes` and `r2_bytes::r2_byte_stability_report` PIN NOTHING. Each FNV-hashes every position's bits, triangle index and boundary polyline of a body tour (r1: ball, cone and band at δ 0.1 and 0.004; r2: a tour at three δ). Each then only PRINTS the hashes ("HASH …", "R2 HASHES …"). Their module docs say so: "run it at two revisions under one ambient ε and diff the lines", "review probe only".
- r1 asserts nothing on the hash. It panics only if a body fails to mesh (its `.unwrap()`), which is why it went red under the unguarded hack and under my first division build.
- r2 asserts only `lines.len() == bodies.len() * 3` ("every body hashed at every delta").
- So they go red when a body refuses, and never when bytes change.
- mesh10r1_digest, mesh10r2_digest and mesh8r2_probes have no `assert` on a digest either. mesh8r2's doc: "every row here PRINTS what it measured; the assertions are only on" its claims. By the same pattern they catch a refusal, not a moved mesh. I read only their assert lines, not every row.
- The rows that DO pin bytes went red when bytes moved, as listed under the arms: route_rows' two pinned-byte rows, the_one_face_ball's wrap-tip cap.

So a row to file, if you file one, reads: "byte-stability probes print and do not pin: a change to the bodies they cover passes them unless it refuses".

The queue from your 21:43Z list is now empty. Done: steps 1, 2 (R3, R4), 3 (controls, ci, map), and 5 (g, h, i, and the digest rows). Not done: step 4, the identities arm (only if step 3 is not clean; its two candidates are the seam-weld duplicate and the 104 origin mismatches). Probe @ tesslane/lattice-node-out-probe (I push the GHI log now). The unit's branch is unchanged at 2ed66a9956, green. I wait for your next ask.
