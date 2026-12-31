// Preferences > Color Management: the scene's colour management, which the Render View's toolbar shares.
#pragma once

#include <QJsonObject>
#include <QWidget>

class QCheckBox;
class QComboBox;
class QLabel;
class QLineEdit;
class QPushButton;

namespace az {

// Every control acts as it is changed, as the reference's do, so the Render View and the page stay in step.
class ColorManagementPage : public QWidget {
public:
    explicit ColorManagementPage(QWidget* parent);
    // Reads the scene again: something else, such as the Render View, may have changed it.
    void refresh();
    // Puts back what the page found when it was made, for Cancel. Nothing when it changed nothing.
    void revert();

private:
    void change(const QJsonObject& flags);
    QCheckBox* enable_;
    QLineEdit* path_;
    QPushButton* browse_;
    QPushButton* standard_;
    QLabel* in_use_;
    QComboBox* space_;
    QComboBox* display_;
    QComboBox* view_;
    QJsonObject start_;
    QString key_;
    bool touched_ = false;
};

} // namespace az
