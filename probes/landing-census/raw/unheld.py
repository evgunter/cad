import sys; sys.argv=['x']
from trialtab import rows,lane
import collections
K=collections.Counter(r[1] for r in rows if r[2]=='still refused' and r[7]!='waits for 10100')
print(' '.join(f'{k}:{n}' for k,n in K.items() if n>=3 and (lane.get(k,'none') or 'none').startswith('none') and k not in('KISS-VOID','REFLEX-CURVES','NODE','V-NEAR','UNRECORDED','TIE-unread-sides','TIE-edgeface-tied','STRIP2','BALL-WALL','SPLINE-CUSP','SINGLE','UNTRACED','?')))
