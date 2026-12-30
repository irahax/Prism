# Playback and Lyrics

## Local audio

The first prototype opens audio files selected through the operating system file dialog. The selected files are appended to an in-memory queue. Selecting a queue entry starts it immediately.

The playback controller owns the media player and audio output. The interface sends commands and observes controller properties.

## Metadata and cover art

Title and artist are read from embedded media metadata when available. The file name is the fallback title, and a generic local-file label is the fallback artist.

Embedded cover art is cached locally so QML can display it as an image. The cache is disposable; the original audio file remains untouched. If a file has no embedded artwork, Prism displays its built-in placeholder.

## LRC format

Prism accepts a user-selected .lrc file. Timestamped lines use the common form:

~~~text
[00:12.34]First timed line
[00:16.80]Second timed line
~~~

Timestamp fractions are normalized to milliseconds. The active line is the last timestamp not greater than the playback position. Lines without a recognized timestamp are ignored in the initial parser.

Lyrics are not downloaded, searched, or transmitted. The user chooses the file and is responsible for matching it to the currently playing track.

## Queue behavior

The queue is held in memory in the prototype. Next advances to the following entry. Previous restarts the current track when it is more than a few seconds in; otherwise it selects the previous queue entry where one exists.

Queue persistence, playlists, shuffle, repeat, and library scanning are later milestones.

## Codec support

Prism uses Qt Multimedia. Available formats depend on the platform backend and installed codecs. A supported filename extension does not guarantee that the current system can decode that particular file.
