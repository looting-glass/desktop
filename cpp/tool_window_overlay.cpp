#include "tool_window_overlay.h"

#include "overlay_properties.h"

#include <QCursor>
#include <QGuiApplication>
#include <QScreen>
#include <QWindow>

void makeToolWindowOverlay(QWindow *w)
{
    w->setFlags(w->flags() | Qt::FramelessWindowHint | Qt::WindowStaysOnTopHint | Qt::Tool);
    auto place = [w](bool pickScreen) {
        QScreen *s = screenNamed(w->property("overlayScreen").toString());
        if (!s && pickScreen)
            s = QGuiApplication::screenAt(QCursor::pos());
        if (s && w->screen() != s)
            w->setScreen(s);
        const QRect g = w->screen()->geometry();
        const QRect placed(g.topLeft() + QPoint(w->property("cardX").toInt(), w->property("cardY").toInt()),
                           QSize(w->property("overlayWidth").toInt(), w->property("overlayHeight").toInt()));
        if (w->geometry() != placed)
            w->setGeometry(placed);
    };
    QObject::connect(w, &QWindow::visibleChanged, w, [w, place](bool visible) {
        if (visible) {
            place(true);
            w->requestActivate();
        }
    });
    // Moves, resizes and side or monitor changes while it's shown.
    followProperties(w, {"overlayScreen", "cardX", "cardY", "overlayWidth", "overlayHeight"}, [w, place] {
        if (w->isVisible())
            place(false);
    });
}
