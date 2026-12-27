: "${S:?dir of the test binaries}" "${R:?worktree}"; cd "$R/crates/geom-brep"; T=a_box_with_nothing_open_records_as_its_members_by_either_way
one(){ o=$(CAD_FUZZ_SEED=$2 $S/$1 $T --nocapture 2>&1); echo "$1 $2 $(echo "$o" | grep -a 'closed,' | head -1) $(echo "$o" | grep -aoE '^\{"[^}]*\}' | head -1) $(echo "$o" | grep -aoE 'EndRunRead::Run|MeetRead::[A-Za-z]+|EdgePairPose::[A-Za-z]+|SpanRead::[A-Za-z]+' | sort | uniq -c | tr '\n' ' ')"; }
export -f one; export R S T
