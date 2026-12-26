for t in (1,2):
  for spin in (0,45,90):
    for k in (0.4,1.3,1.7):
      print(f"ell-round-hole-k{k}-spin{spin} ; {t} ; 38,15,10 ; +box 0 40 0 15 0 20 ; +box 0 15 0 40 0 20 ; -cyly {20+k} 0 10 5 -5 20 {spin} = +box {t} {40-t} {t} 15 {t} {20-t} ; +box {t} {15-t} {t} {40-t} {t} {20-t} ; -cyly {20+k} 0 10 {5+t} -5 20")
      print(f"boss-spin{spin}-k{k} ; {t} ; 2,2,10 ; +box 0 40 0 40 0 10 ; +cylz {35-k} 20 0 5 0 25 {spin} = +box {t} {40-t} {t} {40-t} {t} 10 ; +cylz {35-k} 20 0 {5-t} 0 {25-t}")
