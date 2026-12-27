#!/bin/bash
# run.sh <name> <VAR=value…>: one part of the trial into $S/<name>.txt
S=/tmp/claude-0/s/453892834424/scratchpad; n=$1; shift
env "$@" timeout 3000 /home/user/crest-trial-target/release/crest-trial > $S/$n.txt 2>&1; echo "ran $?" >> $S/$n.txt
