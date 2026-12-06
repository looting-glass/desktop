pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

// The overlay's search filters: the whole-search options, then the filters in groups that fold
// away, and a button that folds the lot. Edits go into `editable`, which searches only when asked.
ColumnLayout {
    id: editor
    // The window's AppTheme, for the icon set and the faded colours.
    required property var appTheme
    // The price check's EditableSpec.
    required property EditableSpec editable
    // The filters are shown; folded with the button below them, kept from one check to the next.
    property bool expanded: true
    readonly property var spec: editable.spec
    readonly property bool hasSpec: editable.hasSpec
    readonly property bool hasFilters: hasSpec && spec.filters.length > 0
    // The Corrupted option was clicked while it searched `searched` ("any", "no" or "yes"); the
    // overlay asks Rust for the state after it (`CorruptedSearch`).
    signal corruptedSearchClicked(string searched)
    // Folded with no filters to unfold, nothing would show but the gap around it.
    visible: hasSpec && (expanded || hasFilters)
    spacing: 6

    // Heading for a filter's group in the list: item properties, pseudo totals, then the item's own mods.
    function filterSection(tag) {
        if (tag === "pseudo") return "Totals (pseudo stats)"
        if (tag === "property" || tag === "weapon" || tag === "socket" || tag === "influence") return "Properties"
        return "Mods"
    }

    // Filter groups the user folded away, by heading; kept for the rest of the session.
    property var collapsed: ({})
    function toggleSection(section) {
        const c = Object.assign({}, collapsed)
        c[section] = !c[section]
        collapsed = c
    }
    // "2 of 6" ticked filters in a group, shown next to its heading.
    function sectionCount(section) {
        editable.rev // qmllint disable confusing-expression-statement
        if (!hasSpec) return ""
        const fs = spec.filters.filter(f => filterSection(f.tag) === section)
        return fs.filter(f => f.enabled).length + " of " + fs.length
    }

    // Filters carry no checkbox, so say once what clicking them does.
    Label {
        visible: editor.expanded
        text: "Click a row to include it in the search."
        font.pointSize: 8
        color: editor.appTheme.faintText
        wrapMode: Text.Wrap
        Layout.fillWidth: true
    }
    // On fixed lines rather than flowing: the base option's text changes length when it's
    // clicked, which would move the options after it from line to line.
    ColumnLayout {
        visible: editor.expanded
        spacing: 6
        SearchOption {
            objectName: "baseOption"
            accent: editor.palette.highlight
            bar: editor.appTheme.selectionBar
            faintText: editor.appTheme.faintText
            visible: editor.hasSpec && editor.spec.base != null
            // Off = search the whole item category (default for rares).
            text: {
                editor.editable.rev // qmllint disable confusing-expression-statement
                if (!editor.hasSpec) return ""
                if (editor.spec.use_base || !editor.spec.category) return "Base: " + editor.spec.base
                return "Any " + editor.spec.class + " (click for " + editor.spec.base + " only)"
            }
            on: { editor.editable.rev; return editor.hasSpec && editor.spec.use_base } // qmllint disable confusing-expression-statement
            onToggled: editor.editable.toggleBase()
        }
        Row {
            spacing: 6
            SearchOption {
                objectName: "corruptedOption"
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                cycles: true
                // Any, no or yes: each click moves on to the next.
                readonly property string searched: { editor.editable.rev; return editor.hasSpec ? editor.spec.search_corrupted : "any" } // qmllint disable confusing-expression-statement
                on: searched !== "any"
                text: "Corrupted: " + searched
                onToggled: editor.corruptedSearchClicked(searched)
            }
            SearchOption {
                objectName: "onlineOption"
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                cycles: true
                readonly property bool online: { editor.editable.rev; return editor.hasSpec && editor.spec.online } // qmllint disable confusing-expression-statement
                on: online
                text: "Sellers: " + (online ? "online" : "any")
                onToggled: editor.editable.toggleOnline()
            }
        }
    }

    Repeater {
        model: editor.hasSpec && editor.expanded ? editor.spec.filters : []
        delegate: ColumnLayout {
            id: group
            required property var modelData
            required property int index
            readonly property string section: editor.filterSection(modelData.tag)
            readonly property bool first: index === 0
                || editor.filterSection(editor.spec.filters[index - 1].tag) !== section
            Layout.fillWidth: true
            spacing: 2

            readonly property bool folded: editor.collapsed[section] === true
            // Hide folded rows entirely, so they don't leave layout spacing behind.
            visible: first || !folded

            // Totals and the mods they sum get headings, so they don't blur together.
            SectionHeader {
                visible: group.first
                Layout.fillWidth: true
                Layout.topMargin: group.index === 0 ? 0 : 6
                appTheme: editor.appTheme
                title: group.section
                detail: editor.sectionCount(group.section)
                folded: group.folded
                onToggled: editor.toggleSection(group.section)
            }
            FilterRow {
                visible: !group.folded
                filter: group.modelData
                on: { editor.editable.rev; return editor.spec.filters[group.index].enabled } // qmllint disable confusing-expression-statement
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                onToggled: editor.editable.toggleFilter(group.index)
                onBoundEdited: (bound, value) => editor.editable.setBound(group.index, bound, value)
                Layout.fillWidth: true
            }
        }
    }
    Button {
        objectName: "foldButton"
        visible: editor.hasFilters
        flat: true
        focusPolicy: Qt.NoFocus
        text: editor.expanded ? "Collapse" : "Show filters"
        icon.name: !editor.appTheme.desktopIcons ? "" : editor.expanded ? "arrow-up" : "arrow-down"
        icon.color: editor.appTheme.iconTint
        icon.source: editor.expanded ? "qrc:/lootingglass/icons/arrow-up.svg" : "qrc:/lootingglass/icons/arrow-down.svg"
        Layout.alignment: Qt.AlignHCenter
        onClicked: editor.expanded = !editor.expanded
    }
}
