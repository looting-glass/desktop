import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "textScale.js" as TextScale

// Settings → About: the version, a newer release with its notes and how to get it, the update
// check, the log for a bug report, and the notice that Looting Glass is fan-made. The update check's setting stays here
// until Settings saves it: load() takes the config, store() writes it.
ColumnLayout {
    id: page
    // In the Settings sidebar.
    readonly property string title: "About"
    readonly property url navIcon: "image://bundled/qml/icons/nav-about.svg"
    // The window's AppTheme, for the faded colours and the icon set.
    required property var appTheme
    property string version
    // A newer release (`update.rs`): its version (empty for none), notes in StyledText and page.
    property string updateVersion
    property string updateNotes
    property string updateUrl
    // How this copy updates (`update.rs`): "install" (by itself), "package" (the package
    // manager) or "manual" (a download from the release page).
    property string updateMode
    // An update or update check is running, and an installed update waits for a restart.
    property bool updateBusy
    property bool updateReady
    // How the last check went, or empty, and when it ran.
    property string updateStatus
    property string lastChecked
    // Where the config file is; empty to leave it out.
    property string configPath
    // The log file's folder as a file:// URL (`log_file.rs`); empty to leave it out.
    property string logFolderUrl
    // How the folder is opened; a test puts its own in place of the file manager.
    property var openUrl: url => Qt.openUrlExternally(url)
    signal installClicked()
    signal restartClicked()
    signal checkClicked()
    spacing: 8

    function load(cfg) { checkUpdates.checked = cfg.updates.check }
    function store(cfg) { cfg.updates.check = checkUpdates.checked }

    Label { text: "Looting Glass"; font.pointSize: TextScale.points(16) }
    Label { text: "Version " + page.version; color: page.appTheme.secondaryText }

    // Update notice: release notes and, where this copy can update itself, Install.
    Frame {
        objectName: "updateNotice"
        visible: page.updateVersion !== ""
        Layout.fillWidth: true
        Layout.fillHeight: true
        ColumnLayout {
            anchors.fill: parent
            spacing: 6
            Label {
                text: "Looting Glass " + page.updateVersion + " is available"
                font.bold: true
            }
            ScrollView {
                Layout.fillWidth: true
                Layout.fillHeight: true
                Layout.minimumHeight: 40
                clip: true
                Label {
                    objectName: "updateNotes"
                    width: parent.width
                    text: page.updateNotes
                    textFormat: Text.StyledText
                    linkColor: palette.link
                    wrapMode: Text.Wrap
                    onLinkActivated: link => Qt.openUrlExternally(link)
                }
            }
            Label {
                objectName: "updateHow"
                visible: page.updateMode !== "install"
                text: page.updateMode === "package"
                    ? "Update it with your package manager."
                    : "Download it from the release page."
                color: page.appTheme.secondaryText
            }
            RowLayout {
                Button {
                    objectName: "installButton"
                    visible: page.updateMode === "install" && !page.updateReady
                    enabled: !page.updateBusy
                    text: "Install update"
                    icon.name: page.appTheme.desktopIcons ? "system-software-update" : ""
                    icon.source: page.appTheme.iconSource("qml/icons/download.svg")
                    highlighted: true
                    onClicked: page.installClicked()
                }
                Button {
                    objectName: "restartButton"
                    visible: page.updateReady
                    text: "Restart now"
                    icon.name: page.appTheme.desktopIcons ? "view-refresh" : ""
                    icon.source: page.appTheme.iconSource("qml/icons/refresh.svg")
                    highlighted: true
                    onClicked: page.restartClicked()
                }
                Button {
                    text: "Release page"
                    icon.name: page.appTheme.desktopIcons ? "internet-services" : ""
                    icon.source: page.appTheme.iconSource("qml/icons/external-link.svg")
                    onClicked: Qt.openUrlExternally(page.updateUrl)
                }
            }
        }
    }

    LgCheckBox {
        id: checkUpdates
        text: "Check for updates automatically"
    }
    RowLayout {
        spacing: 8
        Button {
            objectName: "checkButton"
            text: "Check for updates"
            enabled: !page.updateBusy
            onClicked: page.checkClicked()
        }
        Label {
            text: page.updateStatus !== "" ? page.updateStatus
                : page.lastChecked !== "" ? "Last checked " + page.lastChecked : ""
            color: page.appTheme.secondaryText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
    }
    RowLayout {
        visible: page.logFolderUrl !== ""
        spacing: 8
        Button {
            objectName: "logButton"
            text: "Open log folder"
            icon.name: page.appTheme.desktopIcons ? "folder-open" : ""
            icon.source: page.appTheme.iconSource("qml/icons/folder.svg")
            onClicked: page.openUrl(page.logFolderUrl)
        }
        Label {
            text: "Something went wrong? Attach lootingglass.log to your bug report."
            color: page.appTheme.secondaryText
            wrapMode: Text.Wrap
            Layout.fillWidth: true
        }
    }
    Label {
        text: "Wayland-native price checker for Path of Exile 1 and 2."
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    Label {
        text: "Looting Glass is a fan-made tool, not affiliated with or endorsed by Grinding Gear Games. Licensed under GPL-3.0-or-later."
        color: page.appTheme.secondaryText
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    Label {
        visible: page.configPath !== ""
        text: "Config file: " + page.configPath
        color: page.appTheme.secondaryText
        wrapMode: Text.WrapAnywhere
        Layout.fillWidth: true
    }
    Item { Layout.fillHeight: true }
}
