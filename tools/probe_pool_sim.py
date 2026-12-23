"""Replays recorded probe jobs against slot designs: probe_pool_sim.py <jobs json>. Its busy window is 2026-12-22 17:00Z to 23:00Z; change t0 for another day."""
import sys,json,datetime as d,statistics as st,collections,heapq,re
P=lambda s:d.datetime.fromisoformat(s.replace('Z','+00:00'))
J=[x for x in json.load(open(sys.argv[1])) if x[7] and x[4]]
now=d.datetime(2026,12,23,0,57,tzinfo=d.timezone.utc) # when the jobs were read; a job still running counts to here
D=[]
for n,c,b,name,s,e,con,_ in J:
    dur=((P(e) if e else now)-P(s)).total_seconds()/60
    m=re.search(r'\((.*), eps (.*)\)',name); pk,eps=(m.group(1),m.group(2)) if m else ('?','?')
    D.append((n,P(c).timestamp(),dur,pk,eps,con,b,P(s).timestamp()))
q=lambda v,p:sorted(v)[int(p*(len(v)-1))]
ok=[x for x in D if x[5] in('success','failure')]
v=[x[2] for x in ok]; print('finished',len(ok),'median',round(st.median(v)),'p90',round(q(v,.9)),'max',round(max(v)),'over60/90/120',[sum(a>t for a in v) for t in(60,90,120)])
for x in sorted(ok,key=lambda x:-x[2])[:14]: print(round(x[2]),x[0],x[3],x[4],x[5],x[6])
to=[x for x in D if x[5]!='success' and x[5]!='failure' and x[2]>150]; print('long unfinished',len(to))
for x in to: print(round(x[2]),x[0],x[3],x[4],x[5],x[6])
print('total min',round(sum(x[2] for x in D)),'180s',round(sum(x[2] for x in D if x[5]=='cancelled' and x[2]>175)))
c=collections.Counter()
for x in D: c[x[3]]+=x[2]
print([(k,round(w)) for k,w in c.most_common(8)])
print('---sim')
import math
ev=[]
def sim(slotf,tmax=1e9,win=None):
    free={}; waits=[]; iv=[]
    for x in sorted(D,key=lambda x:x[1]):
        s=slotf(x); t=max(x[1],free.get(s,0)); dur=min(x[2],tmax)*60; free[s]=t+dur
        if win is None or win[0]<=x[1]<win[1]: waits.append((t-x[1])/60)
        iv.append((t,t+dur))
    a,b=win or (min(i[0] for i in iv),max(i[1] for i in iv))
    c=[sum(s<=T<e for s,e in iv) for T in range(int(a),int(b),300)]
    return f"wait med {st.median(waits):.0f} p90 {q(waits,.9):.0f} max {max(waits):.0f} | probes at once mean {st.mean(c):.1f} p90 {q(c,.9)} max {max(c)}"
sw=lambda x:'sweep' in x[3]
opts={'none':(lambda x:x[0],1e9),'10':(lambda x:x[0]%10,1e9),'10,t120':(lambda x:x[0]%10,120),
'sweep5+10':(lambda x:('s',x[0]%5) if sw(x) else x[0]%10,1e9),'sweep5+10,t120':(lambda x:('s',x[0]%5) if sw(x) else x[0]%10,120),
'sweep10+10':(lambda x:(sw(x),x[0]%10),1e9),'sweep10+10,t120':(lambda x:(sw(x),x[0]%10),120),'sweep10+5':(lambda x:('s',x[0]%10) if sw(x) else x[0]%5,1e9),
'20':(lambda x:x[0]%20,1e9),'20,t120':(lambda x:x[0]%20,120),'15':(lambda x:x[0]%15,1e9)}
t0=d.datetime(2026,12,22,17,tzinfo=d.timezone.utc).timestamp(); w=(t0,t0+6*3600)
for k,(f,t) in opts.items(): print(f"{k:16} 3d: {sim(f,t)}\n{'':16} busy: {sim(f,t,w)}")
print('---sim2')
sl=lambda x:x[2]>45
for a in (5,10):
  for b in (5,10):
    for t in (1e9,):
      f=lambda x:('s',x[0]%a) if sl(x) else x[0]%b
      print(f"slow{a} quick{b}: 3d {sim(f,t)}\n   busy {sim(f,t,w)}")
      for nm,sel in (('slow',sl),('quick',lambda x:not sl(x))):
        free={};ws=[]
        for x in sorted(D,key=lambda x:x[1]):
            s=f(x);tt=max(x[1],free.get(s,0));free[s]=tt+x[2]*60
            if sel(x) and w[0]<=x[1]<w[1]: ws.append((tt-x[1])/60)
        print('   ',nm,len(ws),'busy wait med',round(st.median(ws)),'p90',round(q(ws,.9)),'max',round(max(ws)))
