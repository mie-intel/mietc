import sys

text = sys.stdin.read()
parts = text.split(" ")
assert len(parts) == 2 and text.endswith("\n")
a, b = int(parts[0]), int(parts[1])
assert 1 <= a <= 10**9 and 1 <= b <= 10**9
