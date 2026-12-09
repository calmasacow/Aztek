# Pilot findings: the value group and the type bridge

Status: Phase 1 pilot, first attempt. Date: 09/12/2026.

## What was delivered

The three unit classes were made independent of the 2.0 module and merged in `0efc21bd`:

- `MAngle`, `MDistance`, `MTime` and `MTimeArray` now come from a private `om1_values.py` loaded before `om1.py`.
- No `_om2.MAngle`, `_om2.MDistance` or `_om2.MTime` remains in the 1.0 modules.
- The direct classes are complete against the 1.0 tests, not stubs.
- Passing: `python_api_mangle`, `python_api_mdistance`, `python_api_mtime`, `python_api_mtimearray`,
  `python_api_marglist`, `python_api_mfnunitattribute`, `python_api_v1`, `python_api`, `python_api_mdatablock`,
  `python_api_mdatahandle`.

This is the first real proof that a 1.0 class can live without its 2.0 class.

## What the value group exposed

The next attempt made `MVector`, `MFloatVector`, `MPoint`, `MFloatPoint`, `MColor`, `MMatrix` and `MFloatMatrix`
private and rebound the 1.0 classes to them. The unit tests passed, but the aggregate 1.0 test failed:

- `dp.inclusiveMatrix()` returned an `aztek.api.OpenAztek.MMatrix`, not the 1.0 class. The old `_to1` converted it
  by assigning `__class__`; that only works when the 1.0 class is a subclass of the 2.0 class. The private class is
  not, so the assignment fails and the value stays 2.0. `m(3, 0)` then fails because the 2.0 matrix has no
  `__call__`.
- Even with a copy conversion, `MFnDagNode.setObjectColor` failed: the 2.0 method checks
  `isinstance(color, MColor)` against the 2.0 `MColor`; a 1.0 `MColor` from the private class is not an instance of
  it, so the method took the wrong branch and raised `TypeError`.

Both failures have the same root cause: **the 1.0 classes are not only implementations, they are the types that 2.0
methods check and return.** The wrapper architecture is load-bearing in two places:

1. `isinstance(value, _om2.X)` and `type(value) is _om2.X` in the 2.0 methods;
2. `_to1` converting a returned 2.0 object in place by `__class__` assignment.

A 1.0 class that is not a subclass of its 2.0 class breaks both. Multiple inheritance from the private and 2.0 classes
does not solve it: both use `__slots__`, and Python raises "multiple bases have instance lay-out conflict".

The value group change was reverted; the tree is green at `0efc21bd`. No partial value classes were merged.

## The type bridge decision

The migration needs a type bridge before any class group that exchanges value objects. Three options:

### A. Subclass the 2.0 class for storage, override the behavior (recommended for the pilot)

The private class subclasses the 2.0 class only to keep its layout and type identity; every method is overridden by
the private implementation. The 1.0 class is therefore an instance of the 2.0 class, so `isinstance` and `_to1` keep
working, while the behavior is 1.0-owned.

- Pros: no 2.0 code changes; `isinstance` and `_to1` work; the smallest pilot change.
- Cons: the 1.0 class still inherits the 2.0 class's layout, not its behavior. It is a bridge, not full independence.
- Measure: whether every method can be overridden cleanly, and whether any 2.0 method reaches a 2.0 value through a
  path the override misses.

### B. A 2.0 compatibility patch

Change the 2.0 methods that check value types to duck-type them (`hasattr(color, "r")` instead of
`isinstance(color, MColor)`), and make `_to1` construct rather than reassign. This is a bounded change to 2.0, not
new 2.0 feature work.

- Pros: the 1.0 classes become truly independent; no layout inheritance.
- Cons: touches 2.0, which is frozen. Needs the maintainer's explicit approval. The number of `isinstance` sites must
  be counted first.

### C. Rewrite the 1.0 function-set methods that exchange values

Each 1.0 method that takes or returns a pilot value gets a 1.0 body, instead of inheriting the 2.0 method.

- Pros: no 2.0 change, no bridge.
- Cons: large; it moves the work from the value classes to every function set that touches them. The pilot would grow
  into Phase 3.

## Recommendation

Prototype **A** on the value group first, because it is the only option that keeps the tree green without touching the
frozen 2.0 code. Count the `isinstance`/type-check sites in 2.0 in parallel; if A leaks through those sites, use the
count to decide whether **B** is small enough to approve. Keep **C** as the fallback if neither bridge holds.

Do not start the value group again until the bridge is chosen and measured.
