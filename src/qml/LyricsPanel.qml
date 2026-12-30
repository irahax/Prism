import QtQuick 6.5
import QtQuick.Controls 6.5
import QtQuick.Layouts 6.5

Item {
    id: root

    property var controller
    property color accent: "#8DDB79"
    signal requestLyrics()

    ColumnLayout {
        anchors.fill: parent
        spacing: 14

        RowLayout {
            Layout.fillWidth: true

            Text {
                text: "LYRICS"
                color: "#89988A"
                font.pixelSize: 11
                font.letterSpacing: 2
                font.weight: Font.DemiBold
            }

            Item { Layout.fillWidth: true }

            Button {
                text: "LOAD .LRC"
                onClicked: root.requestLyrics()
                background: Rectangle {
                    radius: 14
                    color: parent.hovered ? "#344737" : "#26382A"
                    border.color: "#4A604A"
                }
                contentItem: Text {
                    text: parent.text
                    color: "#DCE8D8"
                    font.pixelSize: 10
                    font.weight: Font.DemiBold
                    leftPadding: 4
                    rightPadding: 4
                }
            }
        }

        Text {
            Layout.fillWidth: true
            text: root.controller ? root.controller.title : ""
            color: "#E7EEE5"
            font.pixelSize: 17
            font.weight: Font.DemiBold
            elide: Text.ElideRight
        }

        ListView {
            id: lyricList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 16
            model: root.controller ? root.controller.lyrics : []

            delegate: Text {
                required property var modelData
                required property int index
                width: lyricList.width
                text: modelData.text
                color: index === root.controller.currentLyricIndex ? root.accent : "#C5CEC3"
                opacity: index === root.controller.currentLyricIndex ? 1.0 : 0.72
                font.pixelSize: index === root.controller.currentLyricIndex ? 23 : 20
                font.weight: index === root.controller.currentLyricIndex ? Font.Bold : Font.DemiBold
                wrapMode: Text.WordWrap
                lineHeight: 1.13
            }

            Connections {
                target: root.controller
                function onCurrentLyricIndexChanged() {
                    if (root.controller.currentLyricIndex >= 0)
                        lyricList.positionViewAtIndex(root.controller.currentLyricIndex, ListView.Center)
                }
            }

            Component.onCompleted: {
                if (root.controller && root.controller.currentLyricIndex >= 0)
                    positionViewAtIndex(root.controller.currentLyricIndex, ListView.Center)
            }
        }

        Text {
            Layout.fillWidth: true
            visible: !root.controller || root.controller.lyrics.length === 0
            text: "No timed lyrics loaded.\nChoose a matching .lrc file to follow the song."
            color: "#899889"
            font.pixelSize: 16
            lineHeight: 1.3
            wrapMode: Text.WordWrap
            horizontalAlignment: Text.AlignLeft
        }

        Text {
            Layout.fillWidth: true
            visible: root.controller && root.controller.errorText.length > 0
            text: root.controller ? root.controller.errorText : ""
            color: "#E7A09A"
            font.pixelSize: 11
            wrapMode: Text.WordWrap
        }
    }
}
