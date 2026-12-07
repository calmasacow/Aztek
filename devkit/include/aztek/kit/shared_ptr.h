// Aztek plug-in kit: a reference-counted pointer for shared plug-in values.
#pragma once

#include <cstddef>
#include <memory>
#include <type_traits>
#include <utility>

// A shared-ownership pointer with the reference's spelling. The stored pointer and its control block come from
// std::shared_ptr; the comparisons and pointer casts are the ones the reference documents.
template <class T>
class MSharedPtr {
public:
    typedef T element_type;

    constexpr MSharedPtr() noexcept {}
    constexpr MSharedPtr(std::nullptr_t) noexcept {}

    template <class U, typename std::enable_if<std::is_convertible<U*, T*>::value, int>::type = 0>
    explicit MSharedPtr(U* ptr) : ptr_(ptr) {}

    template <class U, class Deleter, typename std::enable_if<std::is_convertible<U*, T*>::value, int>::type = 0>
    MSharedPtr(U* ptr, Deleter deleter) : ptr_(ptr, deleter) {}

    template <class Deleter>
    MSharedPtr(std::nullptr_t ptr, Deleter deleter) : ptr_(ptr, deleter) {}

    template <class U>
    MSharedPtr(const MSharedPtr<U>& rhs, element_type* ptr) noexcept : ptr_(rhs.ptr_, ptr) {}

    MSharedPtr(const MSharedPtr& rhs) noexcept = default;

    template <class U, typename std::enable_if<std::is_convertible<U*, T*>::value, int>::type = 0>
    MSharedPtr(const MSharedPtr<U>& rhs) noexcept : ptr_(rhs.ptr_) {}

    MSharedPtr(MSharedPtr&& rhs) noexcept = default;

    template <class U, typename std::enable_if<std::is_convertible<U*, T*>::value, int>::type = 0>
    MSharedPtr(MSharedPtr<U>&& rhs) noexcept : ptr_(std::move(rhs.ptr_)) {}

    MSharedPtr& operator=(const MSharedPtr& rhs) noexcept = default;

    template <class U, typename std::enable_if<std::is_convertible<U*, T*>::value, int>::type = 0>
    MSharedPtr& operator=(const MSharedPtr<U>& rhs) noexcept {
        ptr_ = rhs.ptr_;
        return *this;
    }

    MSharedPtr& operator=(MSharedPtr&& rhs) noexcept = default;

    template <class U, typename std::enable_if<std::is_convertible<U*, T*>::value, int>::type = 0>
    MSharedPtr& operator=(MSharedPtr<U>&& rhs) noexcept {
        ptr_ = std::move(rhs.ptr_);
        return *this;
    }

    T* get() const noexcept { return ptr_.get(); }
    T* operator->() const noexcept { return ptr_.get(); }
    decltype(auto) operator*() const { return *ptr_; }
    explicit operator bool() const noexcept { return ptr_.get() != 0; }

    void reset() noexcept { ptr_.reset(); }

    template <class U, typename std::enable_if<std::is_convertible<U*, T*>::value, int>::type = 0>
    void reset(U* ptr) { ptr_.reset(ptr); }

    template <class U, class Deleter, typename std::enable_if<std::is_convertible<U*, T*>::value, int>::type = 0>
    void reset(U* ptr, Deleter deleter) { ptr_.reset(ptr, deleter); }

    template <class U>
    bool operator==(const MSharedPtr<U>& rhs) const noexcept { return get() == rhs.get(); }
    template <class U>
    bool operator!=(const MSharedPtr<U>& rhs) const noexcept { return get() != rhs.get(); }
    template <class U>
    bool operator<(const MSharedPtr<U>& rhs) const noexcept { return get() < rhs.get(); }
    template <class U>
    bool operator>(const MSharedPtr<U>& rhs) const noexcept { return rhs.get() < get(); }
    template <class U>
    bool operator<=(const MSharedPtr<U>& rhs) const noexcept { return !(rhs.get() < get()); }
    template <class U>
    bool operator>=(const MSharedPtr<U>& rhs) const noexcept { return !(get() < rhs.get()); }

    template <class U>
    static MSharedPtr<T> static_pointer_cast(const MSharedPtr<U>& rhs) noexcept {
        return MSharedPtr<T>(std::static_pointer_cast<T>(rhs.ptr_));
    }
    template <class U>
    static MSharedPtr<T> static_pointer_cast(MSharedPtr<U>&& rhs) noexcept {
        return MSharedPtr<T>(std::static_pointer_cast<T>(std::move(rhs.ptr_)));
    }
    template <class U>
    static MSharedPtr<T> dynamic_pointer_cast(const MSharedPtr<U>& rhs) noexcept {
        return MSharedPtr<T>(std::dynamic_pointer_cast<T>(rhs.ptr_));
    }
    template <class U>
    static MSharedPtr<T> dynamic_pointer_cast(MSharedPtr<U>&& rhs) noexcept {
        return MSharedPtr<T>(std::dynamic_pointer_cast<T>(std::move(rhs.ptr_)));
    }
    template <class U>
    static MSharedPtr<T> const_pointer_cast(const MSharedPtr<U>& rhs) noexcept {
        return MSharedPtr<T>(std::const_pointer_cast<T>(rhs.ptr_));
    }
    template <class U>
    static MSharedPtr<T> const_pointer_cast(MSharedPtr<U>&& rhs) noexcept {
        return MSharedPtr<T>(std::const_pointer_cast<T>(std::move(rhs.ptr_)));
    }
    template <class U>
    static MSharedPtr<T> reinterpret_pointer_cast(const MSharedPtr<U>& rhs) noexcept {
        return MSharedPtr<T>(std::shared_ptr<T>(rhs.ptr_, reinterpret_cast<T*>(rhs.get())));
    }
    template <class U>
    static MSharedPtr<T> reinterpret_pointer_cast(MSharedPtr<U>&& rhs) noexcept {
        std::shared_ptr<U> moved = std::move(rhs.ptr_);
        return MSharedPtr<T>(std::shared_ptr<T>(moved, reinterpret_cast<T*>(moved.get())));
    }

    template <class... Args>
    static MSharedPtr<T> make(Args&&... args) {
        return MSharedPtr<T>(std::make_shared<T>(std::forward<Args>(args)...));
    }

    // The kit's own: hand the value to a kit interface that takes a std::shared_ptr.
    operator std::shared_ptr<T>() const { return ptr_; }
    const std::shared_ptr<T>& azShared() const { return ptr_; }

private:
    template <class U>
    friend class MSharedPtr;
    explicit MSharedPtr(std::shared_ptr<T> ptr) noexcept : ptr_(std::move(ptr)) {}

    std::shared_ptr<T> ptr_;
};
