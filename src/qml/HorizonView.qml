import QtQuick 6.5
import QtQuick.Controls 6.5

Item {
    id: root

    property string title: ""
    property string artist: ""
    property url coverUrl
    property color accent: "#8DDB79"
    property bool playing: false
    property real phase: 0

    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: "#07190B" }
            GradientStop { position: 0.48; color: "#123519" }
            GradientStop { position: 0.72; color: "#0A2410" }
            GradientStop { position: 1.0; color: "#06160B" }
        }
    }

    Canvas {
        id: glowLayer
        anchors.fill: parent
        renderStrategy: Canvas.Threaded

        onPaint: {
            const ctx = getContext("2d")
            ctx.clearRect(0, 0, width, height)

            const glow = ctx.createRadialGradient(
                width * 0.53, height * 0.47, 8,
                width * 0.53, height * 0.47,
                Math.min(width, height) * 0.62)
            glow.addColorStop(0.0, Qt.rgba(root.accent.r, root.accent.g, root.accent.b, 0.46))
            glow.addColorStop(0.36, Qt.rgba(root.accent.r, root.accent.g, root.accent.b, 0.18))
            glow.addColorStop(1.0, Qt.rgba(root.accent.r, root.accent.g, root.accent.b, 0.0))
            ctx.fillStyle = glow
            ctx.fillRect(0, 0, width, height)
        }
    }

    Canvas {
        id: landscape
        anchors.left: parent.left
        anchors.right: parent.right
        anchors.bottom: parent.bottom
        height: parent.height * 0.37
        renderStrategy: Canvas.Threaded
        antialiasing: false

        onPaint: {
            const ctx = getContext("2d")
            ctx.clearRect(0, 0, width, height)

            const ridgeCount = 21
            for (let ridge = 0; ridge < ridgeCount; ++ridge) {
                const depth = ridge / ridgeCount
                const baseY = 3 + ridge * (height * 0.026)
                const amplitude = 1.6 + depth * 6.8

                ctx.beginPath()
                for (let x = 0; x <= width; x += 8) {
                    const nx = x / Math.max(1, width)
                    const waveA = Math.sin(nx * 17.0 + root.phase - ridge * 0.19)
                    const waveB = Math.sin(nx * 39.0 - root.phase * 0.62 + ridge * 0.31)
                    const waveC = Math.sin(nx * 7.0 + ridge * 0.12)
                    const y = baseY + waveA * amplitude + waveB * amplitude * 0.22 + waveC * 1.8
                    if (x === 0)
                        ctx.moveTo(x, y)
                    else
                        ctx.lineTo(x, y)
                }
                ctx.strokeStyle = "rgba(157, 231, 142, " + (0.18 + depth * 0.36) + ")"
                ctx.lineWidth = 0.75 + depth * 0.35
                ctx.stroke()
            }
        }
    }

    Rectangle {
        anchors.left: parent.left
        anchors.right: parent.right
        y: parent.height * 0.65
        height: 1
        gradient: Gradient {
            orientation: Gradient.Horizontal
            GradientStop { position: 0.0; color: "#117EBC52" }
            GradientStop { position: 0.5; color: "#A9E8A0" }
            GradientStop { position: 1.0; color: "#117EBC52" }
        }
    }

    Timer {
        interval: 50
        repeat: true
        running: root.playing
        onTriggered: {
            root.phase += 0.075
            landscape.requestPaint()
        }
    }

    Text {
        anchors.top: parent.top
        anchors.topMargin: 12
        anchors.horizontalCenter: parent.horizontalCenter
        text: root.title.length > 0 ? root.title : "Nothing playing"
        color: "#E6EEE4"
        font.pixelSize: 21
        font.weight: Font.DemiBold
        elide: Text.ElideRight
        width: parent.width * 0.8
        horizontalAlignment: Text.AlignHCenter
    }

    Text {
        anchors.top: parent.top
        anchors.topMargin: 42
        anchors.horizontalCenter: parent.horizontalCenter
        text: root.artist
        color: "#AEBDAE"
        font.pixelSize: 15
        elide: Text.ElideRight
        width: parent.width * 0.8
        horizontalAlignment: Text.AlignHCenter
    }

    Item {
        id: coverAnchor
        width: Math.min(parent.width * 0.43, parent.height * 0.45, 268)
        height: width
        anchors.horizontalCenter: parent.horizontalCenter
        y: parent.height * 0.24

        Rectangle {
            anchors.fill: parent
            anchors.margins: -18
            radius: width * 0.5
            color: root.accent
            opacity: 0.12
        }

        Rectangle {
            id: coverFrame
            anchors.fill: parent
            radius: 66
            color: "#0B1C10"
            border.width: 1
            border.color: Qt.darker(root.accent, 1.35)
            clip: true

            Image {
                anchors.fill: parent
                source: root.coverUrl
                visible: root.coverUrl.toString().length > 0
                fillMode: Image.PreserveAspectCrop
                asynchronous: true
                cache: true
            }

            Rectangle {
                anchors.fill: parent
                visible: root.coverUrl.toString().length === 0
                gradient: Gradient {
                    GradientStop { position: 0.0; color: "#172A1A" }
                    GradientStop { position: 0.55; color: "#0B1A0E" }
                    GradientStop { position: 1.0; color: "#213D22" }
                }
            }

            Text {
                anchors.centerIn: parent
                text: "P"
                color: root.accent
                opacity: 0.82
                font.pixelSize: coverFrame.width * 0.55
                font.weight: Font.Black
                visible: root.coverUrl.toString().length === 0
            }
        }

        Rectangle {
            anchors.fill: coverFrame
            radius: coverFrame.radius
            color: "transparent"
            border.width: 1
            border.color: Qt.rgba(root.accent.r, root.accent.g, root.accent.b, 0.5)
        }
    }

    Text {
        anchors.bottom: parent.bottom
        anchors.bottomMargin: 10
        anchors.horizontalCenter: parent.horizontalCenter
        text: root.playing ? "HORIZON  /  PLAYING" : "HORIZON  /  STANDBY"
        color: "#849885"
        font.pixelSize: 10
        font.letterSpacing: 2
    }

    Component.onCompleted: {
        glowLayer.requestPaint()
        landscape.requestPaint()
    }
    onAccentChanged: glowLayer.requestPaint()
}
