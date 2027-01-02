import sys,re
from collections import defaultdict
for p in sys.argv[1:]:
    t=defaultdict(lambda:[0]*5); bad=0
    for l in open(p):
        m=re.match(r"\s*(\S+)\s+(\w+)\s+(sunk|clear)\s+(1e-\d)\s+(ill)?\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)\s+(\d+)",l)
        if m:
            k=(m[1],m[3],"asis" if m[2]=="asis" else "turned",m[4]); 
            for i in range(5): t[k][i]+=int(m[6+i])
            if m[5]: print("ILL",l)
        elif l.startswith(("WRONG","unread","cut","no operand")): bad+=1
    print(p,"bad lines",bad)
    for k in sorted(t): print(*k,"poses right wrong refused unread",t[k])
