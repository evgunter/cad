S=/tmp/claude-0/s/407646033564/scratchpad; M=/root/.local/share/cad-work/mut; mkdir -p $S/mut
bins(){ grep -oP "Executable $1 \(\K[^)]*" $S/build-mut.log; }
G=$M/$(bins 'unittests src/lib.rs' | grep '/geom-'); L=$M/$(bins 'unittests src/lib.rs' | grep '/mesh-')
A=""; for a in $(bins 'tests/all.rs'); do $M/$a --list 2>/dev/null | grep -q a_threads_mesh_runs && A=$M/$a; done
one(){ export MUT=$1 RUST_MIN_STACK=8388608
 { cd $M/crates/geom; $2 --test-threads=1 a_lines_wall_is_straight; cd $M/crates/mesh; $3 --test-threads=1 leaning lean threads_split; $4 --test-threads=1 a_threads_mesh_runs_along; } > $S/mut/$1.txt 2>&1
 echo "$1: $(grep -hoP '^test \K\S+(?= \.\.\. FAILED)' $S/mut/$1.txt | sed 's/.*:://' | cut -c1-60 | tr '\n' ' ') [ran $(grep -c '^test .*\.\.\.' $S/mut/$1.txt)]"; }
export -f one; export S M
seq 0 28 | xargs -P 3 -I{} bash -c "one {} $G $L $A" > $S/mut.txt 2>&1; echo done >> $S/mut.txt
