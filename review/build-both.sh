. /tmp/claude-0/s/931986972901/scratchpad/c4/build.sh
export CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true
bin head2 --lib --release
for f in meeting validate boxed_joint_fuzz passed_over_rows plane_differential seg lib; do git show 5016b6549a:crates/profile/src/$f.rs > crates/profile/src/$f.rs; done
sed -n '/^\/\/\/ Review probe (rev-c4): the pass over/,$p' $S/src-mut/validate.rs >> crates/profile/src/validate.rs
sed -i 's/^pub mod structure;$/#[cfg(test)]\nmod c4_dump;\npub mod structure;/' crates/profile/src/lib.rs
git diff --stat 5016b6549a -- crates
bin base2 --lib --release
rm -r crates/profile/src; cp -r $S/src-mut crates/profile/src
echo done
