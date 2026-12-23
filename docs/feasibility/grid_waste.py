# usable plan area of a drawer when only whole cells are allowed; averaged over every size 250-900 mm by 250-600 mm
def u(w,p,m=0): return ((w-m)//p)*p/w
W=range(250,901); D=range(250,601)
for p,n in((42,'42 mm whole cells'),(21,'21 mm half cells'),(10.5,'10.5 mm quarter cells')):
    a=sum(u(w,p) for w in W)/len(W); b=sum(u(d,p) for d in D)/len(D); print(f'{n:24s} mean usable area {a*b*100:5.1f} %  worst {min(u(w,p) for w in W)*min(u(d,p) for d in D)*100:5.1f} %')
print('heights: usable of 40..150 mm with 7 mm steps + 4.4 lip', round(sum(((h-4.4)//7*7+4.4)/h for h in range(40,151))/111*100,1),'%')
