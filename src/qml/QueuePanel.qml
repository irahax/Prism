import QtQuick 6.5
import QtQuick.Controls 6.5
import QtQuick.Layouts 6.5

Item {
    id: root

    property var controller
    property color accent: "#8DDB79"

    ColumnLayout {
        anchors.fill: parent
        spacing: 14

        RowLayout {
            Layout.fillWidth: true

            Text {
                text: "UP NEXT"
                color: "#89988A"
                font.pixelSize: 11
                font.letterSpacing: 2
                font.weight: Font.DemiBold
            }

            Item { Layout.fillWidth: true }

            Text {
                text: root.controller ? String(root.controller.queue.length) : "0"
                color: "#AAB8A8"
                font.pixelSize: 11
            }
        }

        ListView {
            id: queueList
            Layout.fillWidth: true
            Layout.fillHeight: true
            clip: true
            spacing: 7
            model: root.controller ? root.controller.queue : []

            delegate: Rectangle {
                required property var modelData
                required property int index
                width: queueList.width
                height: 58
                radius: 12
                color: root.controller && index === root.controller.currentIndex ? "#344735" : "transparent"
                border.color: root.controller && index === root.controller.currentIndex ? "#58734F" : "transparent"

                RowLayout {
                    anchors.fill: parent
                    anchors.leftMargin: 12
                    anchors.rightMargin: 10
                    spacing: 10

                    Text {
                        text: (index + 1).toString().padStart(2, "0")
                        color: root.controller && index === root.controller.currentIndex ? root.accent : "#758477"
                        font.pixelSize: 11
                    }

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 2

                        Text {
                            Layout.fillWidth: true
                            text: modelData.title
                            color: "#E2E9DF"
                            font.pixelSize: 13
                            font.weight: Font.DemiBold
                            elide: Text.ElideRight
                        }

                        Text {
                            Layout.fillWidth: true
                            text: modelData.artist
                            color: "#9EAD9E"
                            font.pixelSize: 10
                            elide: Text.ElideRight
                        }
                    }

                    Text {
                        text: root.controller && index === root.controller.currentIndex ? "NOW" : ""
                        color: root.accent
                        font.pixelSize: 9
                        font.weight: Font.Bold
                    }
                }

                MouseArea {
                    anchors.fill: parent
                    onClicked: root.controller.playIndex(index)
                }
            }
        }

        Text {
            Layout.fillWidth: true
            visible: !root.controller || root.controller.queue.length === 0
            text: "Your queue is empty.\nAdd local audio files with the + button."
            color: "#899889"
            font.pixelSize: 16
            lineHeight: 1.3
            wrapMode: Text.WordWrap
        }
    }
}
