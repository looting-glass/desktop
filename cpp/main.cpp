// Minimal Qt bootstrap. Lives in C++ only because KDE's Breeze style for Qt Quick
// (org.kde.desktop) needs a QApplication, which cxx-qt-lib does not wrap, and the image providers
// it registers subclass Qt classes, which cxx-qt can't.
// LOOTINGGLASS_LAYER_SHELL (set by build.rs on Linux) enables the Wayland layer-shell overlay.
// LOOTINGGLASS_QT_TRAY (set on Windows) adds a QSystemTrayIcon; Linux uses an SNI tray from Rust.
#include "bundled_svgs.h"
#include "item_icons.h"

#ifdef LOOTINGGLASS_LAYER_SHELL
#include <LayerShellQt/Window>
#endif
#include <QApplication>
#include <QCursor>
#include <QScreen>
#ifdef LOOTINGGLASS_QT_TRAY
#include <atomic>
#include <QActionGroup>
#include <QMenu>
#include <QSystemTrayIcon>
#endif
#include <QIcon>
#include <QNetworkAccessManager>
#include <QNetworkRequest>
#include <QQmlApplicationEngine>
#include <QQmlProperty>
#include <QQuickStyle>
#include <QQuickWindow>
#include <QRegion>
#include <QSGRendererInterface>
#include <QTimer>
#include <QWindow>
#include <functional>
#include <initializer_list>
#include <optional>

#ifdef LOOTINGGLASS_QT_TRAY
// Implemented in Rust (src/platform/windows.rs).
extern "C" void lootingglass_tray_action(int action);
extern "C" int lootingglass_tray_game();
extern "C" int lootingglass_tray_update(char *buf, size_t len);

// Tray actions understood by lootingglass_tray_action (TRAY_ACTIONS in windows.rs).
enum TrayAction { NoAction = -1, OpenManual = 0, OpenSettings = 1, Quit = 2, OpenAbout = 3, CheckUpdates = 4, OpenCurrency = 5, GamePoe1 = 10, GamePoe2 = 11 };

// The tray icon, touched on the Qt thread only.
static QSystemTrayIcon *trayIcon = nullptr;
// Whether it can show messages; read from Rust's threads. Quitting from the app exits the process
// directly; when the event loop ends some other way (Windows signing out), this is cleared on
// aboutToQuit, so messages stop being posted before QApplication goes away.
static std::atomic<bool> trayReady = false;
// TrayAction of the latest message. messageClicked doesn't say which message was clicked, so an
// older one still on screen gets the latest one's action. Qt thread only.
static TrayAction messageAction = NoAction;

// Called from Rust (any thread): show a message from the tray icon, a toast on Windows 10/11.
// Returns false when there's no system tray to show it from.
extern "C" bool lootingglass_tray_notify(const char *utf8Title, const char *utf8Body, int action)
{
    if (!trayReady)
        return false;
    QMetaObject::invokeMethod(qApp, [title = QString::fromUtf8(utf8Title), body = QString::fromUtf8(utf8Body), action] {
        messageAction = static_cast<TrayAction>(action);
        trayIcon->showMessage(title, body, trayIcon->icon());
    }, Qt::QueuedConnection);
    return true;
}

static void setupTray(QApplication &app)
{
    auto *tray = new QSystemTrayIcon(app.windowIcon(), &app);
    tray->setToolTip(QStringLiteral("Looting Glass"));
    // Not owned by the tray icon (an object can't parent a widget), so it's deleted on quitting,
    // while the app still runs.
    auto *menu = new QMenu();
    // "Update to X.Y.Z…", shown once the update check found a newer release.
    auto *update = menu->addAction(QString());
    auto *updateSep = menu->addSeparator();
    QObject::connect(update, &QAction::triggered, [] { lootingglass_tray_action(OpenAbout); });
    auto *games = new QActionGroup(menu);
    auto *poe1 = menu->addAction(QStringLiteral("Path of Exile"));
    auto *poe2 = menu->addAction(QStringLiteral("Path of Exile 2"));
    for (auto *a : {poe1, poe2}) {
        a->setCheckable(true);
        games->addAction(a);
    }
    QObject::connect(poe1, &QAction::triggered, [] { lootingglass_tray_action(GamePoe1); });
    QObject::connect(poe2, &QAction::triggered, [] { lootingglass_tray_action(GamePoe2); });
    menu->addSeparator();
    QObject::connect(menu->addAction(QStringLiteral("Manual check…")), &QAction::triggered,
                     [] { lootingglass_tray_action(OpenManual); });
    QObject::connect(menu->addAction(QStringLiteral("Currency…")), &QAction::triggered,
                     [] { lootingglass_tray_action(OpenCurrency); });
    QObject::connect(menu->addAction(QStringLiteral("Settings…")), &QAction::triggered,
                     [] { lootingglass_tray_action(OpenSettings); });
    QObject::connect(menu->addAction(QStringLiteral("Check for updates…")), &QAction::triggered,
                     [] { lootingglass_tray_action(CheckUpdates); });
    menu->addSeparator();
    QObject::connect(menu->addAction(QStringLiteral("Quit")), &QAction::triggered,
                     [] { lootingglass_tray_action(Quit); });
    // The game can change from a hotkey or the settings; refresh the radio items on open.
    QObject::connect(menu, &QMenu::aboutToShow, [poe1, poe2, update, updateSep] {
        (lootingglass_tray_game() == 2 ? poe2 : poe1)->setChecked(true);
        char version[64];
        const bool has = lootingglass_tray_update(version, sizeof version) != 0;
        if (has)
            update->setText(QStringLiteral("Update to %1…").arg(QString::fromUtf8(version)));
        update->setVisible(has);
        updateSep->setVisible(has);
    });
    tray->setContextMenu(menu);
    QObject::connect(tray, &QSystemTrayIcon::activated, [](QSystemTrayIcon::ActivationReason r) {
        if (r == QSystemTrayIcon::Trigger)
            lootingglass_tray_action(OpenCurrency);
    });
    QObject::connect(tray, &QSystemTrayIcon::messageClicked, [] {
        if (messageAction != NoAction)
            lootingglass_tray_action(messageAction);
    });
    tray->show();
    trayIcon = tray;
    trayReady = QSystemTrayIcon::isSystemTrayAvailable();
    QObject::connect(&app, &QCoreApplication::aboutToQuit, [menu] {
        trayReady = false;
        delete menu;
    });
}
#endif

// The monitor called `name` (QScreen::name, like "DP-1"), or null when there's none.
static QScreen *screenNamed(const QString &name)
{
    if (name.isEmpty())
        return nullptr;
    for (QScreen *s : QGuiApplication::screens()) {
        if (s->name() == name)
            return s;
    }
    return nullptr;
}

// Calls `react` after any of the overlay's QML properties `names` changed, or the monitors did (one
// plugged in, unplugged or moved): once for the lot when several change together, as a drag moves
// the card and resizes it.
static void followProperties(QWindow *w, std::initializer_list<const char *> names, std::function<void()> react)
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

#ifdef LOOTINGGLASS_LAYER_SHELL
// Layer-shell (overlay, no decorations, always on top) needs native Wayland: overrides a
// session-wide QT_QPA_PLATFORM=xcb for this process. Returns what to restore for children once
// QApplication exists, or nothing when it left the variable alone.
static std::optional<QByteArray> preferWayland()
{
    if (qEnvironmentVariableIsEmpty("WAYLAND_DISPLAY") || !qEnvironmentVariableIsEmpty("LOOTINGGLASS_ALLOW_X11"))
        return std::nullopt;
    const QByteArray before = qgetenv("QT_QPA_PLATFORM");
    qputenv("QT_QPA_PLATFORM", "wayland");
    return before;
}

static void restoreQpa(const std::optional<QByteArray> &before)
{
    if (!before)
        return;
    if (before->isNull())
        qunsetenv("QT_QPA_PLATFORM");
    else
        qputenv("QT_QPA_PLATFORM", *before);
}

// Turns the overlay into a layer-shell surface that covers its monitor. This must happen before
// the platform window exists, otherwise it becomes a normal decorated toplevel.
static void makeLayerShellOverlay(QWindow *w)
{
    if (w->handle())
        w->destroy();
    auto *ls = LayerShellQt::Window::get(w);
    ls->setScope(QStringLiteral("lootingglass-overlay"));
    ls->setLayer(LayerShellQt::Window::LayerOverlay);
    ls->setKeyboardInteractivity(LayerShellQt::Window::KeyboardInteractivityOnDemand);
    ls->setActivateOnShow(true);
    // The surface covers its whole monitor (over panels) and is transparent. QML draws the
    // overlay's card where its margins put it, and the input region is the card, so clicks
    // beside it reach the game. Moving or resizing the overlay then only redraws the card:
    // moving the surface itself would need the compositor, which applies it a frame or more
    // after the pointer events that asked for it, so a drag would fight its own moves.
    using LayerShellQt::Window;
    ls->setAnchors(Window::Anchors(Window::AnchorTop | Window::AnchorBottom | Window::AnchorLeft
                                   | Window::AnchorRight));
    ls->setExclusiveZone(-1);
    w->setProperty("coversMonitor", true);
    // The monitor, input region and keyboard come from QML properties, applied on every show:
    // the surface is recreated on every show, so its monitor is chosen each time.
    auto apply = [w, ls] {
        if (QScreen *s = screenNamed(w->property("overlayScreen").toString())) {
            if (ls->screen() != s)
                ls->setScreen(s);
        } else if (!ls->wantsToBeOnActiveScreen()) {
            // The active screen: the game's when the hotkey is pressed.
            ls->setWantsToBeOnActiveScreen(true);
        }
        const QRegion card(w->property("cardRect").toRect());
        if (w->mask() != card)
            w->setMask(card);
        // Off while the game copies an item, so Ctrl+C reaches the game with the overlay still
        // on screen.
        const auto keyboard = w->property("wantsKeyboard").toBool() ? Window::KeyboardInteractivityOnDemand
                                                                     : Window::KeyboardInteractivityNone;
        if (ls->keyboardInteractivity() != keyboard)
            ls->setKeyboardInteractivity(keyboard);
    };
    apply();
    QObject::connect(w, &QWindow::visibleChanged, w, apply);
    // Moves, resizes and monitor changes while it's shown.
    followProperties(w, {"overlayScreen", "cardRect", "wantsKeyboard"}, [w, ls, apply] {
        if (!w->isVisible())
            return;
        QScreen *screenBefore = ls->screen();
        apply();
        // A layer surface can't change monitors: moved to another one, show it again there.
        if (ls->screen() != screenBefore) {
            w->hide();
            w->show();
        }
    });
}
#endif

// Makes the overlay a frameless always-on-top tool window the size of the card, on the monitor
// it was moved to or else the one under the cursor (the game's), where QML puts it.
static void makeToolWindowOverlay(QWindow *w)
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

// The overlay's window: a layer-shell surface where Qt talks to a Wayland compositor, otherwise a
// tool window. Layer shell is a Wayland protocol, so off screen (QT_QPA_PLATFORM=offscreen for
// snapshots and measuring) or on X11 (LOOTINGGLASS_ALLOW_X11) there's no compositor to make the
// surface cover its monitor: the window would stay 1×1 pixels, with no room for the card.
static void makeOverlay(QWindow *w)
{
#ifdef LOOTINGGLASS_LAYER_SHELL
    if (QGuiApplication::platformName().startsWith(QLatin1String("wayland"))) {
        makeLayerShellOverlay(w);
        return;
    }
#endif
    makeToolWindowOverlay(w);
}

// Implemented in Rust (src/bridge.rs): Looting Glass's User-Agent as NUL-terminated UTF-8 in
// buf, returning the size it needs with the NUL.
extern "C" size_t lootingglass_user_agent(char *buf, size_t len);

// Item icons, from GGG's image server, say who is asking, like every other request to GGG.
class UserAgentNetwork : public QNetworkAccessManager
{
public:
    using QNetworkAccessManager::QNetworkAccessManager;

protected:
    QNetworkReply *createRequest(Operation op, const QNetworkRequest &request, QIODevice *data) override
    {
        QByteArray agent(128, '\0');
        const size_t needed = lootingglass_user_agent(agent.data(), agent.size());
        if (needed > size_t(agent.size())) {
            agent.resize(needed);
            lootingglass_user_agent(agent.data(), agent.size());
        }
        agent.truncate(needed - 1);
        QNetworkRequest tagged(request);
        tagged.setHeader(QNetworkRequest::UserAgentHeader, agent);
        return QNetworkAccessManager::createRequest(op, tagged, data);
    }
};

// Called from Rust (any thread): end the event loop with exit code `code`, so
// lootingglass_qt_main returns it.
extern "C" void lootingglass_qt_quit(int code)
{
    QMetaObject::invokeMethod(qApp, [code] { QCoreApplication::exit(code); }, Qt::QueuedConnection);
}

// How Qt is set up before the first window opens, decided in Rust (QtStart in src/main.rs,
// laid out the same).
struct QtStart {
    // The Qt Quick style to set (theme::Style): KDE's Breeze, or Fusion, which unlike the native
    // Windows controls draws everything from the palette, so the windows follow the theme. Only
    // the Qt Quick style changes: switching the widget style too would swap the app palette for
    // Fusion's built-in light one. Null leaves a style the user set in place.
    const char *quickStyle;
    // Draw with Qt Quick's software renderer rather than the GPU (renderer::Renderer).
    bool software;
    // Print Qt's messages, QML's included, on stderr even when it isn't a terminal.
    bool logToStderr;
};

extern "C" int lootingglass_qt_main(const QtStart *start)
{
    static int argc = 1;
    static char arg0[] = "lootingglass";
    static char *argv[] = {arg0, nullptr};
    if (start->logToStderr)
        qputenv("QT_FORCE_STDERR_LOGGING", "1");

#ifdef LOOTINGGLASS_LAYER_SHELL
    const auto qpaBefore = preferWayland();
    QApplication app(argc, argv);
    restoreQpa(qpaBefore);
#else
    QApplication app(argc, argv);
#endif
    app.setApplicationName(QStringLiteral("Looting Glass"));
    app.setDesktopFileName(QStringLiteral("dev.lootingglass.LootingGlass"));
    const QIcon bundledIcon(QStringLiteral(":/qt/qml/dev/lootingglass/data/icons/dev.lootingglass.LootingGlass.svg"));
    app.setWindowIcon(QIcon::fromTheme(QStringLiteral("dev.lootingglass.LootingGlass"), bundledIcon));
    app.setQuitOnLastWindowClosed(false);
    if (start->quickStyle)
        QQuickStyle::setStyle(QString::fromUtf8(start->quickStyle));
    if (start->software)
        QQuickWindow::setGraphicsApi(QSGRendererInterface::Software);
#ifdef LOOTINGGLASS_QT_TRAY
    setupTray(app);
#endif

    QQmlApplicationEngine engine;
    // Every image comes from a provider: an image loaded by URL would load every installed
    // image format plugin (bundled_svgs.h).
    const QString module = QStringLiteral(":/qt/qml/dev/lootingglass");
    engine.addImageProvider(QStringLiteral("bundled"), new BundledSvgs(module));
    engine.addImageProvider(QStringLiteral("item-icons"), new ItemIcons(new UserAgentNetwork(&engine)));
    engine.load(QUrl(QStringLiteral("qrc:/qt/qml/dev/lootingglass/qml/Main.qml")));
    if (engine.rootObjects().isEmpty())
        return 1;

    if (auto *overlay = qobject_cast<QWindow *>(engine.rootObjects().first()))
        makeOverlay(overlay);
    return app.exec();
}
