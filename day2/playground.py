# Modular distance
#   Thought this might be the right distance formula,
#   but it's not, I need one that only goes forward
def modular_distance(a, b, m):
    r = (a - b) % m
    return min(r, m - r)

for i in range(6):
    d = modular_distance(0, i, 6)
    print(f"0 . {i} = {d}")

# Brute force 'groovyyoyo'
#   (i'm not smart enough to write a permutation algorithm in rust)
from itertools import permutations

def write_permutations():
    with open("groovyyoyo.txt", "w") as f:
        for p in permutations('groovyyoyo', 10):
            f.write(''.join(p)+'\n')
    f.close()

write_permutations()
