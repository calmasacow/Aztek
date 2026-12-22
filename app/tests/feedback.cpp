// Configure with -DAZTEK_TEST_FEEDBACK=ON, build feedback_test, then run
// ctest -R feedback_dialog on an isolated display.
#include "feedback.h"
#include "external.h"
#include <QApplication>
#include <QCheckBox>
#include <QComboBox>
#include <QDialog>
#include <QLineEdit>
#include <QPushButton>
#include <QScrollArea>
#include <QSettings>
#include <QTemporaryDir>
#include <QTest>
#include <QToolButton>
#include <QUrl>

namespace az {
static QList<QByteArray> links;
bool open_external(const QUrl& url) {
    links.append(url.toEncoded());
    return true;
}
QProcessEnvironment desktop_environment() { return {}; }
void install_link_handler() {}
}

int main(int argc, char** argv) {
    QApplication app(argc, argv);
    QTemporaryDir dir;
    if (!dir.isValid()) qFatal("Could not isolate preferences");
    QSettings::setDefaultFormat(QSettings::IniFormat);
    QSettings::setPath(QSettings::IniFormat, QSettings::UserScope, dir.path());
    app.setOrganizationName("FeedbackTest");
    qunsetenv("AZTEK_FEEDBACK_DRYRUN");
    QWidget window;
    az::open_feedback(&window);
    app.processEvents();
    auto* dialog = window.findChild<QDialog*>("feedbackDialog");
    if (!dialog || !dialog->focusWidget() || dialog->focusWidget()->objectName() != "feedbackTitle")
        qFatal("Typing should start in the report title");

    QWidget* controls[] = {dialog->findChild<QScrollArea*>("feedbackStrip"),
                           dialog->findChild<QPushButton*>("feedbackRecord"),
                           dialog->findChild<QCheckBox*>("feedbackScene")};
    QList<QToolButton*> toggles;
    for (auto* control : controls) {
        if (!control || control->isVisible()) qFatal("Expected a collapsed attachment section");
        auto* card = control->parentWidget();
        while (card && card->objectName() != "feedbackCard") card = card->parentWidget();
        auto* toggle = card ? card->findChild<QToolButton*>(Qt::FindDirectChildrenOnly) : nullptr;
        if (!toggle || toggle->isChecked() || toggle->arrowType() != Qt::RightArrow) qFatal("Initial toggle state");
        toggles.append(toggle);
    }
    for (int i = 0; i < 3; ++i) {
        toggles[i]->click();
        if (!toggles[i]->isChecked() || toggles[i]->arrowType() != Qt::DownArrow) qFatal("Expanded toggle state");
        for (int j = 0; j < 3; ++j)
            if (controls[j]->isVisible() != (j <= i)) qFatal("Sections should open independently");
    }
    auto* length = dialog->findChild<QComboBox*>("feedbackVideoLength");
    length->setCurrentIndex(2);
    toggles[1]->click();
    if (!controls[0]->isVisible() || controls[1]->isVisible() || !controls[2]->isVisible() ||
        toggles[1]->isChecked() || toggles[1]->arrowType() != Qt::RightArrow) qFatal("Only Video should collapse");
    toggles[1]->click();
    if (!controls[1]->isVisible() || length->currentIndex() != 2) qFatal("Lost video settings");

    auto* scene = dialog->findChild<QCheckBox*>("feedbackScene");
    scene->setChecked(true);
    toggles[2]->click();
    toggles[2]->click();
    if (!scene->isChecked() || !scene->isVisible()) qFatal("Lost scene attachment");

    auto* search = dialog->findChild<QLineEdit*>("feedbackSearch");
    search->setText("   ");
    QTest::keyClick(search, Qt::Key_Return);
    search->setText(QString::fromUtf8("  café + & #  "));
    for (auto* button : dialog->findChildren<QPushButton*>())
        if (button->text() == "Search on GitHub") button->click();
    const QByteArray base = "https://github.com/srlegrand/Aztek/issues?q=is%3Aissue";
    if (az::links != QList<QByteArray>{base, base + "%20caf%C3%A9%20%2B%20%26%20%23"}) qFatal("Search URLs");
}
