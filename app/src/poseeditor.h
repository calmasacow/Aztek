// The Pose Editor: the scene's pose interpolators, their poses with how much of each there is, and the settings of the one
// picked. Everything runs through the poseInterpolator command.
#pragma once
#include "panels.h"
#include <QJsonArray>

class QCheckBox;
class QComboBox;
class QDoubleSpinBox;
class QMenu;
class QMenuBar;
class QSlider;
class QStackedWidget;
class QTreeWidget;
class QTreeWidgetItem;

namespace az {

class PoseEditor : public Panel {
    Q_OBJECT
public:
    explicit PoseEditor(QWidget* parent = nullptr);
protected:
    void refresh() override;
private:
    struct Picked {
        QString interpolator;
        QString pose; // Empty when the interpolator itself is picked.
        int index = -1;
    };
    void build_menus(QMenuBar* bar);
    void fill_edit_menu(QMenu* m);
    void rebuild();
    void update_values();
    void show_settings();
    void remember_selection();
    QList<Picked> picked() const;
    QStringList picked_interpolators() const;
    QJsonObject row_of(const Picked& p) const;
    void add_pose();
    void on_poses(const QString& flag);
    void rename_picked();
    void mirror_picked();
    void delete_picked();
    void export_poses(bool all);
    void import_poses();
    void set_plug(const QString& attr, const QJsonValue& v);
    QJsonArray data_;
    QStringList layout_key_;
    bool loading_ = false;
    QTreeWidget* tree_ = nullptr;
    QStackedWidget* settings_ = nullptr;
    QList<std::function<void(const QJsonObject&)>> interpolator_rows_, pose_rows_;
};

} // namespace az
