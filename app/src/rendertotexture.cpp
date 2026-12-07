// Render to Texture: the dialog over haroldBake and haroldBakeInfo. Every setting lives on the scene's
// haroldBakeSettings node, never in application preferences, and the AOV list is the bake's own, not the aiAOV nodes.
#include "renderui.h"
#include "host.h"
#include "panels.h"

#include <QAbstractItemView>
#include <QBrush>
#include <QCheckBox>
#include <QColor>
#include <QColorDialog>
#include <QComboBox>
#include <QDesktopServices>
#include <QFileDialog>
#include <QFormLayout>
#include <QGridLayout>
#include <QGroupBox>
#include <QHBoxLayout>
#include <QHeaderView>
#include <QHideEvent>
#include <QInputDialog>
#include <QJsonArray>
#include <QJsonDocument>
#include <QJsonObject>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QMap>
#include <QPointer>
#include <QProgressBar>
#include <QPushButton>
#include <QSet>
#include <QSignalBlocker>
#include <QSpinBox>
#include <QStringList>
#include <QTableWidget>
#include <QTimer>
#include <QTreeWidget>
#include <QUrl>
#include <QVBoxLayout>
#include <QVariant>

namespace az {

namespace {

const char* kNode = "haroldBakeSettings";
const char* kDefaultAttributes =
    "baseColor,baseMetalness,baseDiffuseRoughness,specularColor,specularRoughness,specularIOR,coatRoughness,emissionColor,emissionLuminance,geometryOpacity";

QJsonObject one(const QString& a) {
    return QJsonObject{{"args", QJsonArray{a}}};
}

QJsonValue get(const QString& plug) {
    return ask("getAttr", one(plug));
}

void set(const QString& plug, const QJsonValue& v) {
    QJsonObject c{{"args", QJsonArray{plug, v}}};
    if (v.isString()) c["type"] = "string";
    exec("setAttr", c);
}

double number(const QJsonValue& v) {
    if (v.isBool()) return v.toBool() ? 1 : 0;
    if (v.isArray()) return number(v.toArray().at(0));
    return v.toDouble();
}

QStringList split_names(const QString& s) {
    QString t = s;
    t.replace(',', ' ');
    return t.split(' ', Qt::SkipEmptyParts);
}

QString join_names(const QStringList& names) {
    return names.join(',');
}

QStringList formats() {
    return {"exr", "png", "tif", "jpg", "tga"};
}

/// The visible name of a stored DAG path: the last component, without the group chain.
QString short_path_name(const QString& path) {
    const int at = path.lastIndexOf('|');
    return at >= 0 ? path.mid(at + 1) : path;
}

/// A typed name as its full DAG path, when it names exactly one object.
QString resolve_path(const QString& name) {
    const QJsonArray found = ask("ls", QJsonObject{{"args", QJsonArray{name}}, {"long", true}}).toArray();
    return found.size() == 1 ? found.first().toString() : QString();
}

QStringList depths_for(const QString& format) {
    if (format == "exr") return {"16", "32"};
    if (format == "png") return {"8", "16"};
    if (format == "tif") return {"8", "16", "32"};
    return {"8"};
}

QString group_of(const QString& name) {
    if (name.startsWith("transmission")) return "Transmission";
    if (name.startsWith("subsurface")) return "Subsurface";
    if (name.startsWith("specular")) return "Specular";
    if (name.startsWith("emission")) return "Emission";
    if (name.startsWith("geometry")) return "Geometry";
    if (name.startsWith("thinFilm")) return "Thin Film";
    if (name.startsWith("fuzz")) return "Fuzz";
    if (name.startsWith("coat")) return "Coat";
    if (name.startsWith("base")) return "Base";
    return "Other";
}

QMap<QString, QString> parse_pairs(const QString& text) {
    QMap<QString, QString> out;
    for (const QString& item : split_names(text)) {
        int k = item.indexOf('=');
        if (k > 0) out[item.left(k)] = item.mid(k + 1);
    }
    return out;
}

QString pairs_text(const QMap<QString, QString>& pairs) {
    QStringList parts;
    for (auto it = pairs.begin(); it != pairs.end(); ++it) parts << it.key() + "=" + it.value();
    return parts.join(',');
}

void fill_combo(QComboBox* combo, const QStringList& items, const QString& current) {
    QSignalBlocker block(combo);
    combo->clear();
    combo->addItems(items);
    int i = combo->findText(current);
    combo->setCurrentIndex(i >= 0 ? i : 0);
}

} // namespace

class RenderToTexture : public Panel {
    Q_OBJECT
public:
    explicit RenderToTexture(QWidget* parent) : Panel(parent) {
        setWindowTitle("Render to Texture");
        setObjectName("renderToTextureWindow");
        auto* v = new QVBoxLayout(this);
        auto* columns = new QHBoxLayout();
        auto* left = new QVBoxLayout();

        auto* objects_box = new QGroupBox("Objects", this);
        auto* ov = new QVBoxLayout(objects_box);
        object_table_ = new QTableWidget(0, 2, objects_box);
        object_table_->setHorizontalHeaderLabels({"Object", "UV Set"});
        object_table_->horizontalHeader()->setSectionResizeMode(0, QHeaderView::Stretch);
        object_table_->horizontalHeader()->setSectionResizeMode(1, QHeaderView::ResizeToContents);
        object_table_->setSelectionBehavior(QAbstractItemView::SelectRows);
        object_table_->setMinimumHeight(130);
        ov->addWidget(object_table_);
        auto* ob = new QHBoxLayout();
        auto* add = new QPushButton("Add...", objects_box);
        auto* use = new QPushButton("Use Selection", objects_box);
        auto* remove = new QPushButton("Remove", objects_box);
        ob->addWidget(add);
        ob->addWidget(use);
        ob->addWidget(remove);
        ob->addStretch(1);
        ov->addLayout(ob);
        left->addWidget(objects_box);

        auto* passes_box = new QGroupBox("Passes", this);
        auto* pv = new QVBoxLayout(passes_box);
        auto* top = new QHBoxLayout();
        beauty_ = new QCheckBox("Beauty", passes_box);
        beauty_->setChecked(true);
        beauty_->setEnabled(false);
        top->addWidget(beauty_);
        top->addStretch(1);
        search_ = new QLineEdit(passes_box);
        search_->setPlaceholderText("Search attributes");
        top->addWidget(search_, 1);
        pv->addLayout(top);
        auto* split = new QHBoxLayout();
        auto* aov_col = new QVBoxLayout();
        aov_col->addWidget(new QLabel("AOVs", passes_box));
        aovs_ = new QListWidget(passes_box);
        aovs_->setMinimumWidth(180);
        aov_col->addWidget(aovs_, 1);
        auto* attribute_col = new QVBoxLayout();
        attribute_col->addWidget(new QLabel("OpenPBR attributes", passes_box));
        attributes_ = new QTreeWidget(passes_box);
        attributes_->setHeaderLabel("Attribute");
        attributes_->setUniformRowHeights(true);
        attributes_->setMinimumWidth(260);
        attribute_col->addWidget(attributes_, 1);
        split->addLayout(aov_col, 1);
        split->addLayout(attribute_col, 1);
        pv->addLayout(split, 1);
        auto* pb = new QHBoxLayout();
        auto* all = new QPushButton("Select All", passes_box);
        auto* none = new QPushButton("Select None", passes_box);
        pb->addWidget(all);
        pb->addWidget(none);
        pb->addStretch(1);
        pv->addLayout(pb);
        passes_box->setMinimumHeight(290);
        left->addWidget(passes_box, 1);

        auto* format_box = new QGroupBox("Format and depth", this);
        auto* fv = new QVBoxLayout(format_box);
        auto* global = new QHBoxLayout();
        global_format_ = new QComboBox(format_box);
        global_format_->addItems(formats());
        global_depth_ = new QComboBox(format_box);
        global->addWidget(new QLabel("Global format", format_box));
        global->addWidget(global_format_);
        global->addSpacing(12);
        global->addWidget(new QLabel("Global depth", format_box));
        global->addWidget(global_depth_);
        global->addStretch(1);
        fv->addLayout(global);
        pass_table_ = new QTableWidget(0, 3, format_box);
        pass_table_->setHorizontalHeaderLabels({"Pass", "Format", "Depth"});
        pass_table_->horizontalHeader()->setStretchLastSection(true);
        pass_table_->setSelectionBehavior(QAbstractItemView::SelectRows);
        pass_table_->setMinimumHeight(120);
        fv->addWidget(pass_table_);
        left->addWidget(format_box);
        columns->addLayout(left, 1);

        auto* settings = new QGroupBox("Settings", this);
        auto* grid = new QGridLayout(settings);
        grid->setHorizontalSpacing(8);
        grid->setVerticalSpacing(7);
        grid->setColumnStretch(1, 1);
        int row = 0;
        folder_ = new QLineEdit(settings);
        auto* browse = new QPushButton("...", settings);
        browse->setFixedWidth(34);
        browse->setToolTip("Choose the output folder");
        auto* folder_row = new QHBoxLayout();
        folder_row->addWidget(folder_, 1);
        folder_row->addWidget(browse);
        grid->addWidget(new QLabel("Folder", settings), row, 0);
        grid->addLayout(folder_row, row, 1);
        ++row;
        name_ = new QLineEdit(settings);
        grid->addWidget(new QLabel("Name prefix", settings), row, 0);
        grid->addWidget(name_, row, 1);
        ++row;
        width_ = new QSpinBox(settings);
        height_ = new QSpinBox(settings);
        for (QSpinBox* box : {width_, height_}) {
            box->setRange(1, 1000000);
            box->setMaximumWidth(88);
        }
        auto* resolution = new QHBoxLayout();
        resolution->addWidget(width_);
        resolution->addWidget(new QLabel("x", settings));
        resolution->addWidget(height_);
        resolution->addStretch(1);
        grid->addWidget(new QLabel("Resolution", settings), row, 0);
        grid->addLayout(resolution, row, 1);
        ++row;
        samples_ = new QSpinBox(settings);
        aa_ = new QSpinBox(settings);
        padding_ = new QSpinBox(settings);
        samples_->setRange(1, 1000000);
        aa_->setRange(1, 4);
        aa_->setSingleStep(3);
        padding_->setRange(0, 1024);
        for (QSpinBox* box : {samples_, aa_, padding_}) box->setMaximumWidth(64);
        auto* sampling = new QHBoxLayout();
        sampling->addWidget(samples_);
        sampling->addWidget(new QLabel("AA", settings));
        sampling->addWidget(aa_);
        sampling->addWidget(new QLabel("Padding", settings));
        sampling->addWidget(padding_);
        sampling->addStretch(1);
        grid->addWidget(new QLabel("Samples", settings), row, 0);
        grid->addLayout(sampling, row, 1);
        ++row;
        view_ = new QComboBox(settings);
        view_->addItems({"normal", "camera"});
        grid->addWidget(new QLabel("View", settings), row, 0);
        grid->addWidget(view_, row, 1);
        ++row;
        background_ = new QPushButton(settings);
        background_->setMinimumHeight(28);
        background_color_ = QColor(0, 0, 0, 0);
        update_background_button();
        grid->addWidget(new QLabel("Background", settings), row, 0);
        grid->addWidget(background_, row, 1);
        ++row;
        isolate_ = new QCheckBox("Isolate geometry", settings);
        isolate_->setToolTip("Remove the contribution of surrounding geometry; keep lights, IBL, sky and atmosphere.");
        merge_ = new QCheckBox("Merge passes", settings);
        merge_->setToolTip("Write one EXR per object with every pass as channels.");
        auto* checks = new QHBoxLayout();
        checks->addWidget(isolate_);
        checks->addWidget(merge_);
        checks->addStretch(1);
        grid->addLayout(checks, row, 0, 1, 2);
        grid->setRowStretch(row + 1, 1);
        settings->setMinimumWidth(390);
        settings->setMaximumWidth(450);
        columns->addWidget(settings, 0);
        v->addLayout(columns, 1);

        auto* bottom = new QHBoxLayout();
        bake_ = new QPushButton("Bake", this);
        cancel_ = new QPushButton("Cancel", this);
        cancel_->setEnabled(false);
        open_ = new QPushButton("Open Folder", this);
        bottom->addWidget(bake_);
        bottom->addWidget(cancel_);
        bottom->addWidget(open_);
        bottom->addStretch(1);
        v->addLayout(bottom);
        progress_ = new QProgressBar(this);
        progress_->setRange(0, 100);
        progress_->setValue(0);
        v->addWidget(progress_);
        status_ = new QLabel("Idle", this);
        status_->setWordWrap(true);
        v->addWidget(status_);
        warnings_ = new QListWidget(this);
        warnings_->setMaximumHeight(90);
        v->addWidget(warnings_);

        connect(add, &QPushButton::clicked, this, &RenderToTexture::add_object);
        connect(use, &QPushButton::clicked, this, &RenderToTexture::use_selection);
        connect(remove, &QPushButton::clicked, this, &RenderToTexture::remove_object);
        connect(browse, &QPushButton::clicked, this, [this] {
            const QString chosen = QFileDialog::getExistingDirectory(this, "Output folder", folder_->text());
            if (!chosen.isEmpty()) folder_->setText(chosen);
        });
        connect(background_, &QPushButton::clicked, this, &RenderToTexture::pick_background);
        connect(search_, &QLineEdit::textChanged, this, &RenderToTexture::filter_attributes);
        connect(all, &QPushButton::clicked, this, [this] { set_all(true); });
        connect(none, &QPushButton::clicked, this, [this] { set_all(false); });
        connect(global_format_, &QComboBox::currentTextChanged, this, &RenderToTexture::global_format_changed);
        connect(bake_, &QPushButton::clicked, this, &RenderToTexture::bake);
        connect(cancel_, &QPushButton::clicked, this, [this] { exec("haroldBake", QJsonObject{{"cancel", true}}); });
        connect(open_, &QPushButton::clicked, this, &RenderToTexture::open_folder);
        connect(aovs_, &QListWidget::itemChanged, this, &RenderToTexture::rebuild_passes);
        connect(attributes_, &QTreeWidget::itemChanged, this, &RenderToTexture::rebuild_passes);
        timer_ = new QTimer(this);
        connect(timer_, &QTimer::timeout, this, &RenderToTexture::poll);
        resize(1180, 780);
    }

protected:
    void refresh() override {
        if (loaded_) return;
        load();
        loaded_ = true;
    }
    void hideEvent(QHideEvent*) override {
        if (loaded_) save();
    }

private:
    void load() {
        loading_ = true;
        QString objects = get(QString(kNode) + ".objects").toString();
        saved_aovs_ = split_names(get(QString(kNode) + ".aovs").toString());
        saved_attributes_ = split_names(get(QString(kNode) + ".attributes").toString());
        pass_format_ = parse_pairs(get(QString(kNode) + ".passFormat").toString());
        pass_depth_ = parse_pairs(get(QString(kNode) + ".passDepth").toString());
        folder_->setText(get(QString(kNode) + ".folder").toString());
        name_->setText(get(QString(kNode) + ".name").toString());
        set_background_text(get(QString(kNode) + ".background").toString());
        width_->setValue(int(number(get(QString(kNode) + ".width"))));
        height_->setValue(int(number(get(QString(kNode) + ".height"))));
        samples_->setValue(int(number(get(QString(kNode) + ".samples"))));
        aa_->setValue(int(number(get(QString(kNode) + ".aa"))));
        padding_->setValue(int(number(get(QString(kNode) + ".padding"))));
        view_->setCurrentIndex(int(number(get(QString(kNode) + ".view"))));
        isolate_->setChecked(number(get(QString(kNode) + ".isolate")) != 0);
        merge_->setChecked(number(get(QString(kNode) + ".mergePasses")) != 0);
        fill_combo(global_format_, formats(), get(QString(kNode) + ".format").toString());
        fill_combo(global_depth_, depths_for(global_format_->currentText()), QString::number(int(number(get(QString(kNode) + ".depth")))));

        object_table_->setRowCount(0);
        QJsonDocument doc = QJsonDocument::fromJson(objects.toUtf8());
        if (doc.isArray()) {
            for (const QJsonValue& value : doc.array()) {
                QJsonObject o = value.toObject();
                QString path = o["path"].toString();
                const QString stored = o["name"].toString();
                if (path.isEmpty() && !stored.isEmpty()) {
                    const QString resolved = resolve_path(stored);
                    path = resolved.isEmpty() ? stored : resolved;
                }
                add_object_row(path, o["uvSet"].toString());
            }
        }
        mark_missing_objects();
        refresh_info();
        loading_ = false;
        rebuild_passes();
        update_global_depths();
    }

    void save() {
        if (loading_) return;
        QJsonArray objects;
        for (int row = 0; row < object_table_->rowCount(); ++row) {
            auto* item = object_table_->item(row, 0);
            const QString path = item ? item->data(Qt::UserRole).toString() : QString();
            if (path.isEmpty()) continue;
            auto* uv = qobject_cast<QComboBox*>(object_table_->cellWidget(row, 1));
            objects.append(QJsonObject{{"path", path}, {"uvSet", uv ? uv->currentText() : QString()}, {"uvIndex", uv ? uv->currentIndex() : 0}});
        }
        set(QString(kNode) + ".objects", QString::fromUtf8(QJsonDocument(objects).toJson(QJsonDocument::Compact)));
        set(QString(kNode) + ".aovs", join_names(selected_aovs()));
        set(QString(kNode) + ".attributes", join_names(selected_attributes()));
        set(QString(kNode) + ".passFormat", pairs_text(pass_format_));
        set(QString(kNode) + ".passDepth", pairs_text(pass_depth_));
        set(QString(kNode) + ".folder", folder_->text());
        set(QString(kNode) + ".name", name_->text());
        set(QString(kNode) + ".background", background_text());
        set(QString(kNode) + ".width", width_->value());
        set(QString(kNode) + ".height", height_->value());
        set(QString(kNode) + ".samples", samples_->value());
        set(QString(kNode) + ".aa", aa_->value());
        set(QString(kNode) + ".padding", padding_->value());
        set(QString(kNode) + ".view", view_->currentIndex());
        set(QString(kNode) + ".isolate", isolate_->isChecked());
        set(QString(kNode) + ".mergePasses", merge_->isChecked());
        set(QString(kNode) + ".format", global_format_->currentText());
        set(QString(kNode) + ".depth", global_depth_->currentText().toInt());
    }

    QString objects_text() const {
        QStringList rows;
        for (int row = 0; row < object_table_->rowCount(); ++row) {
            auto* item = object_table_->item(row, 0);
            const QString path = item ? item->data(Qt::UserRole).toString() : QString();
            if (path.isEmpty()) continue;
            auto* uv = qobject_cast<QComboBox*>(object_table_->cellWidget(row, 1));
            QString set = uv ? uv->currentText() : QString();
            rows << (set.isEmpty() ? path : path + ":" + set);
        }
        return rows.join(' ');
    }

    void refresh_info() {
        QJsonObject call;
        QString objects = objects_text();
        if (!objects.isEmpty()) call["objects"] = objects;
        QJsonObject info = ask("haroldBakeInfo", call).toObject();
        QSignalBlocker block_aovs(aovs_);
        QSignalBlocker block_attrs(attributes_);
        aovs_->clear();
        for (const QJsonValue& value : info["aovs"].toArray()) {
            QString name = value.toString();
            auto* item = new QListWidgetItem(name, aovs_);
            item->setFlags(item->flags() | Qt::ItemIsUserCheckable);
            item->setCheckState(saved_aovs_.contains(name) ? Qt::Checked : Qt::Unchecked);
        }
        attributes_->clear();
        QMap<QString, QTreeWidgetItem*> groups;
        for (const QJsonValue& value : info["attributes"].toArray()) {
            QString name = value.toString();
            QString group = group_of(name);
            QTreeWidgetItem* parent = groups.value(group);
            if (!parent) {
                parent = new QTreeWidgetItem(attributes_, QStringList{group});
                parent->setFlags(Qt::ItemIsEnabled);
                groups.insert(group, parent);
            }
            auto* item = new QTreeWidgetItem(parent, QStringList{name});
            item->setFlags(item->flags() | Qt::ItemIsUserCheckable);
            item->setCheckState(0, saved_attributes_.contains(name) ? Qt::Checked : Qt::Unchecked);
        }
        attributes_->expandAll();
    }

    QStringList selected_aovs() const {
        QStringList out;
        for (int i = 0; i < aovs_->count(); ++i) {
            if (aovs_->item(i)->checkState() == Qt::Checked) out << aovs_->item(i)->text();
        }
        return out;
    }

    QStringList selected_attributes() const {
        QStringList out;
        for (int i = 0; i < attributes_->topLevelItemCount(); ++i) {
            QTreeWidgetItem* group = attributes_->topLevelItem(i);
            for (int k = 0; k < group->childCount(); ++k) {
                QTreeWidgetItem* item = group->child(k);
                if (item->checkState(0) == Qt::Checked) out << item->text(0);
            }
        }
        return out;
    }

    void rebuild_passes() {
        if (loading_) return;
        QStringList passes{"beauty"};
        passes << selected_aovs();
        passes << selected_attributes();
        QSignalBlocker block(pass_table_);
        pass_table_->setRowCount(0);
        for (const QString& pass : passes) {
            int row = pass_table_->rowCount();
            pass_table_->insertRow(row);
            auto* name = new QTableWidgetItem(pass);
            name->setFlags(name->flags() & ~Qt::ItemIsEditable);
            pass_table_->setItem(row, 0, name);
            auto* format = new QComboBox(pass_table_);
            format->addItem("Use global");
            format->addItems(formats());
            QString saved_format = pass_format_.value(pass, "Use global");
            format->setCurrentIndex(qMax(0, format->findText(saved_format)));
            auto* depth = new QComboBox(pass_table_);
            pass_table_->setCellWidget(row, 1, format);
            pass_table_->setCellWidget(row, 2, depth);
            QString effective = format->currentText() == "Use global" ? global_format_->currentText() : format->currentText();
            update_depth_combo(depth, effective, pass_depth_.value(pass, "Use global"));
            connect(format, &QComboBox::currentTextChanged, this, [this, pass, depth](const QString& text) {
                if (text == "Use global") pass_format_.remove(pass); else pass_format_[pass] = text;
                QString fmt = text == "Use global" ? global_format_->currentText() : text;
                update_depth_combo(depth, fmt, pass_depth_.value(pass, "Use global"));
            });
            connect(depth, &QComboBox::currentTextChanged, this, [this, pass](const QString& text) {
                if (text == "Use global") pass_depth_.remove(pass); else pass_depth_[pass] = text;
            });
        }
    }

    void update_depth_combo(QComboBox* combo, const QString& format, const QString& current) {
        QSignalBlocker block(combo);
        combo->clear();
        combo->addItem("Use global");
        combo->addItems(depths_for(format));
        int i = combo->findText(current);
        combo->setCurrentIndex(i >= 0 ? i : 0);
    }

    void update_global_depths() {
        QString current = global_depth_->currentText();
        fill_combo(global_depth_, depths_for(global_format_->currentText()), current);
        if (global_depth_->currentIndex() < 0) global_depth_->setCurrentIndex(0);
    }

    void global_format_changed() {
        update_global_depths();
        rebuild_passes();
    }

    void filter_attributes(const QString& text) {
        for (int i = 0; i < attributes_->topLevelItemCount(); ++i) {
            QTreeWidgetItem* group = attributes_->topLevelItem(i);
            bool any = false;
            for (int k = 0; k < group->childCount(); ++k) {
                QTreeWidgetItem* item = group->child(k);
                bool show = text.isEmpty() || item->text(0).contains(text, Qt::CaseInsensitive);
                item->setHidden(!show);
                any = any || show;
            }
            group->setHidden(!any);
        }
    }

    void set_all(bool on) {
        QSignalBlocker block_aovs(aovs_);
        QSignalBlocker block_attrs(attributes_);
        for (int i = 0; i < aovs_->count(); ++i) aovs_->item(i)->setCheckState(on ? Qt::Checked : Qt::Unchecked);
        for (int i = 0; i < attributes_->topLevelItemCount(); ++i) {
            QTreeWidgetItem* group = attributes_->topLevelItem(i);
            for (int k = 0; k < group->childCount(); ++k) group->child(k)->setCheckState(0, on ? Qt::Checked : Qt::Unchecked);
        }
        rebuild_passes();
    }

    void add_object() {
        bool ok = false;
        const QString typed = QInputDialog::getText(this, "Add Object", "Object name", QLineEdit::Normal, QString(), &ok).trimmed();
        if (!ok || typed.isEmpty()) return;
        const QString path = resolve_path(typed);
        if (path.isEmpty()) {
            status_->setText(QString("No unique object named %1.").arg(typed));
            return;
        }
        saved_aovs_ = selected_aovs();
        saved_attributes_ = selected_attributes();
        const int before = object_table_->rowCount();
        const int row = add_object_row(path, QString());
        if (row < 0) return;
        if (row == before) {
            fill_uv_sets(row, path);
        } else {
            object_table_->selectRow(row);
            status_->setText(QString("%1 is already in the list.").arg(short_path_name(path)));
        }
        refresh_info();
        rebuild_passes();
    }

    void use_selection() {
        saved_aovs_ = selected_aovs();
        saved_attributes_ = selected_attributes();
        const QJsonArray selected = ask("ls", QJsonObject{{"selection", true}, {"long", true}}).toArray();
        int added = 0;
        for (const QJsonValue& value : selected) {
            const QString path = value.toString();
            if (path.isEmpty()) continue;
            const int before = object_table_->rowCount();
            const int row = add_object_row(path, QString());
            if (row < 0) continue;
            if (row == before) {
                fill_uv_sets(row, path);
                ++added;
            } else {
                object_table_->selectRow(row);
            }
        }
        status_->setText(added > 0 ? QString("Added %1 object%2.").arg(added).arg(added == 1 ? "" : "s")
                                   : QString("The selection is already in the list."));
        refresh_info();
        rebuild_passes();
    }

    void remove_object() {
        int row = object_table_->currentRow();
        if (row >= 0) object_table_->removeRow(row);
        saved_aovs_ = selected_aovs();
        saved_attributes_ = selected_attributes();
        refresh_info();
        rebuild_passes();
    }

    int find_object_row(const QString& path) const {
        for (int row = 0; row < object_table_->rowCount(); ++row) {
            auto* item = object_table_->item(row, 0);
            if (item && item->data(Qt::UserRole).toString() == path) return row;
        }
        return -1;
    }

    int add_object_row(const QString& path, const QString& uv) {
        if (path.isEmpty()) return -1;
        const int existing = find_object_row(path);
        if (existing >= 0) return existing;
        const int row = object_table_->rowCount();
        object_table_->insertRow(row);
        auto* item = new QTableWidgetItem(short_path_name(path));
        item->setFlags(item->flags() & ~Qt::ItemIsEditable);
        item->setData(Qt::UserRole, path);
        item->setToolTip(path);
        object_table_->setItem(row, 0, item);
        auto* combo = new QComboBox(object_table_);
        if (!uv.isEmpty()) combo->addItem(uv);
        object_table_->setCellWidget(row, 1, combo);
        return row;
    }

    void mark_missing_objects() {
        for (int row = 0; row < object_table_->rowCount(); ++row) {
            auto* item = object_table_->item(row, 0);
            if (!item) continue;
            const QString path = item->data(Qt::UserRole).toString();
            const bool exists = !path.isEmpty() && ask("objExists", one(path)).toBool();
            if (exists) {
                item->setData(Qt::BackgroundRole, QVariant());
                item->setData(Qt::ForegroundRole, QVariant());
                item->setToolTip(path);
            } else {
                item->setBackground(QColor(170, 40, 40));
                item->setForeground(QBrush(Qt::white));
                item->setToolTip(QString("The object stored here no longer exists:\n%1").arg(path));
            }
        }
    }

    void fill_uv_sets(int row, const QString& name) {
        if (row < 0) return;
        QJsonValue info = ask("haroldBakeInfo", QJsonObject{{"objects", name}});
        QJsonArray objects = info.toObject()["objects"].toArray();
        if (objects.isEmpty()) return;
        QJsonObject object = objects.at(0).toObject();
        auto* combo = qobject_cast<QComboBox*>(object_table_->cellWidget(row, 1));
        if (!combo) return;
        QString current = object["currentUvSet"].toString();
        QStringList sets;
        for (const QJsonValue& value : object["uvSets"].toArray()) sets << value.toString();
        fill_combo(combo, sets, current);
    }

    void bake() {
        save();
        QJsonObject call;
        QString objects = objects_text();
        if (!objects.isEmpty()) call["objects"] = objects;
        call["aovs"] = join_names(selected_aovs());
        call["attributes"] = join_names(selected_attributes());
        call["width"] = width_->value();
        call["height"] = height_->value();
        call["samples"] = samples_->value();
        call["aa"] = aa_->value();
        call["padding"] = padding_->value();
        call["folder"] = folder_->text();
        call["name"] = name_->text();
        call["background"] = background_text();
        call["view"] = view_->currentText();
        call["isolate"] = isolate_->isChecked();
        call["mergePasses"] = merge_->isChecked();
        call["format"] = global_format_->currentText();
        call["depth"] = global_depth_->currentText().toInt();
        QStringList pass_format, pass_depth;
        QSet<QString> active{"beauty"};
        for (const QString& name : selected_aovs()) active.insert(name);
        for (const QString& name : selected_attributes()) active.insert(name);
        for (auto it = pass_format_.begin(); it != pass_format_.end(); ++it) {
            if (active.contains(it.key())) pass_format << it.key() + "=" + it.value();
        }
        for (auto it = pass_depth_.begin(); it != pass_depth_.end(); ++it) {
            if (active.contains(it.key())) pass_depth << it.key() + "=" + it.value();
        }
        if (!pass_format.isEmpty()) call["passFormat"] = pass_format.join(',');
        if (!pass_depth.isEmpty()) call["passDepth"] = pass_depth.join(',');
        call["async"] = true;
        warnings_->clear();
        progress_->setValue(0);
        status_->setText("Starting...");
        QJsonValue started = exec("haroldBake", call);
        if (!started.toObject().value("started").toBool()) {
            status_->setText("The bake did not start.");
            return;
        }
        bake_->setEnabled(false);
        cancel_->setEnabled(true);
        timer_->start(250);
    }

    void poll() {
        QJsonObject status = ask("haroldBake", QJsonObject{{"status", true}}).toObject();
        qint64 done = status.value("texelsDone").toVariant().toLongLong();
        qint64 total = status.value("texelsTotal").toVariant().toLongLong();
        progress_->setValue(total > 0 ? int(done * 100 / total) : 0);
        QString object = status.value("object").toString();
        QString pass = status.value("pass").toString();
        status_->setText(QString("%1 %2 / %3, %4 / %5 texels").arg(object).arg(pass).arg(done).arg(total));
        warnings_->clear();
        for (const QJsonValue& value : status.value("warnings").toArray()) warnings_->addItem(value.toString());
        if (status.value("done").toBool()) {
            timer_->stop();
            bake_->setEnabled(true);
            cancel_->setEnabled(false);
            QStringList files;
            for (const QJsonValue& value : status.value("files").toArray()) files << value.toString();
            if (status.value("cancelled").toBool()) status_->setText("Cancelled. Completed files were kept.");
            else status_->setText(QString("Done. %1 files written.").arg(int(files.size())));
        }
    }

    void open_folder() {
        QDesktopServices::openUrl(QUrl::fromLocalFile(folder_->text()));
    }

    void set_background_text(const QString& text) {
        const QStringList parts = text.simplified().split(' ', Qt::SkipEmptyParts);
        const auto channel = [&](int i, float fallback) {
            bool ok = false;
            const float v = i < parts.size() ? parts[i].toFloat(&ok) : fallback;
            return ok ? qBound(0.0f, v, 1.0f) : fallback;
        };
        background_color_ = QColor::fromRgbF(channel(0, 0.0f), channel(1, 0.0f), channel(2, 0.0f), channel(3, 1.0f));
        update_background_button();
    }

    QString background_text() const {
        return QString("%1 %2 %3 %4")
            .arg(QString::number(background_color_.redF(), 'f', 4),
                 QString::number(background_color_.greenF(), 'f', 4),
                 QString::number(background_color_.blueF(), 'f', 4),
                 QString::number(background_color_.alphaF(), 'f', 4));
    }

    void pick_background() {
        const QColor chosen = QColorDialog::getColor(background_color_, this, "Background colour", QColorDialog::ShowAlphaChannel);
        if (!chosen.isValid()) return;
        background_color_ = chosen;
        update_background_button();
    }

    void update_background_button() {
        const QColor c = background_color_;
        const QString swatch = QString("rgba(%1,%2,%3,%4)").arg(c.red()).arg(c.green()).arg(c.blue()).arg(c.alpha());
        const QString ink = (0.2126 * c.redF() + 0.7152 * c.greenF() + 0.0722 * c.blueF()) > 0.5 ? "black" : "white";
        background_->setText(QString("RGBA  %1  %2  %3  %4")
                                 .arg(QString::number(c.redF(), 'f', 2),
                                      QString::number(c.greenF(), 'f', 2),
                                      QString::number(c.blueF(), 'f', 2),
                                      QString::number(c.alphaF(), 'f', 2)));
        background_->setStyleSheet(QString("QPushButton { text-align:left; padding:4px 8px; background-color:%1; color:%2; border:1px solid palette(mid); }").arg(swatch, ink));
    }

    QTableWidget* object_table_ = nullptr;
    QListWidget* aovs_ = nullptr;
    QTreeWidget* attributes_ = nullptr;
    QCheckBox* beauty_ = nullptr;
    QLineEdit* search_ = nullptr;
    QTableWidget* pass_table_ = nullptr;
    QComboBox* global_format_ = nullptr;
    QComboBox* global_depth_ = nullptr;
    QLineEdit* folder_ = nullptr;
    QLineEdit* name_ = nullptr;
    QPushButton* background_ = nullptr;
    QColor background_color_;
    QSpinBox* width_ = nullptr;
    QSpinBox* height_ = nullptr;
    QSpinBox* samples_ = nullptr;
    QSpinBox* aa_ = nullptr;
    QSpinBox* padding_ = nullptr;
    QComboBox* view_ = nullptr;
    QCheckBox* isolate_ = nullptr;
    QCheckBox* merge_ = nullptr;
    QPushButton* bake_ = nullptr;
    QPushButton* cancel_ = nullptr;
    QPushButton* open_ = nullptr;
    QProgressBar* progress_ = nullptr;
    QLabel* status_ = nullptr;
    QListWidget* warnings_ = nullptr;
    QTimer* timer_ = nullptr;
    QStringList saved_aovs_;
    QStringList saved_attributes_;
    QMap<QString, QString> pass_format_;
    QMap<QString, QString> pass_depth_;
    bool loading_ = false;
    bool loaded_ = false;
};

namespace {
QPointer<RenderToTexture> g_dialog;
} // namespace

void show_render_to_texture(QWidget* parent) {
    if (!g_dialog) {
        g_dialog = new RenderToTexture(parent);
        g_dialog->setWindowFlags(editor_window_flags());
    }
    g_dialog->show();
    g_dialog->raise();
}

} // namespace az

#include "rendertotexture.moc"
