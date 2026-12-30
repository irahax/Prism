import QtQuick 6.5
import QtQuick.Controls 6.5
import QtQuick.Layouts 6.5

Item {
    id: root

    property var controller
    signal showLyrics()
    signal showQueue()

    function clockText(milliseconds) {
        const seconds = Math.max(0, Math.floor(milliseconds / 1000))
        const minutes = Math.floor(seconds / 60)
        const remainder = String(seconds % 60).padStart(2, "0")
        return minutes + ":" + remainder
    }

    Rectangle {
        anchors.fill: parent
        radius: height / 2
        color: "#E82B332E"
        border.width: 1
        border.color: "#536153"
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 13
        anchors.rightMargin: 16
        spacing: 8

        Rectangle {
            Layout.preferredWidth: 42
            Layout.preferredHeight: 42
            radius: 13
            color: "#142419"
            clip: true

            Image {
                anchors.fill: parent
                source: root.controller ? root.controller.coverArtUrl : ""
                visible: root.controller && root.controller.coverArtUrl.toString().length > 0
                fillMode: Image.PreserveAspectCrop
                asynchronous: true
            }

            Text {
                anchors.centerIn: parent
                text: "P"
                color: "#8DDB79"
                font.pixelSize: 25
                font.weight: Font.Bold
                visible: !root.controller || root.controller.coverArtUrl.toString().length === 0
            }
        }

        ColumnLayout {
            Layout.preferredWidth: 142
            Layout.maximumWidth: 190
            spacing: 1

            Text {
                Layout.fillWidth: true
                text: root.controller ? root.controller.title : "Prism"
                color: "#E7EDE5"
                font.pixelSize: 12
                font.weight: Font.DemiBold
                elide: Text.ElideRight
            }

            Text {
                Layout.fillWidth: true
                text: root.controller ? root.controller.artist : "LOCAL PLAYER"
                color: "#AAB6A9"
                font.pixelSize: 10
                elide: Text.ElideRight
            }
        }

        ToolButton {
            text: "◀"
            enabled: root.controller && root.controller.currentIndex >= 0
            onClicked: root.controller.previous()
            ToolTip.visible: hovered
            ToolTip.text: "Previous"
            contentItem: Text {
                text: parent.text
                color: parent.enabled ? "#D5DED3" : "#687568"
                font.pixelSize: 15
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
            }
            background: Rectangle { radius: 18; color: parent.hovered ? "#39483B" : "transparent" }
        }

        ToolButton {
            text: root.controller && root.controller.playing ? "Ⅱ" : "▶"
            enabled: root.controller && root.controller.currentIndex >= 0
            onClicked: root.controller.togglePlayback()
            background: Rectangle {
                radius: 20
                color: parent.hovered ? "#A7E99A" : "#8DDB79"
            }
            contentItem: Text {
                text: parent.text
                color: "#0B1A0E"
                font.pixelSize: 19
                font.weight: Font.Bold
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
            }
            ToolTip.visible: hovered
            ToolTip.text: root.controller && root.controller.playing ? "Pause" : "Play"
        }

        ToolButton {
            text: "▶"
            enabled: root.controller && root.controller.currentIndex >= 0
            onClicked: root.controller.next()
            ToolTip.visible: hovered
            ToolTip.text: "Next"
            contentItem: Text {
                text: parent.text
                color: parent.enabled ? "#D5DED3" : "#687568"
                font.pixelSize: 15
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
            }
            background: Rectangle { radius: 18; color: parent.hovered ? "#39483B" : "transparent" }
        }

        Text {
            text: root.controller ? root.clockText(root.controller.position) : "0:00"
            color: "#D6DED4"
            font.pixelSize: 10
            Layout.leftMargin: 4
        }

        Slider {
            id: progress
            Layout.fillWidth: true
            Layout.minimumWidth: 100
            from: 0
            to: root.controller && root.controller.duration > 0 ? root.controller.duration : 1
            value: root.controller ? root.controller.position : 0
            enabled: root.controller && root.controller.duration > 0
            onMoved: root.controller.seek(value)

            background: Rectangle {
                x: progress.leftPadding
                y: progress.topPadding + progress.availableHeight / 2 - height / 2
                width: progress.availableWidth
                height: 3
                radius: 2
                color: "#59665A"

                Rectangle {
                    width: progress.visualPosition * parent.width
                    height: parent.height
                    radius: 2
                    color: "#8DDB79"
                }
            }

            handle: Rectangle {
                x: progress.leftPadding + progress.visualPosition * (progress.availableWidth - width)
                y: progress.topPadding + progress.availableHeight / 2 - height / 2
                width: 9
                height: 9
                radius: 5
                color: "#A3E997"
                border.color: "#D3F4CC"
            }
        }

        Text {
            text: root.controller ? root.clockText(root.controller.duration) : "0:00"
            color: "#D6DED4"
            font.pixelSize: 10
            Layout.rightMargin: 4
        }

        ToolButton {
            text: "♪"
            onClicked: root.showLyrics()
            ToolTip.visible: hovered
            ToolTip.text: "Lyrics"
            contentItem: Text {
                text: parent.text
                color: "#D5DED3"
                font.pixelSize: 19
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
            }
            background: Rectangle { radius: 18; color: parent.hovered ? "#39483B" : "transparent" }
        }

        ToolButton {
            text: "☷"
            onClicked: root.showQueue()
            ToolTip.visible: hovered
            ToolTip.text: "Queue"
            contentItem: Text {
                text: parent.text
                color: "#D5DED3"
                font.pixelSize: 19
                horizontalAlignment: Text.AlignHCenter
                verticalAlignment: Text.AlignVCenter
            }
            background: Rectangle { radius: 18; color: parent.hovered ? "#39483B" : "transparent" }
        }

        Slider {
            id: volume
            Layout.preferredWidth: 76
            from: 0
            to: 1
            value: root.controller ? root.controller.volume : 0.8
            onMoved: root.controller.setVolume(value)

            background: Rectangle {
                x: volume.leftPadding
                y: volume.topPadding + volume.availableHeight / 2 - height / 2
                width: volume.availableWidth
                height: 3
                radius: 2
                color: "#59665A"
                Rectangle {
                    width: volume.visualPosition * parent.width
                    height: parent.height
                    radius: 2
                    color: "#8DDB79"
                }
            }

            handle: Rectangle {
                x: volume.leftPadding + volume.visualPosition * (volume.availableWidth - width)
                y: volume.topPadding + volume.availableHeight / 2 - height / 2
                width: 8
                height: 8
                radius: 4
                color: "#A3E997"
            }
        }
    }
}
