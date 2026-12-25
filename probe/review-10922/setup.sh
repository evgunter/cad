# $1 = name (head/base/mN), $2 = rev
set -e
N=$1; W=/home/user/rev-$N
[ -d $W ] || git -C /home/user/cad worktree add -q --detach $W $2
cd $W; git checkout -q -- . ; rm -f crates/topo/src/census/review_heights.rs
C=crates/topo/src/census
python3 - $W <<'PY'
import re,sys
W=sys.argv[1]; C=W+'/crates/topo/src/census'
def pubify(s): return re.sub(r'#\[test\]\nfn ', 'pub fn ', s)
s=open('/home/user/cad/crates/topo/src/census/review_heights.rs').read()
open(C+'/review_heights.rs','w').write(pubify(s))
f=open(C+'.rs').read()
add='#[cfg(feature = "test-support")]\npub mod review_heights;\n'
import os
if os.path.exists(C+'/undecided_pair_rows.rs'):
    r=open(C+'/undecided_pair_rows.rs').read()
    open(C+'/rows_pub.rs','w').write(pubify(r))
    add+='#[cfg(feature = "test-support")]\npub mod rows_pub;\n'
f=f.replace('#[cfg(test)]\nfn escalated(','#[cfg(feature = "test-support")]\nfn escalated(')
f=f.replace('#[cfg(test)]\nmod touch_beside_its_carrier_rows;',add+'#[cfg(test)]\nmod touch_beside_its_carrier_rows;')
open(C+'.rs','w').write(f)
l=open(W+'/crates/topo/src/lib.rs').read()
l=l.replace('pub(crate) mod census;','#[allow(missing_docs)]\npub mod census;')
open(W+'/crates/topo/src/lib.rs','w').write(l)
PY
R=/home/user/run-$N; mkdir -p $R/src; cp $W/Cargo.lock $R/; cp $W/rust-toolchain.toml $R/
cat > $R/Cargo.toml <<TOML
[package]
name = "run"
version = "0.0.0"
edition = "2024"
[dependencies]
topo = { path = "$W/crates/topo", features = ["test-support"] }
[profile.dev]
opt-level = 1
debug = false
[workspace]
TOML
{ echo 'use topo::census::review_heights as r;'
echo 'fn main(){ let w=std::env::args().nth(1).unwrap(); match w.as_str(){ "draws"=>r::draws(),"final"=>r::a_final_refusal_has_no_clear_part(),"short"=>r::a_short_boundary_edge(),"corner"=>r::a_recorded_corner_in_the_gap_is_still_undecided(),"pierce"=>r::a_pierce_under_a_gap_end_is_undecided_at_every_member(),'
if [ -f $C/rows_pub.rs ]; then grep '^pub fn' $C/rows_pub.rs | sed -E 's/pub fn ([a-z_0-9]+).*/"\1"=>topo::census::rows_pub::\1(),/'; fi
echo '_=>panic!("no such") } }'; } > $R/src/main.rs
