PR 7573 — second MAJOR (merge-blocking, DEMONSTRATED locally on the frozen head 24ee9a28fb, sources clean apart from a test file of my own in mesh/tests). Clippy fails on editor-core. Command:
`cargo clippy -p mesh -p editor-core -p pncad-py --all-targets --all-features -- -D warnings`
Output:
`error: used unwrap() on a Result value` ×5, at crates/editor-core/src/resolve/pick.rs:2875, 2878, 2891, 2898 and 2905 (the new `rod_sliver()` test helper)
`error: could not compile editor-core (lib test) due to 5 previous errors`
pick.rs's `mod tests` carries `#[allow(clippy::expect_used, clippy::panic)]` but not `unwrap_used`.

Hosted CI never ran clippy on this head. In lint job 137746716462 the gates step failed (the two join.rs gates I reported, plus main's NodeErrorClass), and the rustfmt and clippy steps after it were skipped. So the PR's "Left to hosted CI: clippy and fmt on editor-core and pncad-py" has never been checked.

Same head, locally: editor-core `resolve::pick::` rows 24/24 and pncad-py `tests::` 104/104 pass.
