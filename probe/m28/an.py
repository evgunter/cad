import sys, statistics as st, collections, re
def L(path):
    leaves=[]; reads=[]
    for line in open(path):
        p=line.rstrip('\n').split('\t')
        if p[0]=='L28':
            d={'ctx':p[1],'ms':float(p[2]),'v':p[3]}
            for kv in p[4:]:
                k,v=kv.split('=',1)
                try: d[k]=int(v)
                except ValueError: d[k]=v
            leaves.append(d)
        elif p[0]=='R28':
            reads.append(dict(ctx=p[1],pred=p[2],node=p[3],kind=p[4],ns=int(p[5]),miss=int(p[6]),reach=int(p[7]),depth=int(p[8]),params=int(p[9]),rep=int(p[10]),cls=p[11],ops=p[12],id=p[13]))
    return leaves,reads
def summary(path):
    lv,rd=L(path)
    if not lv: return None
    ms=[l['ms'] for l in lv]
    s=dict(leaves=len(lv),leaf_ms_med=st.median(ms),leaf_ms_sum=sum(ms),
        reads_per_leaf=sum(l['reads'] for l in lv)/len(lv),
        read_us_per_leaf=sum(l['read_ns'] for l in lv)/len(lv)/1e3,
        all_reads_per_leaf=sum(l['all_reads'] for l in lv)/len(lv),
        all_us_per_leaf=sum(l['all_ns'] for l in lv)/len(lv)/1e3,
        nodes=st.median(l['nodes'] for l in lv), memo=st.median(l['memo'] for l in lv),
        dom=st.median(l['dom'] for l in lv), dom_open=st.median(l['dom_open'] for l in lv),
        arm=st.median(l['arm'] for l in lv), arm_open=st.median(l['arm_open'] for l in lv),
        rss_kb_last=lv[-1]['rss_kb'], rss_kb_first=lv[0]['rss_kb'], forms=st.median(l['forms'] for l in lv),
        cert=sum(1 for l in lv if l['v']=='C'))
    return s
if __name__=='__main__':
    for p in sys.argv[1:]:
        print(p.split('/')[-1], summary(p))
