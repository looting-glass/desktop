// Minimal Qt bootstrap. Lives in C++ only because KDE's Breeze style for Qt Quick
// (org.kde.desktop) needs a QApplication, which cxx-qt-lib does not wrap, and the image providers
// it registers subclass Qt classes, which cxx-qt can't.
// LOOTINGGLASS_LAYER_SHELL (set by build.rs on Linux) enables the Wayland layer-shell overlay.
// LOOTINGGLASS_QT_TRAY (set on Windows) adds a QSystemTrayIcon; Linux uses an SNI tray from Rust.
#include "bundled_svgs.h"
#include "item_icons.h"
#include "overlay.h"

#include <QApplication>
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
#include <QQuickStyle>
#include <QQuickWindow>
#include <QSGRendererInterface>
#include <QWindow>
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

#endif

// Implemented in Rust (src/qt_log.rs): writes a Qt message of type `type` to the app's log.
extern "C" void lootingglass_qt_log(int type, const char *category, const char *message);

// Every Qt message, QML's included, goes to the app's log, which is on stderr and in its file.
static void logToRust(QtMsgType type, const QMessageLogContext &context, const QString &message)
{
    lootingglass_qt_log(type, context.category ? context.category : "default", message.toUtf8().constData());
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
};

extern "C" int lootingglass_qt_main(const QtStart *start)
{
    static int argc = 1;
    static char arg0[] = "lootingglass";
    static char *argv[] = {arg0, nullptr};
    qInstallMessageHandler(logToRust);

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
