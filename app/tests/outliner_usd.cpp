// Exercise the Outliner widget with a proxy and a lazy USD hierarchy.
// Linux, from the repository root with Qt 6 and moc on PATH:
// moc app/src/panels.h -o moc_panels.cpp
// g++ -std=c++20 -fPIC -ffunction-sections -fdata-sections -Wl,--gc-sections -Iapp/src app/tests/outliner_usd.cpp app/src/outlinerpanel.cpp moc_panels.cpp $(pkg-config --cflags --libs Qt6Widgets) -o outliner_usd
#include "panels.h"
#include "host.h"
#include "icons.h"
#include "usdui.h"
#include <QApplication>
#include <QTreeWidget>

namespace az {
Panel::Panel(QWidget* parent) : QWidget(parent) {}
void Panel::showEvent(QShowEvent*) {}
void Panel::schedule() {}
QIcon icon(const QString&, int) { return {}; }
void usd_prim_menu(QMenu*, const QString&, QWidget*) {}
void usd_node_menu(QMenu*, const QString&) {}
QJsonValue mel(const QString&) { return {}; }
int renames = 0;
bool accept_rename = false;
QJsonValue exec(const QString& name, const QJsonObject&) {
    if (name == "rename") {
        ++renames;
        if (accept_rename) return QString("renamed");
    }
    return QJsonValue::Undefined;
}
QJsonValue query(const char* what, const QString&) {
    if (QString(what) != "outliner") return {};
    return QJsonArray{QJsonObject{{"name", "proxy"}, {"path", "|proxy"}, {"uuid", "proxy-id"},
                                  {"icon", "transform"}, {"usdShape", "|proxy|shape"}}};
}
QJsonValue ask(const QString& name, const QJsonObject& call) {
    if (name != "usdPrim") return {};
    const QString key = call["args"].toArray().first().toString();
    if (key == "|proxy|shape,/") return QJsonArray{QJsonObject{{"name", "Root"}, {"path", "/Root"}, {"kids", true}}};
    if (key == "|proxy|shape,/Root") return QJsonArray{QJsonObject{{"name", "Leaf"}, {"path", "/Root/Leaf"}}};
    return {};
}
class TestOutliner : public Outliner {
public:
    using Outliner::refresh;
};
}

int main(int argc, char** argv) {
    QApplication app(argc, argv);
    az::TestOutliner panel;
    panel.refresh();
    auto* tree = panel.findChild<QTreeWidget*>("outliner");
    auto proxy = [&] { return tree->topLevelItem(0); };
    proxy()->setText(0, "rejected");
    if (proxy()->text(0) != "proxy" || az::renames != 1) return 3;
    for (const char* text : {"", "   ", "  proxy  "}) {
        proxy()->setText(0, text);
        if (proxy()->text(0) != "proxy" || az::renames != 1) return 4;
    }
    {
        const QSignalBlocker block(tree);
        proxy()->setData(0, Qt::UserRole, "|ns:proxy");
    }
    proxy()->setText(0, "ns:proxy");
    if (proxy()->text(0) != "proxy" || az::renames != 1) return 5;
    proxy()->setData(0, Qt::UserRole, "|proxy");
    proxy()->setExpanded(true);
    app.processEvents();
    if (!proxy()->isExpanded() || !proxy()->childCount() || proxy()->child(0)->text(0) != "Root") return 1;
    proxy()->child(0)->setExpanded(true);
    app.processEvents();
    auto* root = proxy()->child(0);
    root->setText(0, "rejected");
    if (root->text(0) != "Root" || az::renames != 2) return 6;
    az::accept_rename = true;
    proxy()->setText(0, "renamed");
    if (proxy()->text(0) != "renamed" || az::renames != 3) return 7;
    return root->isExpanded() && root->childCount() && root->child(0)->text(0) == "Leaf" ? 0 : 2;
}
