// Link with the application objects except main.cpp and feedback.cpp. Run on an isolated display.
#include "../src/feedback.cpp"

int main(int argc, char** argv) {
    QApplication app(argc, argv);
    QWidget window;
    az::FeedbackDialog dialog(&window, {});
    dialog.show();
    app.processEvents();
    auto* strip = dialog.findChild<QScrollArea*>("feedbackStrip");
    auto* scene = dialog.findChild<QCheckBox*>("feedbackScene");
    auto* video = dialog.findChild<QPushButton*>("feedbackRecord");
    if (strip->isVisible() || video->isVisible() || scene->isVisible()) qFatal("Attachments start expanded");
    auto cards = dialog.findChildren<QFrame*>("feedbackCard");
    if (cards.size() != 3) qFatal("Expected three attachment sections");
    for (auto* card : cards) {
        auto* toggle = card->findChild<QToolButton*>(Qt::FindDirectChildrenOnly);
        toggle->click();
        if (strip->isVisible() + video->isVisible() + scene->isVisible() != 1) qFatal("Sections should open independently");
        toggle->click();
        if (strip->isVisible() || video->isVisible() || scene->isVisible()) qFatal("Section did not collapse");
    }
    if (!az::issue_search("").endsWith("q=is%3Aissue")) qFatal("Browse filters by state");
    if (!az::issue_search("a+b & #").endsWith("is%3Aissue%20a%2Bb%20%26%20%23")) qFatal("Search encoding");
    return 0;
}
