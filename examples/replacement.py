"""Exact cycle expectation for age replacement, discrete positive lifetimes."""
from itertools import product

def by_tail(w,a,cp,cf):
    return cf*sum(w[:a-1])+cp*sum(w[a-1:]), sum(sum(w[t:]) for t in range(a))

def by_lifetime(w,a,cp,cf):
    return (sum(m*(cf if t<a else cp) for t,m in enumerate(w,1)),
            sum(m*min(t,a) for t,m in enumerate(w,1)))

if __name__=='__main__':
    cases=0
    for w in product(range(4),repeat=4):
        if not sum(w): continue
        for a,cp,cf in product(range(1,6),range(1,4),range(4,8)):
            assert by_tail(w,a,cp,cf)==by_lifetime(w,a,cp,cf)
            cases+=1
    c,t=by_tail([1,2,1,2],3,2,6)
    print(f'age fixtures={cases} example={c}/{t}')
