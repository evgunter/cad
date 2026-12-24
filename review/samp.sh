v=$1; cd /tmp/t; timeout 58 tgt-$v/release/probe 5 6 >/dev/null 2>&1 & sleep 1
P=$(pgrep -f "^tgt-$v/release/probe" | head -1); : > tm/s-$v
for i in $(seq 26); do kill -0 $P 2>/dev/null || break; echo "== $i" >> tm/s-$v; gdb -p $P -batch -ex 'bt 60' 2>/dev/null | grep '^#' | sed -E 's/^#([0-9]+) +(0x[0-9a-f]+ in )?//; s/ \(\).*//; s/<[^<>]*>//g; s/<[^<>]*>//g' | cut -c1-120 >> tm/s-$v; sleep 0.25; done; kill $P
