#include "overlay_properties.h"

#include <QGuiApplication>
#include <QQmlProperty>
#include <QScreen>
#include <QTimer>
#include <QWindow>

QScreen *screenNamed(const QString &name)
{
    if (name.isEmpty())
        return nullptr;
    for (QScreen *s : QGuiApplication::screens()) {
        if (s->name() == name)
            return s;
    }
    return nullptr;
}

void followProperties(QWindow *w, std::initializer_list<const char *> names, std::function<void()> react)
{
    auto *pending = new QTimer(w);
    pending->setSingleShot(true);
    pending->setInterval(0);
    QObject::connect(pending, &QTimer::timeout, w, std::move(react));
    for (const char *name : names) {
        // QML-declared properties have no C++ signal to connect a lambda to; their notify signal
        // starts the timer instead.
        if (!QQmlProperty(w, QString::fromLatin1(name)).connectNotifySignal(pending, SLOT(start())))
            qWarning("overlay: no property %s to follow", name);
    }
    auto followMonitor = [pending](QScreen *s) {
        QObject::connect(s, &QScreen::geometryChanged, pending, qOverload<>(&QTimer::start));
    };
    for (QScreen *s : QGuiApplication::screens())
        followMonitor(s);
    QObject::connect(qApp, &QGuiApplication::screenAdded, pending, [pending, followMonitor](QScreen *s) {
        followMonitor(s);
        pending->start();
    });
    QObject::connect(qApp, &QGuiApplication::screenRemoved, pending, qOverload<>(&QTimer::start));
}
