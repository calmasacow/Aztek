// UV Editor icons, drawn from scratch with QPainter in the reference's visual language.
#pragma once
#include <QIcon>
#include <QString>

namespace az {
QIcon uv_icon(const QString& kind, int size = 24, bool dim = false);
}
