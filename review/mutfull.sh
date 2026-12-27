S=/tmp/claude-0/s/407646033564/scratchpad; cd /root/.local/share/cad-work/mut; export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_BUILD_JOBS=2
for m in 5 9 10 11 15 18 19 21 25 27 28; do MUT=$m timeout 300 /home/user/cad/local-scripts/with-build-slot.sh -- cargo nextest run -P ci -p mesh -p geom --no-fail-fast > $S/mutfull-$m.log 2>&1
echo "$m: $(grep -E 'Summary' $S/mutfull-$m.log | sed 's/.*\] *//') $(grep -oP '^ +FAIL .*' $S/mutfull-$m.log | awk '{print $NF}' | sort -u | tr '\n' ' ')" >> $S/mutfull.txt; done; echo done >> $S/mutfull.txt
