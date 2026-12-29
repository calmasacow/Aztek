// g++ -std=c++20 -fPIC -ffunction-sections -fdata-sections -Wl,--gc-sections app/tests/shelf_migration.cpp $(pkg-config --cflags --libs Qt6Widgets) -o /tmp/shelf-test && /tmp/shelf-test
#include "../src/shelves.cpp"
#include <QTemporaryDir>
#include <cassert>

int main() {
    using namespace az;
    QTemporaryDir dir;
    assert(dir.isValid());
    const auto old = former_defaults();
    assert(migrate_shelves(old, dir.path()) == ShelfBar::defaults());
    for (const char* field : {"icon", "language", "annotation"}) {
        auto saved = old;
        auto tab = saved.first().toObject();
        auto items = tab["items"].toArray();
        auto button = items.first().toObject();
        button[field] = "custom";
        items[0] = button;
        tab["items"] = items;
        saved[0] = tab;
        assert(migrate_shelves(saved, dir.path()).first() == tab);
    }
    for (const char* name : {"FX", "FX Caching", "FX_Caching", "fx"}) {
        auto saved = old;
        saved.append(shelf(name, {}));
        const auto result = migrate_shelves(saved, dir.path());
        assert(result.size() == saved.size() && result.last() == saved.last());
        QFile file(dir.filePath(shelf_file(name)));
        assert(file.open(QIODevice::NewOnly | QIODevice::WriteOnly));
        assert(migrate_shelves(old, dir.path()).size() == old.size());
        assert(migrate_shelves({}, dir.path()).size() == ShelfBar::defaults().size() - 1);
        assert(file.remove());
    }
    // Later buttons: a shelf as it was before them takes them, a changed one stays as it is.
    const auto now = ShelfBar::defaults();
    assert(add_later_buttons(now) == now);
    auto rigging = [&](const QJsonArray& tabs) {
        for (const QJsonValue& v : tabs)
            if (v["name"] == "Rigging") return v.toObject();
        return QJsonObject();
    };
    auto before = rigging(now);
    auto items = before["items"].toArray();
    for (int i = items.size() - 1; i >= 0; --i)
        if (items.at(i)["command"] == "QuickRigEditor;") items.removeAt(i);
    before["items"] = items;
    assert(before != rigging(now));
    assert(add_later_buttons({before}).first() == rigging(now));
    auto changed = before;
    items.removeLast();
    changed["items"] = items;
    assert(add_later_buttons({changed}).first() == changed);
}
