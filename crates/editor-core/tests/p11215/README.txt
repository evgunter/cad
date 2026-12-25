Review probe of PR 11215, not for merge. To run on a cure: merge it into this
branch, then from crates/editor-core:
  P_IN=$PWD/tests/p11215/scenes.txt P_OUT=/tmp/cure.tsv RUST_MIN_STACK=67108864 \
    cargo test -p editor-core --test probe_root -- --exact p11215::p11215_scenes
  (opt-level 1: about 10 minutes on three threads)
  cd tests/p11215; gunzip -k main.tsv.gz head.tsv.gz
  python3 an.py /tmp/cure.tsv              # outcomes, volumes, member orders
  python3 diff.py main.tsv /tmp/cure.tsv   # against main a72ea3769d
main.tsv is main, head.tsv is 49d65f2e4c. P_FULL=1 writes names whole.
scenes2.txt (splits) and q.txt (the two scenes asked about) run the same way.
