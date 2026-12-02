def modular_distance(a, b, m):
    r = (a - b) % m
    return min(r, m - r)

for i in range(6):
    d = modular_distance(0, i, 6)
    print(f"0 . {i} = {d}")
