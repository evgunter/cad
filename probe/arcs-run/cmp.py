import sys,collections
for m in("exact","near"):
 for e in("1e-9","1e-6","1.37e-12"):
  M=[l.rstrip("\n").split("\t") for l in open(f"main.{m}.{e}.txt")];H=[l.rstrip("\n").split("\t") for l in open(f"head.{m}.{e}.txt")]
  n=min(len(M),len(H)); print("==",m,e,len(M),len(H))
  bm=collections.Counter();bh=collections.Counter();mv=collections.Counter();ex={}
  for a,b in zip(M,H):
   assert a[0]==b[0]
   for x in a[3].split(","): bm[x.split(" l=")[0]]+=1
   for x in b[3].split(","):
     k=x.split(" l=")[0]; bh[k]+=1
     if k: ex.setdefault("BAD "+k,b)
   for w,i in(("ab",1),("ba",2)):
    x,y=a[i],b[i]
    if x!=y:
     c=lambda s:"REF" if s[0]=="R" else s
     k=(c(x),y if y[0]=="R" else y); mv[k]+=1
     if x[0]!="R": ex.setdefault(k,b)
  print(" bad main",dict(bm)); print(" bad head",dict(bh))
  for k,v in mv.most_common(): print("  ",v,k)
  for k,v in list(ex.items())[:9]: print("   EX",k,v[4][:430])
