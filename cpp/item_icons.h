#pragma once

#include <QQuickAsyncImageProvider>

class QNetworkAccessManager;

// An exchange item's icon from GGG's image server, as image://item-icons/<its URL>. Loaded by URL,
// Qt Quick would load every installed image format plugin first (see bundled_svgs.h); this fetches
// the icon itself and decodes it as PNG, the only format the image server sends.
class ItemIcons : public QQuickAsyncImageProvider
{
public:
    // Fetches through `network`, which stays on its own thread and outlives the provider.
    explicit ItemIcons(QNetworkAccessManager *network);

    QQuickImageResponse *requestImageResponse(const QString &id, const QSize &requestedSize) override;

private:
    QNetworkAccessManager *const m_network;
};
