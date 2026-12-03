# --- Day 2: Fulminating Farmland ---

roygbvroygbvroygbv...

012345012345012345...

there's got to be some kind of modular arithmetic in this

s = 0
i = 1
i - s = 1
(i - s + 6) MOD 6 = 1
s = i = 1

s = 1
i = 4
(i - s + 6) MOD 6 = 3
s = 4

s = 4
i = 4
i - s = 0	# but distance = 6
(i - s + 6) MOD 6 = 0
s = 4

s = 4
i  = 5
i - s = 1
(i - s + 6) MOD 6 = 1
s = 5

s = 5
i = 4
i - s = -1
(i - s + 6) MOD 6 = 5

s = 4

---------------

s = 0
i = 5
d = (i - s + 6) MOD 6 = 5
s = 5		# s = (s + d) MOD 6 = 5 MOD 6 = 5

s = 5
i = 5
(i - s + 6) MOD 6 = 0	# so +6
s = 5		# s = (5 + 0) MOD 6 = 5

(..repeat 4 more times)

5+6+6+6+6+6 = 35

+ (Z_6)
x 0 1 2 3 4 5
0 0 1 2 3 4 5
1 1 2 3 4 5 0
2 2 3 4 5 0 1
3 3 4 5 0 1 2
4 4 5 0 1 2 3
5 5 0 1 2 3 4

x (Z_6)
x 0 1 2 3 4 5
0 0 0 0 0 0 0
1 0 1 2 3 4 5
2 0 2 4 1 3 4
3 0 3 1 4 2 5
4 0 4 3 2 1 2
5 0 5 4 3 2 1

-------------------

modular distance

min of (r, m - r)
where r = (a - b) mod m

NOT the right equation - the distance goes forward AND backwards, and I need only forward

------------------------

imagine a clock with 6 digits on it instead of 12, with 6 at the top

```
           6
        5     1
        4     2
           3
```

starting from 6, the distance from 6 to n is the same as n:

6 to 1: 1 away
6 to 2: 2 away
6 to 3: 3 away
6 to 4: 4 away
6 to 5: 5 away
6 to 6: 6 away

now imagine the same clock is rotated from 2's perspective:

```
           2
        1     3
        6     4
           5
```

now it's:

2 to 1: 5 away
2 to 2: 6 away
2 to 3: 1 away
2 to 4: 2 away
2 to 5: 3 away
2 to 6: 4 away

exactly the same as 6's perspective, but the distances all shifted down by 2 places in the list

from 6's perspective, d = n
from 2's perspective, d = (n - 2) but wrap around after 0

------------------------

x 1 2 3 4 5 6   i
1 6 1 2 3 4 5
2 5 6 1 2 3 4
3 4 5 6 1 2 3
4 3 4 5 6 1 2
5 2 3 4 5 6 1
6 1 2 3 4 5 6
s


