#!/bin/bash
S=/root/.local/share/cad-work/boxfinish-m4; T=$S/tr21
( while [ ! -f $T/all4.end ]; do
    for p in $(pgrep -f "deps/all-.*--exact"); do
      e=$(ps -o etimes= -p $p 2>/dev/null | tr -d ' ')
      if [ -n "$e" ] && [ "$e" -gt 420 ]; then echo "$(date +%T) $e $(ps -o args= -p $p | sed 's/.*--exact //')" >> $T/watchdog.log; kill $p; fi
    done; sleep 20; done ) &
$S/m20sw2.sh -fd "off on" BOXFINISH_M20_DEEP=1
$S/m20sw2.sh -fdx "off" BOXFINISH_M20_DEEP=1 BOXFINISH_M20_EXEMPT=F31
$S/m20sw2.sh -fdy "off" BOXFINISH_M20_DEEP=1 BOXFINISH_M20_EXEMPT=F31,F41
echo done > $T/all4.end
