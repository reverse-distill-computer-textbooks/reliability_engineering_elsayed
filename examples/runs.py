"""Exact weighted count without k consecutive failed components."""
from itertools import product

def count(weights, k):
    state = [1] + [0] * (k - 1)
    for w in weights:
        state = [(3-w)*sum(state)] + [w*v for v in state[:-1]]
    return sum(state)

def oracle(weights, k):
    total = 0
    for trial in product(range(3), repeat=len(weights)):
        bits = ''.join('1' if v < w else '0' for v,w in zip(trial,weights))
        total += '1'*k not in bits
    return total

if __name__ == '__main__':
    cases = 0
    for n in range(1,6):
        for weights in product(range(4), repeat=n):
            for k in range(1,n+2):
                assert count(weights,k)==oracle(weights,k)
                cases += 1
    print(f'run fixtures={cases} example={count([1,2,1],2)}/27')
