<!-- Title: A feature keeps the old reason after its parameter fails for another one -->

## What happens

A feature that uses a parameter without a value shows why the parameter has none. When the parameter fails a second time for another reason, the feature still shows the first reason. The parameter list shows the right one.

## Steps

1. New design. Add the parameters `n` = 2, `q` = 4 and `k` = `10 mm / n + sqrt(q) * 1 mm`.
2. Create a box with the length `k`.
3. Set `n` to 0. The box fails with "parameter `k`: division by zero". That is right.
4. Set `n` back to 2. The box is built again.
5. Set `q` to -1.

**Expected:** the box fails with "parameter `k`: sqrt of a negative number", as the parameter list says for `k`.

**Actual:** the box fails with "parameter `k`: division by zero", although `n` is 2.

Without steps 3 and 4 the message is right.

## Version

v0.73.0, Linux, with the command-line tool.

## Cause

The failed result of the feature is kept under a key that says only that `k` has no value, not why. The second failure finds the result of the first. A feature whose sketch failed is not kept for the same reason, a feature whose parameter failed is.
