#include "bundled_svgs.h"

#include <QImageReader>

BundledSvgs::BundledSvgs(QString root)
    : QQuickImageProvider(QQuickImageProvider::Image)
    , m_root(std::move(root))
{
}

QImage BundledSvgs::requestImage(const QString &id, QSize *size, const QSize &requestedSize)
{
    QImageReader reader(m_root + u'/' + id, "svg");
    *size = reader.size();
    if (!requestedSize.isEmpty())
        reader.setScaledSize(requestedSize);
    // A null image (no such file) makes the Image report it, with the URL, and show nothing.
    return reader.read();
}
