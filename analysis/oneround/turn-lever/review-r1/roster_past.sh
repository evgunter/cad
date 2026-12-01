#!/bin/bash
# tree tgt tag: get the topo roster past main's first violation and print what stands behind it.
cd $1 && cp crates/topo/tests/recourse_roster.rs /home/user/rv/roster-$3.orig && python3 - <<'PY'
p='crates/topo/tests/recourse_roster.rs'
s=open(p).read()
old="""        assert!(
            doors.len() == 1 || listed.contains(name.as_str()),
            "`{name}` is decided in the crate's src under {}"""
assert s.count(old)==1
new="""        if !(doors.len() == 1 || listed.contains(name.as_str())) {
            eprintln!("NODOOR {name}");
            continue;
        }
        assert!(
            true,
            "`{name}` is decided in the crate's src under {}"""
open(p,'w').write(s.replace(old,new))
PY
until [ "$(pgrep -x rustc | wc -l)" = 0 ]; do sleep 3; done
CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=$2 cargo nextest run --profile ci --ignore-default-filter -p topo -E 'test(=recourse_roster::every_decided_name_has_its_door_and_every_site_is_read)' --no-fail-fast --failure-output final > /home/user/rv/roster-past-$3.log 2>&1
cp /home/user/rv/roster-$3.orig crates/topo/tests/recourse_roster.rs
