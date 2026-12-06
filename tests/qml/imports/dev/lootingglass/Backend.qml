pragma Singleton
import QtQuick

// Stands in for the Rust Backend (src/bridge.rs) in the QML tests, so components that read it can
// load without the app. It has only what those components read; a test sets what it needs.
QtObject {
    property bool breezeStyle: false
    property bool measuring: false
    property string gameLabel: "PoE 1 · Standard"
    property string demoText: ""
    // AppTheme's colours (`theme::Looks` as JSON), the same in light and dark, with no palette to
    // set.
    property string themeLooks: {
        const look = { secondaryText: 0.7, faintText: 0.5, danger: "red", caution: "orange", positive: "green" }
        return JSON.stringify({ light: look, dark: look })
    }
    // The manual check's answer: why the text can't be checked, or empty when it went out.
    property string checkError: ""
    // The texts the manual check sent, and the windows opened.
    property var checkedTexts: []
    property int settingsOpened: 0
    // The overlay's monitor, and the places and saves its drags asked for.
    property string overlayScreen: ""
    property var placed: []
    property int overlaySaves: 0

    function checkText(text) {
        checkedTexts = checkedTexts.concat([text])
        return checkError
    }
    function openSettingsWindow() { settingsOpened++ }
    function placeOverlay(corner, monitorSize) { placed = placed.concat([corner]) }
    function saveOverlay() { overlaySaves++ }
    function measureMark(mark) {}
}
