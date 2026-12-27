# runs.sh <branch|main>
L=${OUT:?a directory for the lines}; B=${WORK:?the work directory given to run.sh}/target/debug; mkdir -p $L/gen/$1
export RAYON_NUM_THREADS=2 RUST_MIN_STACK=67108864
printf '%s\n' "poles 1 60" "poles 2 60" "poles 3 60" "poles 4 60" "fixed 0 0" "thin 0 0" "random 1 60" "random 2 60" "random 5 60" "random 71 60" "random 93 60" | xargs -P 2 -I{} sh -c 'set -- {}; nice -n 10 '$B'/turned $1 $2 $3 > '$L/gen/$1'/$1-$2.tsv 2> '$L/gen/$1'/$1-$2.err; echo $1-$2 $? >> '$L/gen/$1'/rc'
