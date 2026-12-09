# Pilot findings: the value group and the type strategy

Status: Phase 1. Type strategy C chosen. Date: 09/12/2026.

## What was delivered

The three unit classes were made independent of the 2.0 module and merged in `0efc21bd`:

- `MAngle`, `MDistance`, `MTime` and `MTimeArray` come from a private `om1_values.py` loaded before `om1.py`.
- No `_om2.MAngle`, `_om2.MDistance` or `_om2.MTime` remains in the 1.0 modules.
- The direct classes are complete against the 1.0 tests, not stubs.
- Passing: `python_api_mangle`, `python_api_mdistance`, `python_api_mtime`, `python_api_mtimearray`,
  `python_api_marglist`, `python_api_mfnunitattribute`, `python_api_v1`, `python_api`, `python_api_mdatablock`,
  `python_api_mdatahandle`.

That is a working 1.0 class with no 2.0 class behind it.

## What the value group exposed

The next attempt made `MVector`, `MFloatVector`, `MPoint`, `MFloatPoint`, `MColor`, `MMatrix` and `MFloatMatrix`
private and rebound the 1.0 classes to them. The unit tests passed, but the aggregate 1.0 test failed:

- `dp.inclusiveMatrix()` returned an `aztek.api.OpenAztek.MMatrix`, not the 1.0 class. The old `_to1` converted it
  by assigning `__class__`; that only works when the 1.0 class is a subclass of the 2.0 class. The private class is
  not, so the value stayed 2.0. `m(3, 0)` then failed because the 2.0 matrix has no `__call__`.
- `MFnDagNode.setObjectColor` failed: the 2.0 method checks `isinstance(color, MColor)` against the 2.0 `MColor`; a
  1.0 `MColor` from the private class is not an instance of it, so the method took the wrong branch and raised
  `TypeError`.

Both failures have the same root cause: **the 1.0 classes are not only implementations, they are the types that 2.0
methods check and return.** The wrapper architecture is load-bearing in two places:

1. `isinstance(value, _om2.X)` and `type(value) is _om2.X` in the 2.0 methods;
2. `_to1` converting a returned 2.0 object in place by `__class__` assignment.

A 1.0 class that is not a subclass of its 2.0 class breaks both. Multiple inheritance from the private and 2.0 classes
does not solve it: both use `__slots__`, and Python raises "multiple bases have instance lay-out conflict".

The value group change was reverted; the tree is green at `0efc21bd`. No partial value classes were merged.

## Why C, and why the other bridges are rejected

The reference's 1.0 API is generated from the C++ headers. Each 1.0 class is its own Python proxy over the C++ object;
it does not inherit from, wrap or share layout with a 2.0 class. The 2.0 API is a separate hand-written surface.
There is no 1.0-over-2.0 relationship at all.

Against that model:

| Strategy | Layout | Behavior | Dependency | Resembles real 1.0? |
| --- | --- | --- | --- | --- |
| T-A: 1.0 subclasses 2.0 for layout | 2.0 class layout | private methods over a 2.0 subclass | 2.0 layout and `isinstance` | No |
| T-B: patch 2.0 to duck-type 1.0 values | 1.0 layout | 1.0 values, 2.0 function-set methods patched | patched 2.0 | Partly |
| **C: 1.0 classes and callers are 1.0-owned** | **1.0 layout** | **1.0 methods, direct over the core** | **none** | **Yes** |

T-A is rejected because it keeps the 2.0 class in the 1.0 path. T-B is rejected because it edits the frozen 2.0 and
still leaves 1.0 function sets inheriting 2.0 methods. **C is chosen**: the class and the 1.0 callers that exchange it
move together, so there is no 2.0 inheritance, no 2.0 `isinstance` and no `_to1` `__class__` conversion for a 1.0
value.

The fully faithful version of C is the Phase 2 generator: it produces each 1.0 class and its caller methods from the
C++ manifest, the way the reference's 1.0 is generated from C++. C is the manual pilot of that generator, not a detour
from it.

## What C means for the pilot

The pilot is no longer just the value classes. It is a vertical slice:

- value classes: `MDistance`, `MAngle`, `MTime`, `MVector`, `MFloatVector`, `MPoint`, `MFloatPoint`, `MMatrix`,
  `MFloatMatrix`, `MColor`, and their arrays;
- the 1.0 callers that exchange them: `MFnDagNode` object colour, `MPlug` value accessors (`as*` and `set*`),
  `MScriptUtil` matrix and array helpers, `MDataHandle` unit and value accessors;
- one array with pointer arguments and one out-argument path.

The units are already delivered. The next implementation starts with `MVector`, `MFloatVector`, `MPoint`,
`MFloatPoint`, `MColor`, `MMatrix` and `MFloatMatrix` **plus the 1.0 caller methods in the slice**, and does not stop
until every one of them is Tier 1 complete and tested.

The pilot must prove:

- Binding A carries the slice;
- no `_om2` in the slice;
- no `isinstance(value, 2.0-class)` and no `_to1` `__class__` conversion for the slice;
- the measured cost per class, per member, per caller and per out-argument form.

The old T-A/T-B attempts are not to be repeated.
