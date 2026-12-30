import QtQuick 6.5
import QtQuick.Controls 6.5
import QtQuick.Dialogs 6.5
import QtQuick.Layouts 6.5
import QtQuick.Window 6.5

Window {
    id: root

    visible: true
    width: 1366
    height: 768
    minimumWidth: 920
    minimumHeight: 620
    color: "#07170B"
    title: "Prism"
    visibility: Window.Windowed

    property string selectedPanel: "lyrics"
    property color accent: player.accentColor

    FileDialog {
        id: audioDialog
        title: "Add audio files"
        fileMode: FileDialog.OpenFiles
        nameFilters: [
            "Audio files (*.mp3 *.flac *.ogg *.opus *.wav *.m4a *.aac *.aiff *.wma)",
            "All files (*)"
        ]
        onAccepted: player.addFiles(selectedFiles)
    }

    FileDialog {
        id: lyricsDialog
        title: "Open timed lyrics"
        fileMode: FileDialog.OpenFile
        nameFilters: ["LRC lyrics (*.lrc)", "Text files (*.txt)", "All files (*)"]
        onAccepted: player.loadLyrics(selectedFile)
    }

    Menu {
        id: moreMenu
        MenuItem {
            text: "Add audio files"
            onTriggered: audioDialog.open()
        }
        MenuItem {
            text: "Load LRC lyrics"
            onTriggered: lyricsDialog.open()
        }
        MenuSeparator {}
        MenuItem {
            text: "Quit Prism"
            onTriggered: Qt.quit()
        }
    }

    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: "#07170B" }
            GradientStop { position: 0.55; color: "#0A1D0E" }
            GradientStop { position: 1.0; color: "#061309" }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        anchors.leftMargin: 26
        anchors.rightMargin: 26
        anchors.topMargin: 14
        anchors.bottomMargin: 104
        spacing: 16

        RowLayout {
            Layout.fillWidth: true
            Layout.preferredHeight: 44

            ToolButton {
                text: "⌄"
                font.pixelSize: 24
                onClicked: root.showMinimized()
                background: Rectangle {
                    radius: 20
                    color: parent.hovered ? "#26372B" : "#18251C"
                    border.color: "#344638"
                }
                contentItem: Text {
                    text: parent.text
                    color: "#DCE6DA"
                    font: parent.font
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }
                ToolTip.visible: hovered
                ToolTip.text: "Minimize"
            }

            Item { Layout.fillWidth: true }

            Rectangle {
                radius: 24
                color: "#B629332C"
                border.color: "#526052"
                Layout.preferredWidth: 300
                Layout.preferredHeight: 42

                Row {
                    anchors.fill: parent
                    anchors.margins: 4
                    spacing: 3

                    Repeater {
                        model: [
                            { label: "Horizon", key: "horizon" },
                            { label: "Lyrics", key: "lyrics" },
                            { label: "Queue", key: "queue" }
                        ]

                        delegate: Button {
                            required property var modelData
                            width: 94
                            height: 34
                            text: modelData.label
                            checkable: true
                            checked: root.selectedPanel === modelData.key
                            onClicked: root.selectedPanel = modelData.key
                            background: Rectangle {
                                radius: 20
                                color: parent.checked ? "#465047" : (parent.hovered ? "#374238" : "transparent")
                            }
                            contentItem: Text {
                                text: parent.text
                                color: parent.checked ? "#F1F4EF" : "#B9C3B8"
                                font.pixelSize: 13
                                horizontalAlignment: Text.AlignHCenter
                                verticalAlignment: Text.AlignVCenter
                            }
                        }
                    }
                }
            }

            Item { Layout.fillWidth: true }

            ToolButton {
                text: "+"
                font.pixelSize: 24
                onClicked: audioDialog.open()
                background: Rectangle {
                    radius: 20
                    color: parent.hovered ? "#26372B" : "#18251C"
                    border.color: "#344638"
                }
                contentItem: Text {
                    text: parent.text
                    color: "#DCE6DA"
                    font: parent.font
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }
                ToolTip.visible: hovered
                ToolTip.text: "Add audio"
            }

            ToolButton {
                text: "⋯"
                font.pixelSize: 23
                onClicked: moreMenu.open()
                background: Rectangle {
                    radius: 20
                    color: parent.hovered ? "#26372B" : "#18251C"
                    border.color: "#344638"
                }
                contentItem: Text {
                    text: parent.text
                    color: "#DCE6DA"
                    font: parent.font
                    horizontalAlignment: Text.AlignHCenter
                    verticalAlignment: Text.AlignVCenter
                }
                ToolTip.visible: hovered
                ToolTip.text: "More"
            }
        }

        RowLayout {
            id: mainContent
            Layout.fillWidth: true
            Layout.fillHeight: true
            spacing: 24

            ColumnLayout {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumWidth: 480
                spacing: 4

                HorizonView {
                    Layout.fillWidth: true
                    Layout.fillHeight: true
                    title: player.title
                    artist: player.artist
                    coverUrl: player.coverArtUrl
                    accent: root.accent
                    playing: player.playing
                }
            }

            Rectangle {
                visible: root.selectedPanel !== "horizon"
                Layout.preferredWidth: Math.min(440, Math.max(310, root.width * 0.35))
                Layout.minimumWidth: 300
                Layout.fillHeight: true
                radius: 22
                color: "#C9142418"
                border.color: "#283B2D"

                Loader {
                    anchors.fill: parent
                    anchors.margins: 22
                    sourceComponent: root.selectedPanel === "queue" ? queueComponent : lyricsComponent
                }
            }
        }
    }

    PlayerBar {
        id: playerBar
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 20
        width: Math.min(parent.width - 80, 1040)
        height: 68
        controller: player
        onShowLyrics: root.selectedPanel = "lyrics"
        onShowQueue: root.selectedPanel = "queue"
    }

    Component {
        id: lyricsComponent
        LyricsPanel {
            controller: player
            accent: root.accent
            onRequestLyrics: lyricsDialog.open()
        }
    }

    Component {
        id: queueComponent
        QueuePanel {
            controller: player
            accent: root.accent
        }
    }
}
