exec(open("p8.py").read().split("for tilt in")[0].replace("    pl=PoseDef.plane(P(),base)","    print([n[:330] for n in ev.all_faces(copy)][:2]);cn=[n for n in ev.all_faces(copy) if '\"Cap\":\"Start\"' in n and base.split('\"node\":\"')[1].split('\"')[0] in n][0]; pl=PoseDef.plane(copy,cn)"))
for tilt in (False,True):
  for on in ("part","copy"):
    for op in ("fillet","draft"):
      print("tilt" if tilt else "slide",on,op)
      try:
        doc,u=mk(op,tilt,on); print("   vol",volume(doc,u)); rr(doc,u)
      except Exception as e: print("   EXC",type(e).__name__,str(e)[:600])
