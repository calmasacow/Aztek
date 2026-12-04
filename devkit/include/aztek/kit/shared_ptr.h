// Aztek plug-in kit: a reference-counted pointer for shared plug-in values.
#pragma once
#include <memory>

template <class T>
using MSharedPtr = std::shared_ptr<T>;
