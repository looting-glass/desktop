import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// The trade site's bulk exchange for a stackable item: the cheapest offers right now, and a link
// to see them all. Hidden while there are none.
Control {
    id: box
    // The window's AppTheme, for the faded colours and the link.
    required property var appTheme
    // `exchange::Exchange`: { url, best, offers: [{ ratio, stock }] }, or null.
    property var exchange: null
    visible: exchange !== null
    leftPadding: 8
    rightPadding: 8
    topPadding: 6
    bottomPadding: 6
    background: Rectangle {
        radius: 6
        color: "transparent"
        border.color: Qt.rgba(box.palette.windowText.r, box.palette.windowText.g, box.palette.windowText.b, 0.25)
    }
    contentItem: ColumnLayout {
        spacing: 2
        RowLayout {
            Label { text: "Bulk exchange"; font.pointSize: TextScale.points(8); font.bold: true; color: box.appTheme.secondaryText; Layout.fillWidth: true }
            LinkButton { appTheme: box.appTheme; label: "Exchange"; url: box.exchange ? box.exchange.url : "" }
        }
        Label {
            text: box.exchange ? box.exchange.best + " each" : ""
            font.pointSize: TextScale.points(12)
            font.bold: true
            elide: Text.ElideRight
            Layout.fillWidth: true
        }
        Repeater {
            model: box.exchange ? box.exchange.offers : []
            RowLayout {
                required property var modelData
                Label { text: modelData.ratio; Layout.fillWidth: true; elide: Text.ElideRight }
                Label { text: "stock " + modelData.stock; color: box.appTheme.faintText }
            }
        }
    }
}
