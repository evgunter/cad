# Probes of the review of PR 10841

`head.patch` applies to `02b2c938974`, `base.patch` to `9d5bc579cf2`. Each cuts the
test binary to `revalue_corpus` (`tests/rv_only.rs`) and adds a launder to the recorder:
`REVIEW_LAUNDER=<predicate>[@<k>]`.

- `review_shapes`: a launder in each shape of scope, clean and laundered (both patches).
- `review_every_single_launder`: every single launder of a document, this head's reading
  against the merge base's (`REVIEW_DOC`, `REVIEW_MODE`, `REVIEW_TURN`, `REVIEW_HEAD_TURN`).
- `review_the_mark_against_the_log`: unmarked decisions against the nodes' records.
- `review_the_records_of_the_two_builds`: where the records of the two builds part.
- `REVIEW_OPAQUE_STEPS=1`: every step off the record made opaque.
