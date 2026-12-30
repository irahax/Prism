#pragma once

#include <QAudioOutput>
#include <QColor>
#include <QMediaPlayer>
#include <QObject>
#include <QUrl>
#include <QVariantList>

class PlayerController final : public QObject
{
    Q_OBJECT

    Q_PROPERTY(QString title READ title NOTIFY trackChanged)
    Q_PROPERTY(QString artist READ artist NOTIFY trackChanged)
    Q_PROPERTY(qint64 position READ position NOTIFY positionChanged)
    Q_PROPERTY(qint64 duration READ duration NOTIFY durationChanged)
    Q_PROPERTY(qreal volume READ volume WRITE setVolume NOTIFY volumeChanged)
    Q_PROPERTY(bool playing READ playing NOTIFY playingChanged)
    Q_PROPERTY(int currentIndex READ currentIndex NOTIFY currentIndexChanged)
    Q_PROPERTY(QVariantList queue READ queue NOTIFY queueChanged)
    Q_PROPERTY(QVariantList lyrics READ lyrics NOTIFY lyricsChanged)
    Q_PROPERTY(int currentLyricIndex READ currentLyricIndex NOTIFY currentLyricIndexChanged)
    Q_PROPERTY(QUrl coverArtUrl READ coverArtUrl NOTIFY coverArtChanged)
    Q_PROPERTY(QColor accentColor READ accentColor NOTIFY accentColorChanged)
    Q_PROPERTY(QString errorText READ errorText NOTIFY errorChanged)

public:
    explicit PlayerController(QObject *parent = nullptr);

    QString title() const;
    QString artist() const;
    qint64 position() const;
    qint64 duration() const;
    qreal volume() const;
    bool playing() const;
    int currentIndex() const;
    QVariantList queue() const;
    QVariantList lyrics() const;
    int currentLyricIndex() const;
    QUrl coverArtUrl() const;
    QColor accentColor() const;
    QString errorText() const;

    Q_INVOKABLE void addFiles(const QVariantList &urls);
    Q_INVOKABLE void playIndex(int index);
    Q_INVOKABLE void togglePlayback();
    Q_INVOKABLE void next();
    Q_INVOKABLE void previous();
    Q_INVOKABLE void seek(qint64 positionMs);
    Q_INVOKABLE void setVolume(qreal volume);
    Q_INVOKABLE void loadLyrics(const QUrl &url);

signals:
    void trackChanged();
    void positionChanged();
    void durationChanged();
    void volumeChanged();
    void playingChanged();
    void currentIndexChanged();
    void queueChanged();
    void lyricsChanged();
    void currentLyricIndexChanged();
    void coverArtChanged();
    void accentColorChanged();
    void errorChanged();

private:
    void updateMetadata();
    void updateCurrentLyric();
    void setError(const QString &message);

    QMediaPlayer *m_player = nullptr;
    QAudioOutput *m_audioOutput = nullptr;
    QString m_title;
    QString m_artist;
    QString m_errorText;
    qint64 m_position = 0;
    qint64 m_duration = 0;
    qreal m_volume = 0.8;
    int m_currentIndex = -1;
    int m_currentLyricIndex = -1;
    QVariantList m_queue;
    QVariantList m_lyrics;
    QUrl m_coverArtUrl;
    QColor m_accentColor = QColor(QStringLiteral("#8DDB79"));
};
