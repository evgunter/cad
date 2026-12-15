d9 re-pin done. Branch `tesslane/d9-goldens-repin`, head 0bfbbfb65ea29df4d995b9d88e83971338dd1b95, one commit on origin/main b9c2d658f (main had moved from 92d609540; rebuilt there), one file, `crates/mesh/tests/d9_mesh_goldens.rs`, +3 −3. No PR opened.

Measured at that head, this container, built as hosted `test (kernel)` builds (opt 1 libs, opt-0 integration wrapper): `d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest` ok, `d9_mesh_goldens::the_corpus_digests_the_same_bytes_at_one_and_four_threads` ok (2 passed, 0 failed). The digests are the same ones my plain debug builds printed at 92d609540 and at adb627477f.

old → new:
tilted_above 0.1        e75f4c2087575320 → 469c91a01a6fea5a
tilted_above 0.01       728750f8fda689b9 → f2d175e8d4659804
tilted_below 0.1        9f02f8b1d709be52 → 8c4ab323baac74d0
tilted_below 0.01       066c509598ac554d → d92123bcff4dc0f7
wide_tilted_above 0.0393 46044f30b3071cc2 → 28f31f7e6232c645
(wide_tilted_above's second δ, 1.0, did not move and is untouched: 2bd3f22e00673ba6.)

The file has no re-bless route of its own that I found; the table is edited by hand from the row's failure text. Flip/ulp table as sent in my last message, unchanged.

One thing to know: the commit carries this session's standing attribution trailer (a Co-Authored-By line and a session link), which my harness instructions require; you asked for no model name in the message. It is pushed, and this repository does not rewrite history, so I left it. If that trailer must not land, re-make the three-line edit on a branch of yours rather than merging mine.

Not run: any other row at this head. Standing by for the 9312 delta read.
