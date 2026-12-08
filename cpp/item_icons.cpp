#include "item_icons.h"

#include <QImageReader>
#include <QNetworkAccessManager>
#include <QNetworkReply>
#include <QQuickImageResponse>

namespace {

// One icon's download. It lives on the network manager's thread, where its reply is.
class ItemIconResponse : public QQuickImageResponse
{
public:
    explicit ItemIconResponse(QSize requestedSize)
        : m_requestedSize(requestedSize)
    {
    }

    void fetch(QNetworkAccessManager *network, const QUrl &url)
    {
        QNetworkReply *reply = network->get(QNetworkRequest(url));
        connect(reply, &QNetworkReply::finished, this, [this, reply] {
            reply->deleteLater();
            decode(reply);
            emit finished();
        });
    }

    QQuickTextureFactory *textureFactory() const override
    {
        return QQuickTextureFactory::textureFactoryForImage(m_image);
    }

    QString errorString() const override { return m_error; }

private:
    void decode(QNetworkReply *reply)
    {
        if (reply->error() != QNetworkReply::NoError) {
            m_error = reply->errorString();
            return;
        }
        QImageReader reader(reply, "png");
        if (!m_requestedSize.isEmpty())
            reader.setScaledSize(m_requestedSize);
        m_image = reader.read();
        if (m_image.isNull())
            m_error = reader.errorString();
    }

    const QSize m_requestedSize;
    QImage m_image;
    QString m_error;
};

} // namespace

ItemIcons::ItemIcons(QNetworkAccessManager *network)
    : m_network(network)
{
}

QQuickImageResponse *ItemIcons::requestImageResponse(const QString &id, const QSize &requestedSize)
{
    // Called on Qt Quick's image loading thread; the download runs where the network manager is.
    auto *response = new ItemIconResponse(requestedSize);
    response->moveToThread(m_network->thread());
    QMetaObject::invokeMethod(response, [response, network = m_network, url = QUrl(id)] { response->fetch(network, url); });
    return response;
}
