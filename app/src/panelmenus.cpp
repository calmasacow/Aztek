// A model panel's menus: View, Shading, Lighting, Renderer, Show, Panels, and its icon bar. Each panel keeps its own
// settings.
#include "viewport.h"
#include "dopesheet.h"
#include "editors.h"
#include "grapheditor.h"
#include "host.h"
#include "icons.h"
#include "nodeeditor.h"
#include "panels.h"
#include "renderui.h"
#include "widgets.h"

#include <QPointer>
#include <QAction>
#include <QActionGroup>
#include <QFileDialog>
#include <QInputDialog>
#include <QJsonArray>
#include <QJsonDocument>
#include <QLineEdit>
#include <QMenu>
#include <QMenuBar>
#include <QSettings>
#include <cmath>
#include <QStackedLayout>
#include <QToolBar>
#include <QToolButton>
#include <QTimer>
#include <QSignalBlocker>

namespace az {

namespace {

QString disp_json(const char* key, bool on) {
    return QString("{\"%1\":%2}").arg(key, on ? "true" : "false");
}

// A checkable item for one display setting, reading the view when its menu opens.
QAction* flag_item(QMenu* m, ViewportWidget* v, const QString& label, const char* key, QHash<QString, QAction*>& items) {
    QAction* a = m->addAction(label);
    a->setCheckable(true);
    QString k = key;
    QObject::connect(a, &QAction::triggered, m, [v, k](bool on) { v->set("disp", disp_json(k.toUtf8().constData(), on)); });
    items[k] = a;
    return a;
}

PanelLayout* layout_of(QWidget* w) {
    for (QWidget* p = w; p; p = p->parentWidget())
        if (auto* pl = qobject_cast<PanelLayout*>(p)) return pl;
    return nullptr;
}

} // namespace

void ModelPanel::set_panel_type(const QString& type) {
    QWidget* show = view_;
    if (type != "model") {
        if (!others_.contains(type)) {
            QWidget* w = nullptr;
            if (type == "outliner") w = new Outliner(this);
            else if (type == "graph") w = new GraphEditor(this);
            else if (type == "dope") w = new DopeSheet(this);
            else if (type == "node") w = new NodeEditor(this);
            else if (type == "hypershade") w = make_hypershade(this);
            else if (type == "render") w = make_render_view(this);
            else if (type == "relationship" || type == "sets") w = make_relationship_editor(this, "sets");
            else if (type == "hypergraph") w = make_editor_window("hypergraphHierarchy", this);
            if (!w) return;
            w->setWindowFlags(Qt::Widget);
            stack_->addWidget(w);
            others_[type] = w;
        }
        show = others_[type];
    }
    type_ = type;
    stack_->setCurrentWidget(show);
    bar_->setVisible(type == "model");
}

QList<QAction*> ModelPanel::panel_menu_actions() const {
    return menus_->actions();
}

void ModelPanel::build_menus() {
    auto* v = view_;
    auto set = [v](const char* k, const QString& j) { return [v, k, j] { v->set(k, j); }; };
    auto* flags = new QHash<QString, QAction*>();
    auto sync_flags = [v, flags] {
        QJsonObject d = parse(v->get("disp")).toObject();
        for (auto it = flags->begin(); it != flags->end(); ++it)
            if (d.contains(it.key())) it.value()->setChecked(d[it.key()].toBool());
    };

    // View: cameras first.
    QMenu* view = menus_->addMenu("View");
    QMenu* select_cam = nullptr;
    view->addAction("Select Camera", [v] { exec("select", QJsonObject{{"args", QJsonArray{v->get("camera").remove('"')}}}); });
    view->addAction("Previous View\t[", set("viewUndo", "true"));
    view->addAction("Next View\t]", set("viewRedo", "true"));
    view->addAction("Default View", set("home", "true"));
    view->addAction("Look at Selection", set("frame", "\"selection\""));
    view->addAction("Frame All\tA", set("frame", "\"all\""));
    view->addAction("Frame Selection\tF", set("frame", "\"selection\""));
    view->addSeparator();
    view->addAction("Look Through Selected", [v] {
        QJsonArray sel = state()["selection"].toArray();
        if (sel.isEmpty()) {
            log("// Warning: select a camera to look through //", 4);
            return;
        }
        QString c = sel.last().toString();
        if (!ask("listLights", QJsonObject{{"selection", true}}).toArray().isEmpty()) {
            exec("lookThru", QJsonObject{{"args", QJsonArray{c}}});
            return;
        }
        if (ask("camera", QJsonObject{{"args", QJsonArray{c}}, {"query", true}, {"queried", QJsonArray{"focalLength"}}}).isUndefined()) {
            log(QString("// Warning: %1 is not a camera //").arg(c), 4);
            return;
        }
        exec("lookThru", QJsonObject{{"args", QJsonArray{c}}});
    });
    view->addAction("Camera Attribute Editor...", [v] {
        exec("select", QJsonObject{{"args", QJsonArray{v->get("camera").remove('"')}}});
        mel("AttributeEditor;");
    });
    QMenu* tools = view->addMenu("Camera Tools");
    struct T { const char* label; const char* cmd; };
    for (T t : {T{"Tumble Tool", "TumbleTool;"}, T{"Track Tool", "TrackTool;"}, T{"Dolly Tool", "DollyTool;"}, T{"Zoom Tool", "ZoomTool;"}, T{"Roll Tool", "RollTool;"}, T{"Yaw-Pitch Tool", "YawPitchTool;"}}) {
        QString c = t.cmd;
        tools->addAction(t.label, [c] { mel(c); });
    }
    // The camera's 2D pan and zoom on its film (panZoom and the camera's attributes).
    QMenu* pz = view->addMenu("2D Pan/Zoom");
    connect(pz, &QMenu::aboutToShow, this, [v, pz] {
        pz->clear();
        QString cam = v->get("camera").remove('"');
        QJsonArray shapes = ask("listRelatives", QJsonObject{{"args", QJsonArray{cam}}, {"shapes", true}}).toArray();
        QString shape = shapes.isEmpty() ? cam : shapes.at(0).toString();
        bool on = ask("getAttr", QJsonObject{{"args", QJsonArray{shape + ".panZoomEnabled"}}}).toBool();
        QAction* en = pz->addAction("Enable 2D Pan/Zoom", [shape, on] { exec("setAttr", QJsonObject{{"args", QJsonArray{shape + ".panZoomEnabled", !on}}}); });
        en->setCheckable(true);
        en->setChecked(on);
        pz->addAction("Zoom In", [cam] { exec("panZoom", QJsonObject{{"args", QJsonArray{cam}}, {"zoomRatio", 0.8}}); });
        pz->addAction("Zoom Out", [cam] { exec("panZoom", QJsonObject{{"args", QJsonArray{cam}}, {"zoomRatio", 1.25}}); });
        pz->addAction("Reset 2D Pan/Zoom", [cam] {
            exec("panZoom", QJsonObject{{"args", QJsonArray{cam}}, {"absolute", true}, {"rightDistance", 0.0}, {"upDistance", 0.0}, {"zoomRatio", 1.0}});
        });
    });
    QMenu* bookmarks = view->addMenu("Bookmarks");
    connect(bookmarks, &QMenu::aboutToShow, this, [this, v, bookmarks] {
        bookmarks->clear();
        bookmarks->addAction("Add Bookmark...", [this, v] {
            bool ok = false;
            QString n = QInputDialog::getText(this, "Add Bookmark", "Name:", QLineEdit::Normal, "cameraView1", &ok);
            if (!ok || n.isEmpty()) return;
            QSettings s;
            s.beginGroup("bookmarks/" + v->get("camera").remove('"'));
            s.setValue(n, v->get("camState"));
        });
        bookmarks->addSeparator();
        QSettings s;
        s.beginGroup("bookmarks/" + v->get("camera").remove('"'));
        for (const QString& k : s.childKeys()) {
            QString st = s.value(k).toString();
            bookmarks->addAction(k, [v, st] { v->set("camState", st); });
        }
    });
    QMenu* planes = view->addMenu("Image Plane");
    planes->addAction("Import Image...", [this, v] {
        QString f = QFileDialog::getOpenFileName(this, "Import Image", QString(), "Images (*.png *.jpg *.jpeg *.tif *.tiff *.exr *.tga *.bmp);;All files (*)");
        if (!f.isEmpty()) exec("imagePlane", QJsonObject{{"camera", v->get("camera").remove('"')}, {"fileName", f}});
    });
    planes->addAction("Image Plane Attributes", [v] {
        QString cam = v->get("camera").remove('"');
        QJsonArray kids = ask("listRelatives", QJsonObject{{"args", QJsonArray{cam}}, {"children", true}, {"type", "transform"}}).toArray();
        for (const QJsonValue& k : kids) {
            QJsonArray shapes = ask("listRelatives", QJsonObject{{"args", QJsonArray{k}}, {"shapes", true}}).toArray();
            if (!shapes.isEmpty() && ask("nodeType", QJsonObject{{"args", QJsonArray{shapes[0]}}}).toString() == "imagePlane") {
                exec("select", QJsonObject{{"args", QJsonArray{shapes[0]}}});
                mel("AttributeEditor;");
                return;
            }
        }
        log("// Warning: the camera has no image plane //", 4);
    });
    QMenu* settings = view->addMenu("Camera Settings");
    flag_item(settings, v, "Film Gate", "filmGate", *flags);
    flag_item(settings, v, "Resolution Gate", "resGate", *flags);
    flag_item(settings, v, "Safe Action", "safeAction", *flags);
    connect(settings, &QMenu::aboutToShow, this, sync_flags);
    (void)select_cam;

    // Shading.
    QMenu* shading = menus_->addMenu("Shading");
    auto* group = new QActionGroup(this);
    auto shade = [this, v, shading, group](const QString& label, bool wire, bool flat, bool box) {
        QAction* a = shading->addAction(label, [v, wire, flat, box] {
            v->set("wireframe", wire ? "true" : "false");
            v->set("disp", QString("{\"flat\":%1,\"boundingBox\":%2}").arg(flat ? "true" : "false", box ? "true" : "false"));
        });
        a->setCheckable(true);
        group->addAction(a);
        return a;
    };
    QAction* wire = shade("Wireframe\t4", true, false, false);
    QAction* smooth = shade("Smooth Shade All\t5", false, false, false);
    QAction* flat = shade("Flat Shade All", false, true, false);
    QAction* box = shade("Bounding Box", false, false, true);
    smooth->setChecked(true);
    // The radio items follow the view, whatever changed it (hotkeys 4 and 5, the toolbar, a script).
    connect(shading, &QMenu::aboutToShow, this, [v, wire, smooth, flat, box] {
        QJsonObject d = parse(v->get("disp")).toObject();
        if (d["boundingBox"].toBool()) box->setChecked(true);
        else if (d["wireframe"].toBool()) wire->setChecked(true);
        else if (d["flat"].toBool()) flat->setChecked(true);
        else smooth->setChecked(true);
    });
    shading->addSeparator();
    flag_item(shading, v, "Hardware Texturing\t6", "textured", *flags);
    flag_item(shading, v, "Use Default Material", "defaultMaterial", *flags);
    shading->addSeparator();
    QAction* wos = shading->addAction("Wireframe on Shaded");
    wos->setCheckable(true);
    connect(wos, &QAction::toggled, this, [v](bool on) { v->set("wireOnShaded", on ? "true" : "false"); });
    flag_item(shading, v, "X-Ray\tAlt+A", "xray", *flags);
    flag_item(shading, v, "X-Ray Joints", "xrayJoints", *flags);
    flag_item(shading, v, "X-Ray Active Components", "xrayActive", *flags);
    flag_item(shading, v, "Backface Culling", "backface", *flags);
    connect(shading, &QMenu::aboutToShow, this, sync_flags);

    // Lighting: what lights the view, modelEditor -displayLights.
    QMenu* lighting = menus_->addMenu("Lighting");
    auto* light_group = new QActionGroup(this);
    auto* light_items = new QHash<QString, QAction*>();
    auto light_item = [v, lighting, light_group, light_items](const QString& label, const QString& mode) {
        QAction* a = lighting->addAction(label, [v, mode] { v->set("disp", QString("{\"displayLights\":\"%1\"}").arg(mode)); });
        a->setCheckable(true);
        light_group->addAction(a);
        (*light_items)[mode] = a;
    };
    light_item("Use Default Lighting", "default");
    light_item("Use All Lights\t7", "all");
    light_item("Use Selected Lights", "active");
    light_item("Use Flat Lighting", "flat");
    light_item("Use No Lights", "none");
    lighting->addSeparator();
    flag_item(lighting, v, "Two Sided Lighting", "twoSided", *flags);
    flag_item(lighting, v, "Shadows", "shadows", *flags);
    // The Default renderer's bounce light: screen-space global illumination, off what the view shows.
    flag_item(lighting, v, "Bounce Light", "bounceLight", *flags);
    // The Default renderer's reflections of the scene, off until turned on (#343): surfaces still take the sky dome.
    flag_item(lighting, v, "Reflections", "reflections", *flags);
    // Ambient occlusion: this view's switch, with its reach and strength under it. The choice is kept for new views.
    QAction* ao = lighting->addAction("Ambient Occlusion");
    ao->setCheckable(true);
    connect(ao, &QAction::toggled, this, [v](bool on) {
        v->set("disp", QString("{\"ambientOcclusion\":%1}").arg(on ? "true" : "false"));
        QSettings().setValue("viewport/ambientOcclusion", on);
    });
    QMenu* ao_menu = lighting->addMenu("Ambient Occlusion Settings");
    auto ao_choice = [v, ao_menu](const QString& title, const QString& key, const QList<QPair<QString, double>>& values) {
        QMenu* m = ao_menu->addMenu(title);
        auto* group = new QActionGroup(m);
        for (const auto& item : values) {
            QAction* a = m->addAction(item.first, [v, key, value = item.second] {
                v->set("disp", QString("{\"%1\":%2}").arg(key).arg(value));
                QSettings().setValue("viewport/" + key, value);
            });
            a->setCheckable(true);
            a->setData(item.second);
            group->addAction(a);
        }
        connect(m, &QMenu::aboutToShow, m, [v, m, key] {
            const double now = parse(v->get("disp")).toObject()[key].toDouble();
            for (QAction* a : m->actions()) a->setChecked(std::abs(a->data().toDouble() - now) < 1e-6);
        });
    };
    ao_choice("Radius", "aoRadius", {{"0.5", 0.5}, {"1", 1.0}, {"2", 2.0}, {"4", 4.0}, {"8", 8.0}, {"16", 16.0}, {"32", 32.0}});
    ao_choice("Intensity", "aoIntensity", {{"0.5", 0.5}, {"1", 1.0}, {"1.5", 1.5}, {"2", 2.0}, {"3", 3.0}});
    // Anti-aliasing: samples a pixel, changed at once in every view and kept for the next start. The tick is what this
    // view draws with, which is less than asked where the device has no more to give.
    QMenu* aa = lighting->addMenu("Anti-aliasing");
    auto* aa_group = new QActionGroup(aa);
    // Every view's toolbar button, so they all show what the views draw with.
    static QList<QPointer<QAction>> aa_buttons;
    auto apply_samples = [this, v](int n) {
        QSettings st;
        st.setValue("viewport/samples", n);
        if (n > 1) st.setValue("viewport/samplesOn", n);
        QList<ViewportWidget*> views{v};
        if (PanelLayout* pl = layout_of(this)) views = pl->views();
        for (ViewportWidget* each : views) {
            each->set("samples", QString::number(n));
            each->update();
        }
        const int got = parse(v->get("disp")).toObject()["samples"].toInt();
        if (got != n)
            log(QString("// Warning: this graphics device gives %1 a pixel where %2 were asked for //")
                    .arg(got == 1 ? QString("1 sample") : QString("%1 samples").arg(got))
                    .arg(n),
                4);
        for (const QPointer<QAction>& b : aa_buttons)
            if (b) {
                QSignalBlocker block(b);
                b->setChecked(got > 1);
            }
    };
    for (int n : {1, 2, 4, 8}) {
        QAction* a = aa->addAction(n == 1 ? QString("Off") : QString("%1 Samples").arg(n), [apply_samples, n] { apply_samples(n); });
        a->setCheckable(true);
        a->setData(n);
        aa_group->addAction(a);
    }
    aa_apply_ = [apply_samples](bool on) { apply_samples(on ? qMax(2, QSettings().value("viewport/samplesOn", 4).toInt()) : 1); };
    aa_register_ = [](QAction* b) { aa_buttons.append(b); };
    connect(aa, &QMenu::aboutToShow, aa, [v, aa] {
        const int now = parse(v->get("disp")).toObject()["samples"].toInt();
        for (QAction* a : aa->actions()) a->setChecked(a->data().toInt() == now);
    });
    // A new view takes the occlusion last chosen.
    {
        QSettings st;
        ao->blockSignals(true);
        ao->setChecked(st.value("viewport/ambientOcclusion", false).toBool());
        ao->blockSignals(false);
        v->set("disp", QString("{\"ambientOcclusion\":%1,\"aoRadius\":%2,\"aoIntensity\":%3}")
                           .arg(ao->isChecked() ? "true" : "false")
                           .arg(st.value("viewport/aoRadius", 2.0).toDouble())
                           .arg(st.value("viewport/aoIntensity", 1.5).toDouble()));
    }
    connect(lighting, &QMenu::aboutToShow, this, [v, light_items, sync_flags, ao] {
        ao->blockSignals(true);
        ao->setChecked(parse(v->get("disp")).toObject()["ambientOcclusion"].toBool());
        ao->blockSignals(false);
        sync_flags();
        QAction* a = light_items->value(parse(v->get("disp")).toObject()["displayLights"].toString());
        if (a) a->setChecked(true);
    });

    // Renderer: which renderer draws this view. Default (realtime) is OpenPBR shading with a shadow map, contact
    // shadows, the sky dome's image and ambient occlusion; Legacy (viewport2) is the reference's Viewport 2.0 material
    // shader; Harold renders the view as it is worked in, one view at a time.
    QMenu* renderer = menus_->addMenu("Renderer");
    auto* renderer_group = new QActionGroup(this);
    auto renderer_item = [v, renderer, renderer_group](const QString& label, const QString& mode) {
        QAction* a = renderer->addAction(label, [v, mode] {
            const QJsonObject now = parse(v->get("disp")).toObject();
            // Harold keeps the flags: until his first picture the view is drawn as before.
            if (mode == "realtime") {
                // Realtime's shadows, contact shadows and occlusion are what it is for: turn them on when it is chosen,
                // remembering what the view had so Legacy brings it back. The global preference is the user's and
                // is left alone, so no other view inherits Realtime's flags (#228 review).
                if (!v->property("rtSavedDisp").toBool()) {
                    v->setProperty("rtSavedShadows", now["shadows"].toBool());
                    v->setProperty("rtSavedAo", now["ambientOcclusion"].toBool());
                    v->setProperty("rtSavedDisp", true);
                }
                v->set("disp", "{\"shadows\":true,\"ambientOcclusion\":true}");
            } else if (mode != "harold" && v->property("rtSavedDisp").toBool()) {
                v->set("disp", QString("{\"shadows\":%1,\"ambientOcclusion\":%2}")
                                   .arg(v->property("rtSavedShadows").toBool() ? "true" : "false")
                                   .arg(v->property("rtSavedAo").toBool() ? "true" : "false"));
                v->setProperty("rtSavedDisp", false);
            }
            v->set("renderer", QString("\"%1\"").arg(mode));
        });
        a->setCheckable(true);
        a->setData(mode);
        renderer_group->addAction(a);
        return a;
    };
    renderer_item("Default", "realtime");
    renderer_item("Legacy", "viewport2");
    renderer_item("Harold (Viewport)", "harold");
    renderer->addSeparator();
    // This view's own options for Harold, over the scene's render settings: also behind the icon bar's Harold button.
    QMenu* harold = renderer->addMenu("Harold Options");
    auto harold_option = [v](const QString& name, const QJsonValue& value) {
        v->set("haroldOptions", QString::fromUtf8(QJsonDocument(QJsonObject{{name, value}}).toJson(QJsonDocument::Compact)));
    };
    auto harold_flag = [harold, harold_option](const QString& label, const QString& name) {
        QAction* a = harold->addAction(label);
        a->setCheckable(true);
        a->setChecked(true);
        connect(a, &QAction::triggered, harold, [harold_option, name](bool on) { harold_option(name, on); });
        return a;
    };
    QAction* subdivision = harold_flag("Enable Subdivision", "subdivision");
    QAction* displacement = harold_flag("Enable Displacement", "displacement");
    // Off until chosen, and the choice is kept for new views.
    QAction* hide_gizmos = harold_flag("Hide Grid and Gizmos in Viewport render", "hideGizmos");
    hide_gizmos->setChecked(QSettings().value("viewport/haroldHideGizmos", false).toBool());
    harold_option("hideGizmos", hide_gizmos->isChecked());
    connect(hide_gizmos, &QAction::triggered, this, [](bool on) { QSettings().setValue("viewport/haroldHideGizmos", on); });
    harold->addSeparator();
    // 0 is what the scene's render settings say.
    auto harold_numbers = [this, harold](const QString& label, const QList<int>& values, const QString& first, const QString& suffix, const std::function<void(int)>& chosen) {
        QMenu* m = harold->addMenu(label);
        auto* group = new QActionGroup(this);
        for (int n : values) {
            QAction* a = m->addAction(n ? QString::number(n) + suffix : first, [chosen, n] { chosen(n); });
            a->setCheckable(true);
            a->setData(n);
            group->addAction(a);
        }
        return m;
    };
    QMenu* samples = harold_numbers("Camera (AA) Samples", {0, 1, 2, 3, 4, 5, 6, 8, 10}, "Render Settings", "", [harold_option](int n) { harold_option("samples", n); });
    QMenu* bucket = harold_numbers("Bucket Size", {0, 8, 16, 32, 64}, "Render Settings", "", [harold_option](int n) { harold_option("bucket", n); });
    QMenu* resolution = harold_numbers("Test Resolution", {100, 75, 50, 25}, "", "%", [v](int n) { v->set("haroldResolution", QString::number(n)); });
    QMenu* imagers = harold->addMenu("Imagers");
    harold->addSeparator();
    QAction* region = harold->addAction("Render Region", [v] { v->set("haroldRegion", "\"draw\""); });
    region->setToolTip("Drag a box in the view: Harold renders inside it");
    QAction* whole = harold->addAction("Clear Render Region", [v] { v->set("haroldRegion", "null"); });
    connect(harold, &QMenu::aboutToShow, this, [v, subdivision, displacement, hide_gizmos, samples, bucket, resolution, imagers, region, whole, harold_option] {
        const QJsonObject st = parse(v->get("haroldState")).toObject();
        const bool on = st["state"].toString() != "off";
        subdivision->setChecked(st["subdivision"].toBool(true));
        displacement->setChecked(st["displacement"].toBool(true));
        hide_gizmos->setChecked(st["hideGizmos"].toBool());
        auto check = [](QMenu* m, int n) {
            for (QAction* a : m->actions()) a->setChecked(a->data().toInt() == n);
        };
        check(samples, st["samples"].toInt());
        check(bucket, st["bucket"].toInt());
        check(resolution, int(v->get("haroldResolution").toDouble()));
        region->setEnabled(on);
        whole->setEnabled(on && v->get("haroldRegion") != "null");
        // The imagers of the scene as he renders it, so there are none to list before he does.
        imagers->clear();
        for (const QJsonValue& i : st["imagers"].toArray()) {
            const QString name = i.toObject()["name"].toString();
            QAction* a = imagers->addAction(name);
            a->setCheckable(true);
            a->setChecked(i.toObject()["on"].toBool());
            connect(a, &QAction::triggered, imagers, [harold_option, name](bool run) { harold_option("imagers", QJsonObject{{name, run}}); });
        }
        if (imagers->isEmpty()) imagers->addAction(on ? "None in this scene" : "Listed while Harold renders")->setEnabled(false);
    });
    renderer->addSeparator();
    QAction* default_light = renderer->addAction("Default Light");
    default_light->setCheckable(true);
    default_light->setToolTip("Off: the scene's own lights alone");
    connect(default_light, &QAction::triggered, this, [v](bool on) { v->set("defaultLight", on ? "true" : "false"); });
    // A view always starts in Legacy, whatever the last session chose. AZTEK_VIEW_RENDERER=default (or realtime)
    // starts the test builds in Default; nothing a user sets reads it.
    const QString asked = qEnvironmentVariable("AZTEK_VIEW_RENDERER").toLower();
    const QString start_renderer = asked == "default" || asked == "realtime" ? "realtime" : "viewport2";
    for (QAction* a : renderer->actions())
        if (a->data().toString() == start_renderer) a->setChecked(true);
    v->set("renderer", QString("\"%1\"").arg(start_renderer));
    if (start_renderer == "realtime") {
        // A view starts in Default with the same flags the menu would set, and keeps what it had so switching to
        // Legacy restores it.
        const QJsonObject before = parse(v->get("disp")).toObject();
        v->setProperty("rtSavedShadows", before["shadows"].toBool());
        v->setProperty("rtSavedAo", before["ambientOcclusion"].toBool());
        v->setProperty("rtSavedDisp", true);
        v->set("disp", QString("{\"shadows\":true,\"ambientOcclusion\":%1}").arg(qEnvironmentVariableIsEmpty("AZTEK_VIEW_AO") || qEnvironmentVariableIntValue("AZTEK_VIEW_AO") != 0 ? "true" : "false"));
    }
    connect(renderer, &QMenu::aboutToShow, this, [v, renderer_group, default_light] {
        default_light->setChecked(v->get("defaultLight") == "true");
        const QString now = v->get("renderer").remove('"');
        // Without Vulkan the view draws with OpenGL, which has Legacy alone (#315).
        const bool gl = v->get("backend").remove('"') == "opengl";
        for (QAction* a : renderer_group->actions()) {
            if (a->data().toString() == now) a->setChecked(true);
            if (a->data().toString() != "viewport2") a->setEnabled(!gl);
        }
    });

    // Show: what this view draws.
    QMenu* show = menus_->addMenu("Show");
    show->addAction("All", [v] { v->set("disp", "{\"polygons\":true,\"surfaces\":true,\"curves\":true,\"joints\":true,\"ikHandles\":true,\"deformers\":true,\"locators\":true,\"cameras\":true,\"lights\":true}"); });
    show->addAction("None", [v] { v->set("disp", "{\"polygons\":false,\"surfaces\":false,\"curves\":false,\"joints\":false,\"ikHandles\":false,\"deformers\":false,\"locators\":false,\"cameras\":false,\"lights\":false}"); });
    show->addSeparator();
    QMenu* iso = show->addMenu("Isolate Select");
    QAction* iso_view = iso->addAction("View Selected\tCtrl+1");
    iso_view->setCheckable(true);
    connect(iso_view, &QAction::triggered, this, [v](bool on) { v->set("isolate", QString("{\"state\":%1}").arg(on ? "true" : "false")); });
    connect(iso, &QMenu::aboutToShow, this, [v, iso_view] { iso_view->setChecked(v->get("isolated") == "true"); });
    iso->addAction("Add Selected Objects", [v] { v->set("isolate", "{\"addSelected\":true}"); });
    iso->addAction("Remove Selected Objects", [v] { v->set("isolate", "{\"removeSelected\":true}"); });
    show->addSeparator();
    flag_item(show, v, "Polygons", "polygons", *flags);
    flag_item(show, v, "NURBS Curves", "curves", *flags);
    flag_item(show, v, "NURBS Surfaces", "surfaces", *flags);
    flag_item(show, v, "Joints", "joints", *flags);
    flag_item(show, v, "IK Handles", "ikHandles", *flags);
    flag_item(show, v, "Deformers", "deformers", *flags);
    flag_item(show, v, "Locators", "locators", *flags);
    flag_item(show, v, "Cameras", "cameras", *flags);
    flag_item(show, v, "Lights", "lights", *flags);
    show->addSeparator();
    flag_item(show, v, "Manipulators", "manipulators", *flags);
    QAction* grid = show->addAction("Grid");
    grid->setCheckable(true);
    grid->setChecked(true);
    connect(grid, &QAction::toggled, this, [v](bool on) { v->set("grid", on ? "true" : "false"); });
    show->addSeparator();
    flag_item(show, v, "Selection Highlighting", "highlight", *flags);
    connect(show, &QMenu::aboutToShow, this, sync_flags);

    // Panels: which camera or editor is here, and the layout.
    QMenu* panels = menus_->addMenu("Panels");
    QMenu* persp = panels->addMenu("Perspective");
    QMenu* ortho = panels->addMenu("Orthographic");
    auto fill_cams = [this, v](QMenu* m, bool want_ortho) {
        m->clear();
        for (const QJsonValue& n : ask("ls", QJsonObject{{"type", "camera"}}).toArray()) {
            QString shape = n.toString();
            QString xf = ask("listRelatives", QJsonObject{{"args", QJsonArray{shape}}, {"parent", true}}).toArray().at(0).toString();
            if (xf.isEmpty()) continue;
            bool is_ortho = ask("getAttr", QJsonObject{{"args", QJsonArray{shape + ".orthographic"}}}).toBool();
            if (is_ortho != want_ortho) continue;
            m->addAction(xf, [this, v, xf] {
                set_panel_type("model");
                v->set("camera", "\"" + xf + "\"");
            });
        }
    };
    connect(persp, &QMenu::aboutToShow, this, [fill_cams, persp] { fill_cams(persp, false); });
    connect(ortho, &QMenu::aboutToShow, this, [fill_cams, ortho] { fill_cams(ortho, true); });
    QMenu* type = panels->addMenu("Panel");
    struct P { const char* label; const char* id; };
    for (P p : {P{"Model Panel", "model"}, P{"Outliner", "outliner"}, P{"Graph Editor", "graph"}, P{"Dope Sheet", "dope"}, P{"Node Editor", "node"}}) {
        QString id = p.id;
        type->addAction(p.label, [this, id] { set_panel_type(id); });
    }
    panels->addSeparator();
    QMenu* lay = panels->addMenu("Layouts");
    struct L { const char* label; int kind; };
    for (L l : {L{"Single Pane", 0}, L{"Two Panes Side by Side", 1}, L{"Two Panes Stacked", 2}, L{"Three Panes", 3}, L{"Four Panes", 4}}) {
        int k = l.kind;
        lay->addAction(l.label, [this, k] {
            if (PanelLayout* pl = layout_of(this)) pl->set_layout(k);
        });
    }
    QMenu* saved = panels->addMenu("Saved Layouts");
    connect(saved, &QMenu::aboutToShow, this, [this, saved] {
        saved->clear();
        saved->addAction("Save Current Layout...", [this] {
            bool ok = false;
            QString n = QInputDialog::getText(this, "Save Layout", "Name:", QLineEdit::Normal, "layout1", &ok);
            PanelLayout* pl = layout_of(this);
            if (ok && !n.isEmpty() && pl) QSettings().setValue("panelLayouts/" + n, pl->state_json());
        });
        saved->addSeparator();
        QSettings s;
        s.beginGroup("panelLayouts");
        for (const QString& k : s.childKeys()) {
            QString st = s.value(k).toString();
            saved->addAction(k, [this, st] {
                if (PanelLayout* pl = layout_of(this)) pl->restore_json(st);
            });
        }
    });
    panels->addSeparator();
    panels->addAction("Single Pane / Four Panes\tSpace", [this] {
        if (PanelLayout* pl = layout_of(this)) pl->toggle();
    });

    // The icon bar.
    bar_->addAction(icon("selectCamera"), "Select Camera", [v] { exec("select", QJsonObject{{"args", QJsonArray{v->get("camera").remove('"')}}}); });
    bar_->addAction(icon("bookmark"), "Previous View ([)", set("viewUndo", "true"));
    bar_->addAction(icon("frameAll"), "Frame All (A)", set("frame", "\"all\""));
    bar_->addAction(icon("frameSel"), "Frame Selection (F)", set("frame", "\"selection\""));
    bar_->addSeparator();
    QAction* grid2 = bar_->addAction(icon("grid"), "Grid");
    grid2->setCheckable(true);
    grid2->setChecked(true);
    connect(grid2, &QAction::toggled, grid, &QAction::setChecked);
    connect(grid, &QAction::toggled, grid2, &QAction::setChecked);
    // Toolbar buttons show the view's state, as the reference's do: each checkable one is kept in step with the
    // view whatever changed it (its hotkey, the panel menus, a script).
    auto* bar_state = new QHash<QString, QAction*>();
    auto bar_flag = [this, v, bar_state](const char* ic, const char* tip, const char* key) {
        QString k = key;
        QAction* a = bar_->addAction(icon(ic), tip);
        a->setCheckable(true);
        connect(a, &QAction::triggered, this, [v, k](bool on) { v->set("disp", disp_json(k.toUtf8().constData(), on)); });
        (*bar_state)[k] = a;
    };
    bar_flag("filmGate", "Film Gate", "filmGate");
    bar_flag("resGate", "Resolution Gate", "resGate");
    bar_->addSeparator();
    QAction* wire_button = bar_->addAction(icon("wireframe"), "Wireframe (4)");
    QAction* shade_button = bar_->addAction(icon("shaded"), "Smooth Shade All (5)");
    for (QAction* a : {wire_button, shade_button}) a->setCheckable(true);
    connect(wire_button, &QAction::triggered, this, [v, wire_button, shade_button] {
        v->set("wireframe", "true");
        v->set("disp", "{\"flat\":false,\"boundingBox\":false}");
        wire_button->setChecked(true);
        shade_button->setChecked(false);
    });
    connect(shade_button, &QAction::triggered, this, [v, wire_button, shade_button] {
        v->set("wireframe", "false");
        v->set("disp", "{\"flat\":false,\"boundingBox\":false}");
        wire_button->setChecked(false);
        shade_button->setChecked(true);
    });
    bar_flag("defaultMaterial", "Use Default Material", "defaultMaterial");
    bar_flag("textured", "Textured (6)", "textured");
    QAction* all_lights = bar_->addAction(icon("lightsAll"), "Use All Lights (7)");
    all_lights->setCheckable(true);
    connect(all_lights, &QAction::triggered, this, [v](bool on) { v->set("disp", QString("{\"displayLights\":\"%1\"}").arg(on ? "all" : "default")); });
    connect(lighting, &QMenu::aboutToShow, all_lights, [v, all_lights] { all_lights->setChecked(parse(v->get("disp")).toObject()["displayLights"].toString() == "all"); });
    bar_flag("shadows", "Shadows", "shadows");
    bar_flag("bounceLight", "Bounce Light (Default renderer)", "bounceLight");
    bar_flag("reflections", "Reflections (Default renderer)", "reflections");
    // Ambient occlusion, which both renderers draw. Realtime takes more samples in the post pass.
    QAction* ao_button = bar_->addAction(icon("ambientOcclusion"), "Ambient Occlusion");
    ao_button->setCheckable(true);
    connect(ao_button, &QAction::triggered, this, [v](bool on) {
        v->set("disp", QString("{\"ambientOcclusion\":%1}").arg(on ? "true" : "false"));
        QSettings().setValue("viewport/ambientOcclusion", on);
    });
    // The camera's depth of field, as Harold renders it; off until turned on, and only where the camera has it.
    bar_flag("depthOfField", "Depth of Field", "depthOfField");
    // Anti-aliasing, as the reference's toolbar has it: on at the count last chosen, or off.
    QAction* aa_button = bar_->addAction(icon("antiAlias"), "Multisample Anti-aliasing");
    aa_button->setCheckable(true);
    // What the view starts with: the environment's count, else the saved one. The view itself is not made yet.
    aa_button->setChecked((qEnvironmentVariableIsEmpty("AZTEK_MSAA") ? QSettings().value("viewport/samples", 4).toInt() : qEnvironmentVariableIntValue("AZTEK_MSAA")) > 1);
    aa_register_(aa_button);
    connect(aa_button, &QAction::triggered, this, [this](bool on) { aa_apply_(on); });
    QAction* wos2 = bar_->addAction(icon("wireOnShaded"), "Wireframe on Shaded");
    wos2->setCheckable(true);
    connect(wos2, &QAction::toggled, wos, &QAction::setChecked);
    connect(wos, &QAction::toggled, wos2, &QAction::setChecked);
    bar_flag("xray", "X-Ray (Alt+A)", "xray");
    bar_flag("xrayJoints", "X-Ray Joints", "xrayJoints");
    bar_flag("xrayActive", "X-Ray Active Components", "xrayActive");
    bar_flag("backface", "Backface Culling", "backface");
    bar_->addSeparator();
    QAction* iso2 = bar_->addAction(icon("isolate"), "Isolate Select (Ctrl+1)");
    iso2->setCheckable(true);
    connect(iso2, &QAction::triggered, this, [v](bool on) { v->set("isolate", QString("{\"state\":%1}").arg(on ? "true" : "false")); });

    // Harold in this view: his options, start or go on, pause, and stop, which gives the view back to the renderer it had.
    bar_->addSeparator();
    auto* harold_button = new QToolButton(bar_);
    harold_button->setText("Harold");
    harold_button->setToolTip("Harold's options in this view");
    harold_button->setToolButtonStyle(Qt::ToolButtonTextOnly);
    harold_button->setPopupMode(QToolButton::InstantPopup);
    harold_button->setMenu(harold);
    bar_->addWidget(harold_button);
    QAction* region_button = bar_->addAction(icon("renderRegion"), "Render Region: drag a box in the view and Harold renders inside it, starting if he isn't. Again for the whole view");
    region_button->setCheckable(true);
    QAction* play = bar_->addAction(icon("haroldPlay"), "Render this view with Harold");
    QAction* pause = bar_->addAction(icon("haroldPause"), "Pause the render: the picture stays as it is, whatever changes");
    QAction* stop = bar_->addAction(icon("haroldStop"), "Stop the render");
    play->setCheckable(true);
    pause->setCheckable(true);
    auto show_harold = [v, harold_button, region_button, play, pause, stop] {
        const bool gl = v->get("backend").remove('"') == "opengl";
        const QJsonObject st = parse(v->get("haroldState")).toObject();
        const QString state = st["state"].toString();
        const bool on = !state.isEmpty() && state != "off";
        harold_button->setEnabled(!gl);
        region_button->setEnabled(!gl);
        // Down while a box is to be dragged, and while he keeps to one.
        region_button->setChecked(on && (st["drawing"].toBool() || v->get("haroldRegion") != "null"));
        play->setEnabled(!gl);
        play->setChecked(state == "running");
        play->setToolTip(state == "paused" ? "Go on with the render" : state == "done" ? "Render again" : "Render this view with Harold");
        pause->setEnabled(on);
        pause->setChecked(state == "paused");
        stop->setEnabled(on);
    };
    connect(region_button, &QAction::triggered, this, [v, show_harold](bool on) {
        if (on && v->get("renderer") != "\"harold\"") v->set("renderer", "\"harold\"");
        v->set("haroldRegion", on ? "\"draw\"" : "null");
        show_harold();
    });
    connect(play, &QAction::triggered, this, [v, show_harold] {
        const QString state = parse(v->get("haroldState")).toObject()["state"].toString();
        if (state == "paused")
            v->set("haroldPause", "false");
        else if (state == "done")
            v->set("haroldAgain", "true");
        else if (state != "running")
            v->set("renderer", "\"harold\"");
        show_harold();
    });
    connect(pause, &QAction::triggered, this, [v, show_harold](bool on) {
        v->set("haroldPause", on ? "true" : "false");
        show_harold();
    });
    connect(stop, &QAction::triggered, this, [v, show_harold] {
        const QJsonObject st = parse(v->get("haroldState")).toObject();
        if (st["state"].toString() != "off") v->set("renderer", "\"" + st["before"].toString("realtime") + "\"");
        show_harold();
    });
    show_harold();

    // Keep the toggles in step with the view. Cheap: one state read a few times a second while the panel shows.
    auto* sync = new QTimer(this);
    sync->setInterval(250);
    connect(sync, &QTimer::timeout, this, [this, v, bar_state, wire_button, shade_button, all_lights, wos2, grid2, ao_button, show_harold] {
        if (!isVisible() || type_ != "model") return;
        show_harold();
        QJsonObject d = parse(v->get("disp")).toObject();
        if (d.isEmpty()) return;
        auto put = [](QAction* a, bool on) {
            if (a->isChecked() != on) {
                QSignalBlocker b(a);
                a->setChecked(on);
            }
        };
        for (auto it = bar_state->begin(); it != bar_state->end(); ++it)
            if (d.contains(it.key())) put(it.value(), d[it.key()].toBool());
        bool wire = d["wireframe"].toBool() && !d["boundingBox"].toBool();
        put(wire_button, wire);
        put(shade_button, !wire && !d["boundingBox"].toBool() && !d["flat"].toBool());
        put(all_lights, d["displayLights"].toString() == "all");
        put(ao_button, d["ambientOcclusion"].toBool());
        if (wos2->isChecked() != d["wireOnShaded"].toBool()) wos2->setChecked(d["wireOnShaded"].toBool());
        if (grid2->isChecked() != d["grid"].toBool()) grid2->setChecked(d["grid"].toBool());
    });
    sync->start();
}

} // namespace az
