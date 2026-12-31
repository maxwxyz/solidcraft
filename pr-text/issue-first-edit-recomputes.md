# The first edit of a design computes every later part again when bodies have automatic names

Found while testing #36919. The cause is not in that change: the numbers below are from `a5a2ebbfa8`, before it.

## Steps

1. Make 20 components, each with one 10 × 10 × 10 mm box, 20 mm apart. Leave the body names as SolidCraft gives them (Body1, Body2 and so on).
2. Change the length of the second box to 12 mm (`timeline.edit`).
3. Change it again, to 13 mm.

## Result

The reply of `timeline.edit` says how many features were computed and how many were taken from the cache:

| body names | first change: computed, reused | second change: computed, reused |
|---|---|---|
| automatic | 19, 0 | 1, 18 |
| given (`body_name`) | 1, 18 | 1, 18 |

It is the same right after making the design and after saving and opening it.

## Expected

The first change computes one feature and reuses the 18 after it, as it does when the bodies have given names. The later boxes read nothing of the one that changed.

## Why it matters

The parts here are boxes, so nobody notices. In a design whose later parts take long to compute, the first change costs as much as computing all of them. For a design open for viewing (#36919) it also means that parts the change does not concern are computed and then held in memory.

## Not looked into

Why the automatic names make the difference.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01RGjLx6LcQ933vvjJsqV6xz
