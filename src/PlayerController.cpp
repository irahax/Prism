#include "PlayerController.hpp"

#include <QCryptographicHash>
#include <QDir>
#include <QFile>
#include <QFileInfo>
#include <QImage>
#include <QMediaMetaData>
#include <QRegularExpression>
#include <QStandardPaths>
#include <QVariantMap>

#include <algorithm>

namespace {

QString metadataString(const QVariant &value)
{
    if (value.canConvert<QStringList>())
        return value.toStringList().join(QStringLiteral(", "));
    return value.toString();
}

} // namespace

PlayerController::PlayerController(QObject *parent)
    : QObject(parent),
      m_player(new QMediaPlayer(this)),
      m_audioOutput(new QAudioOutput(this))
{
    m_audioOutput->setVolume(m_volume);
    m_player->setAudioOutput(m_audioOutput);

    connect(m_player, &QMediaPlayer::positionChanged, this, [this](qint64 position) {
        m_position = position;
        emit positionChanged();
        updateCurrentLyric();
    });

    connect(m_player, &QMediaPlayer::durationChanged, this, [this](qint64 duration) {
        m_duration = duration;
        emit durationChanged();
    });

    connect(m_player, &QMediaPlayer::playbackStateChanged, this, [this] {
        emit playingChanged();
    });

    connect(m_player, &QMediaPlayer::metaDataChanged, this, [this] {
        updateMetadata();
    });

    connect(m_player, &QMediaPlayer::mediaStatusChanged, this,
            [this](QMediaPlayer::MediaStatus status) {
        if (status == QMediaPlayer::EndOfMedia)
            next();
    });

    connect(m_player, &QMediaPlayer::errorOccurred, this,
            [this](QMediaPlayer::Error, const QString &message) {
        setError(message);
    });
}

QString PlayerController::title() const { return m_title; }
QString PlayerController::artist() const { return m_artist; }
qint64 PlayerController::position() const { return m_position; }
qint64 PlayerController::duration() const { return m_duration; }
qreal PlayerController::volume() const { return m_volume; }
bool PlayerController::playing() const
{
    return m_player->playbackState() == QMediaPlayer::PlayingState;
}
int PlayerController::currentIndex() const { return m_currentIndex; }
QVariantList PlayerController::queue() const { return m_queue; }
QVariantList PlayerController::lyrics() const { return m_lyrics; }
int PlayerController::currentLyricIndex() const { return m_currentLyricIndex; }
QUrl PlayerController::coverArtUrl() const { return m_coverArtUrl; }
QColor PlayerController::accentColor() const { return m_accentColor; }
QString PlayerController::errorText() const { return m_errorText; }

void PlayerController::addFiles(const QVariantList &urls)
{
    for (const QVariant &entry : urls) {
        QUrl url = entry.toUrl();
        if (!url.isValid() || url.isEmpty())
            url = QUrl::fromLocalFile(entry.toString());

        if (!url.isLocalFile() || !QFileInfo::exists(url.toLocalFile()))
            continue;

        const QFileInfo info(url.toLocalFile());
        const QVariantMap item{
            {QStringLiteral("url"), url.toString()},
            {QStringLiteral("title"), info.completeBaseName()},
            {QStringLiteral("artist"), QStringLiteral("LOCAL FILE")}
        };
        m_queue.append(item);
    }

    emit queueChanged();
    if (m_currentIndex < 0 && !m_queue.isEmpty())
        playIndex(0);
}

void PlayerController::playIndex(int index)
{
    if (index < 0 || index >= m_queue.size())
        return;

    m_currentIndex = index;
    const QVariantMap item = m_queue.at(index).toMap();
    const QUrl url(item.value(QStringLiteral("url")).toString());

    m_player->stop();
    m_player->setSource(url);
    m_position = 0;
    m_duration = 0;
    m_title = item.value(QStringLiteral("title")).toString();
    m_artist = item.value(QStringLiteral("artist")).toString();
    m_coverArtUrl = QUrl();
    m_accentColor = QColor(QStringLiteral("#8DDB79"));
    m_lyrics.clear();
    m_currentLyricIndex = -1;
    m_errorText.clear();

    emit currentIndexChanged();
    emit trackChanged();
    emit positionChanged();
    emit durationChanged();
    emit coverArtChanged();
    emit accentColorChanged();
    emit lyricsChanged();
    emit currentLyricIndexChanged();
    emit errorChanged();

    m_player->play();
}

void PlayerController::togglePlayback()
{
    if (m_currentIndex < 0)
        return;

    if (playing())
        m_player->pause();
    else
        m_player->play();
}

void PlayerController::next()
{
    if (m_currentIndex >= 0 && m_currentIndex + 1 < m_queue.size())
        playIndex(m_currentIndex + 1);
    else if (m_currentIndex >= 0)
        m_player->stop();
}

void PlayerController::previous()
{
    if (m_position > 5000 || m_currentIndex <= 0) {
        seek(0);
        return;
    }

    playIndex(m_currentIndex - 1);
}

void PlayerController::seek(qint64 positionMs)
{
    m_player->setPosition(std::clamp<qint64>(positionMs, 0, m_duration));
}

void PlayerController::setVolume(qreal volume)
{
    const qreal bounded = std::clamp<qreal>(volume, 0.0, 1.0);
    if (qFuzzyCompare(m_volume, bounded))
        return;

    m_volume = bounded;
    m_audioOutput->setVolume(m_volume);
    emit volumeChanged();
}

void PlayerController::loadLyrics(const QUrl &url)
{
    if (!url.isLocalFile()) {
        setError(QStringLiteral("Lyrics must be loaded from a local LRC file."));
        return;
    }

    QFile file(url.toLocalFile());
    if (!file.open(QIODevice::ReadOnly | QIODevice::Text)) {
        setError(QStringLiteral("Could not read the selected lyrics file."));
        return;
    }

    const QRegularExpression timestamp(
        QString::fromLatin1(R"(\[(\d{2}):(\d{2})(?:[.:](\d{1,3}))?\])"));
    QVariantList parsed;
    const QString content = QString::fromUtf8(file.readAll());
    const QStringList lines = content.split(QLatin1Char('\n'));

    for (const QString &line : lines) {
        auto matches = timestamp.globalMatch(line);
        QList<qint64> times;
        int textStart = -1;

        while (matches.hasNext()) {
            const QRegularExpressionMatch match = matches.next();
            const qint64 minutes = match.captured(1).toLongLong();
            const qint64 seconds = match.captured(2).toLongLong();
            QString fraction = match.captured(3);
            while (fraction.size() < 3)
                fraction.append(QLatin1Char('0'));
            const qint64 milliseconds = fraction.isEmpty() ? 0 : fraction.toLongLong();
            times.append(minutes * 60000 + seconds * 1000 + milliseconds);
            textStart = match.capturedEnd();
        }

        if (times.isEmpty() || textStart < 0)
            continue;

        const QString text = line.mid(textStart).trimmed();
        if (text.isEmpty())
            continue;

        for (const qint64 time : times) {
            parsed.append(QVariantMap{
                {QStringLiteral("time"), time},
                {QStringLiteral("text"), text}
            });
        }
    }

    std::stable_sort(parsed.begin(), parsed.end(), [](const QVariant &left, const QVariant &right) {
        return left.toMap().value(QStringLiteral("time")).toLongLong()
             < right.toMap().value(QStringLiteral("time")).toLongLong();
    });

    m_lyrics = parsed;
    m_currentLyricIndex = -1;
    emit lyricsChanged();
    emit currentLyricIndexChanged();
    updateCurrentLyric();
    m_errorText.clear();
    emit errorChanged();
}

void PlayerController::updateMetadata()
{
    const QMediaMetaData metadata = m_player->metaData();

    const QString title = metadataString(metadata.value(QMediaMetaData::Title));
    const QString artist = metadataString(metadata.value(QMediaMetaData::ContributingArtist));
    const QString albumArtist = metadataString(metadata.value(QMediaMetaData::AlbumArtist));
    const QString author = metadataString(metadata.value(QMediaMetaData::Author));

    if (!title.isEmpty())
        m_title = title;
    if (!artist.isEmpty())
        m_artist = artist;
    else if (!albumArtist.isEmpty())
        m_artist = albumArtist;
    else if (!author.isEmpty())
        m_artist = author;

    if (m_currentIndex >= 0 && m_currentIndex < m_queue.size()) {
        QVariantMap item = m_queue.at(m_currentIndex).toMap();
        item.insert(QStringLiteral("title"), m_title);
        item.insert(QStringLiteral("artist"), m_artist);
        m_queue[m_currentIndex] = item;
        emit queueChanged();
    }

    QImage cover = metadata.value(QMediaMetaData::CoverArtImage).value<QImage>();
    if (cover.isNull())
        cover = metadata.value(QMediaMetaData::ThumbnailImage).value<QImage>();

    if (!cover.isNull()) {
        const QString cacheDirectory =
            QStandardPaths::writableLocation(QStandardPaths::CacheLocation)
            + QStringLiteral("/covers");
        QDir().mkpath(cacheDirectory);

        const QByteArray key = QCryptographicHash::hash(
            m_player->source().toString().toUtf8(), QCryptographicHash::Sha256).toHex();
        const QString path = cacheDirectory + QStringLiteral("/") + QString::fromLatin1(key)
                           + QStringLiteral(".jpg");
        const QImage thumbnail = cover.scaled(800, 800, Qt::KeepAspectRatio,
                                              Qt::SmoothTransformation);
        if (thumbnail.save(path, "JPG", 88)) {
            m_coverArtUrl = QUrl::fromLocalFile(path);
            emit coverArtChanged();
        }

        const QColor sampled = cover.scaled(1, 1, Qt::IgnoreAspectRatio,
                                            Qt::SmoothTransformation).pixelColor(0, 0).toHsv();
        if (sampled.hue() >= 0) {
            m_accentColor = QColor::fromHsv(
                sampled.hue(),
                std::clamp(sampled.saturation(), 100, 230),
                std::clamp(sampled.value(), 150, 245));
            emit accentColorChanged();
        }
    }

    emit trackChanged();
}

void PlayerController::updateCurrentLyric()
{
    int active = -1;
    for (int i = 0; i < m_lyrics.size(); ++i) {
        const qint64 at = m_lyrics.at(i).toMap()
                              .value(QStringLiteral("time")).toLongLong();
        if (at > m_position)
            break;
        active = i;
    }

    if (active == m_currentLyricIndex)
        return;

    m_currentLyricIndex = active;
    emit currentLyricIndexChanged();
}

void PlayerController::setError(const QString &message)
{
    if (m_errorText == message)
        return;
    m_errorText = message;
    emit errorChanged();
}
