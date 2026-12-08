#include "item_icons.h"

#include <QImageReader>
#include <QNetworkAccessManager>
#include <QNetworkReply>
#include <QPointer>
#include <QQuickImageResponse>

namespace {

// Longest an icon may take: a stalled image server must not keep the download open for good.
constexpr std::chrono::seconds TIMEOUT{30};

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
        QNetworkRequest request(url);
        request.setTransferTimeout(TIMEOUT);
        m_reply = network->get(request);
        connect(m_reply, &QNetworkReply::finished, this, [this] {
            m_reply->deleteLater();
            decode(m_reply);
            emit finished();
        });
    }

    // The icon is no longer wanted (its list closed): stop the download. Aborting finishes the
    // reply, which finishes the response as Qt requires.
    void cancel() override
    {
        if (m_reply)
            m_reply->abort();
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
    QPointer<QNetworkReply> m_reply;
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
