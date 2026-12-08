#pragma once

#include <QQuickImageProvider>
#include <QString>

// The app's own SVG icons, as image://bundled/<path in the QML module>, for example
// image://bundled/qml/icons/pin.svg. Loading any image by file or network URL makes Qt Quick ask
// QImageReader for every format it can read, which loads every installed image format plugin and
// keeps them for good: on KDE, 36 plugins and the codecs they link (HEIF, AV1, OpenEXR, raw
// photos, PDF, ...), over 10 MB, to show a few icons. Reading each file as SVG by name loads only
// the SVG plugin.
class BundledSvgs : public QQuickImageProvider
{
public:
    // The folder the paths start from: the QML module's resources in the app, the checkout in the
    // QML tests.
    explicit BundledSvgs(QString root);

    QImage requestImage(const QString &id, QSize *size, const QSize &requestedSize) override;

private:
    const QString m_root;
};
