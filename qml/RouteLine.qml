pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls

// A trade route in the currency window, as icons and amounts:
// "[icon] 300 Exalted Orb → [icon] 16.7 Chaos Orb → …".
Flow {
    id: line
    // The route's points (`RoutePoint`: icon, text).
    property var points: []
    // The answer, in bold, rather than a route it's compared with.
    property bool strong: false
    required property color arrowColor
    spacing: 6
    Repeater {
        model: line.points
        delegate: Row {
            id: point
            required property var modelData
            required property int index
            spacing: 6
            Label { visible: point.index > 0; text: "→"; color: line.arrowColor; anchors.verticalCenter: parent.verticalCenter }
            ItemIcon { source: point.modelData.icon; visible: status === Image.Ready; anchors.verticalCenter: parent.verticalCenter }
            Label { text: point.modelData.text; font.bold: line.strong; anchors.verticalCenter: parent.verticalCenter }
        }
    }
}
