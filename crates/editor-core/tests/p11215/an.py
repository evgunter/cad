import sys,collections
def load(p):
    d=collections.defaultdict(dict); N=collections.defaultdict(list)
    for l in open(p):
        w=l.rstrip("\n").split("\t")
        if w[0]=="S": d[w[1]].setdefault((w[2],w[3]),[]).append(w[4:])
        else: N[(w[1],w[2],w[3])].append(tuple(w[4:]))
    return d,N
if __name__=="__main__":
    d,N=load(sys.argv[1])
    kinds=collections.Counter(); byfam=collections.defaultdict(collections.Counter)
    order=[];volbad=[];pan=[]
    for id,r in d.items():
        fam=id.rsplit("_",1)[0] if not id.startswith("row") else "row"
        fam=''.join(c for c in id.split("_")[0]) + ("_"+id.split("_")[1] if id.startswith("pl_") else "")
        for (k,o),v in r.items():
            v=v[0]; byfam[fam][v[0]]+=1
            if v[0]=="PANIC": pan.append((id,k,v[1][:110]))
            if v[0]=="OK" and v[2] not in("-","?","err") and v[1] not in ("-","?") and abs(float(v[1])-float(v[2]))>1e-7: volbad.append((id,k,v[1],v[2]))
            if v[0]=="OK" and v[1]=="?": volbad.append((id,k,v[1],v[2]))
        outs=set(o for _,o in r if o!="-")
        for o in outs:
            hs={v[0][3] for (k,oo),v in r.items() if oo==o and v[0][0]=="OK"}
            st={v[0][0] for (k,oo),v in r.items() if oo in (o,"-")}
            if len(hs)>1 or len(st)>1: order.append((id,o,len(hs),st))
    for f,c in byfam.items(): print(f,dict(c))
    print("panics",len(pan),len({p[0] for p in pan})); [print(" ",p) for p in pan[::max(1,len(pan)//25)]]
    print("vol",len(volbad),volbad[:20]); print("order",len(order)); [print(" ",x) for x in order[:60]]
