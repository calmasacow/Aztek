// The application's own icons, drawn with QPainter.
#pragma once
#include <QIcon>
#include <QSize>
#include <QString>
#include <functional>

class QPixmap;

namespace az {
QIcon icon(const QString& name, int size = 32);
// The Outliner's dark-edged rendering of a node icon, shared by every tree that lists scene objects.
QIcon outlined_icon(const QIcon& ic, qreal dpr);
// An icon drawn by draw() each time it is shown and turned over for light themes, as icon() does.
QIcon themed_icon(const std::function<QPixmap(const QSize&)>& draw);
}
