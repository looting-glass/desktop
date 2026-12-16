#include "tool_window_overlay.h"

#include "overlay_properties.h"

#include <QCursor>
#include <QDebug>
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
        const QRect placed = w->property("placedRect").toRect().translated(g.topLeft());
        if (w->geometry() != placed)
            w->setGeometry(placed);
    };
    QObject::connect(w, &QWindow::visibleChanged, w, [w, place](bool visible) {
        if (visible) {
            place(true);
            // Where it went, for a bug report about an overlay that didn't show: off its monitor
            // reads at once next to the monitor's own rectangle.
            qInfo().noquote() << "overlay placed at" << w->geometry() << "on" << w->screen()->name() << w->screen()->geometry();
            w->requestActivate();
        }
    });
    // Moves, resizes and side or monitor changes while it's shown.
    followProperties(w, {"overlayScreen", "placedRect"}, [w, place] {
        if (w->isVisible())
            place(false);
    });
}
