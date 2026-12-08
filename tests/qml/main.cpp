// Runs the tests in this folder like qmltestrunner, with what the app registers on its QML engine
// in cpp/main.cpp: the image providers, reading the checkout instead of the app's resources, and
// a plain network manager for item icons.
#include "bundled_svgs.h"
#include "item_icons.h"

#include <QNetworkAccessManager>
#include <QQmlEngine>
#include <QtQuickTest>

class Setup : public QObject
{
    Q_OBJECT

public slots:
    void qmlEngineAvailable(QQmlEngine *engine)
    {
        engine->addImportPath(QStringLiteral(QUICK_TEST_SOURCE_DIR "/imports"));
        engine->addImageProvider(QStringLiteral("bundled"), new BundledSvgs(QStringLiteral(LOOTINGGLASS_SOURCE_DIR)));
        engine->addImageProvider(QStringLiteral("item-icons"), new ItemIcons(new QNetworkAccessManager(engine)));
    }
};

QUICK_TEST_MAIN_WITH_SETUP(lootingglass, Setup)

#include "main.moc"
