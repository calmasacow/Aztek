# Python API 1.0: MMessage and MConditionMessage, written for 1.0.
#
# The callback registry, condition jobs and current-callback state are 1.0-owned.
# Other 1.0 message classes still use the baseline wrappers while their group is
# migrated; the hooks below let MMessage remove and query their callbacks too.

import aztek.cmds as _cmds


def _fail(message="(kInvalidParameter): Object is incompatible with this method"):
    raise RuntimeError(message)


_callbacks = {}
# The still-wrapped 2.0 message classes hand out small callback ids. Start the
# 1.0 registry high so removing one cannot accidentally remove the other.
_next_id = 1 << 30
_current = [0]
_registering = [False]
_fallback_remove = None
_fallback_current = None
_fallback_node = None
_fallback_registering = None
_fallback_set_registering = None
_fallback_stop_registering = None


def _msg_set_fallbacks(remove, current, node, registering, set_registering, stop_registering):
    """Connect the 1.0 registry to the still-wrapped message classes for their own callbacks."""
    global _fallback_remove, _fallback_current, _fallback_node
    global _fallback_registering, _fallback_set_registering, _fallback_stop_registering
    _fallback_remove = remove
    _fallback_current = current
    _fallback_node = node
    _fallback_registering = registering
    _fallback_set_registering = set_registering
    _fallback_stop_registering = stop_registering


def _new_id():
    global _next_id
    _next_id += 1
    return _next_id


class MMessage:
    """The reference's message base: callback removal, the current callback, and the script-registration flag."""

    __module__ = "aztek.OpenAztek"

    kDefaultAction = 0
    kDoNotDoAction = 1
    kDoAction = 2

    @staticmethod
    def removeCallback(id):
        try:
            key = int(id)
        except (TypeError, ValueError):
            key = id
        record = _callbacks.pop(key, None)
        if record is not None:
            for job in record.get("jobs", ()):
                try:
                    _cmds.scriptJob(kill=job, force=True)
                except Exception:
                    pass
            record["function"] = None
            return None
        if _fallback_remove is not None:
            return _fallback_remove(key)
        _fail("No such callback")

    @staticmethod
    def removeCallbacks(ids):
        for id in list(ids):
            MMessage.removeCallback(id)
        return None

    @staticmethod
    def currentCallbackId():
        if _current[0]:
            return _current[0]
        return _fallback_current() if _fallback_current is not None else 0

    @staticmethod
    def nodeCallbacks(node):
        if _fallback_node is not None:
            return _fallback_node(node)
        return []

    @staticmethod
    def registeringCallableScript():
        return bool(_registering[0] or (_fallback_registering() if _fallback_registering is not None else False))

    @staticmethod
    def setRegisteringCallableScript():
        _registering[0] = True
        if _fallback_set_registering is not None:
            _fallback_set_registering()
        return None

    @staticmethod
    def stopRegisteringCallableScript():
        _registering[0] = False
        if _fallback_stop_registering is not None:
            _fallback_stop_registering()
        return None


class MConditionMessage(MMessage):
    """Condition names, their current state, and callbacks when a condition changes."""

    __module__ = "aztek.OpenAztek"

    @staticmethod
    def className():
        return "MConditionMessage"

    @staticmethod
    def addConditionCallback(condition, function, clientData=None):
        if not callable(function):
            _fail("(kInvalidParameter): The callback is not callable")
        name = str(condition)
        if name not in MConditionMessage.getConditionNames():
            _fail("(kInvalidParameter): no condition named %s" % name)
        id = _new_id()
        record = {"function": function, "client": clientData, "node": -1, "jobs": []}

        def fire(state):
            fn = record["function"]
            if fn is None:
                return
            was = _current[0]
            _current[0] = id
            try:
                fn(state, clientData)
            finally:
                _current[0] = was

        try:
            record["jobs"].append(_cmds.scriptJob(conditionTrue=[name, lambda: fire(True)]))
            record["jobs"].append(_cmds.scriptJob(conditionFalse=[name, lambda: fire(False)]))
        except Exception:
            for job in record["jobs"]:
                try:
                    _cmds.scriptJob(kill=job, force=True)
                except Exception:
                    pass
            raise
        _callbacks[id] = record
        return id

    @staticmethod
    def getConditionNames(names=None):
        values = list(_cmds.scriptJob(listConditions=True) or [])
        if names is None:
            return values
        names[:] = values
        return None

    @staticmethod
    def getConditionState(condition):
        return bool(_cmds.isTrue(str(condition)))
