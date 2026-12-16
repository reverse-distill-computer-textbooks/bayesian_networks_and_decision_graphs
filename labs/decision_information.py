import sys
from itertools import product


def weights(p, s0, s1):
    return [[(4-p)*(4-s0), p*(4-s1)], [(4-p)*s0, p*s1]]


def optimize(w, u, fee):
    baseline = max(sum(row[s]*u[a][s] for row in w for s in range(2))
                   for a in range(2))
    informed = sum(max(sum(row[s]*u[a][s] for s in range(2))
                       for a in range(2)) for row in w) - 16*fee
    return baseline, informed


def oracle(w, u, fee, observe):
    best = None
    for policy in product(range(2), repeat=2 if observe else 1):
        score = -16*fee if observe else 0
        for y, s in product(range(2), repeat=2):
            score += w[y][s]*u[policy[y if observe else 0]][s]
        if best is None or score > best:
            best = score
    return best


def main():
    u = [[0, -8], [-3, -3]]
    if sys.argv[1:] == ['--test']:
        count = 0
        for p, s0, s1, fee in product(range(5), range(5), range(5), range(3)):
            w = weights(p, s0, s1)
            assert optimize(w, u, fee) == (oracle(w,u,fee,False), oracle(w,u,fee,True))
            count += 1
        print(f"{count} exact policy comparisons passed")
    else:
        a, b = optimize(weights(2, 1, 3), u, 0)
        print(f"without report: {a}/16; with report: {b}/16")
        print(f"gross value of information: {b-a}/16")


if __name__ == '__main__':
    main()
