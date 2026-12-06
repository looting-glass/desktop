import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import "listingStatus.js" as ListingStatus
import "textScale.js" as TextScale

// The overlay's search filters: the whole-search options, then the filters in groups that fold
// away, and a button that folds the lot. Clicks and typed bounds come out as edit signals, for the
// overlay to apply to the spec (`EditedSpec` in Rust); nothing searches until Search is pressed.
ColumnLayout {
    id: editor
    // The window's AppTheme, for the icon set and the faded colours.
    required property var appTheme
    // The search spec (`trade::Spec` as JSON), set again after every edit.
    required property var spec
    // Off while the spec changes to one with other filter rows, so no binding reads a row the new
    // spec doesn't have.
    required property bool hasSpec
    // The filters are shown; folded with the button below them, kept from one check to the next.
    property bool expanded: true
    readonly property bool hasFilters: hasSpec && spec.filters.length > 0
    // The edits, a filter being its row `index` and a bound "min" or "max".
    signal filterToggled(int index)
    signal boundSet(int index, string bound, real value)
    signal boundCleared(int index, string bound)
    signal baseToggled()
    // Each moves on to the next option: corrupted any, no or yes; sellers any and back.
    signal corruptedSearchClicked()
    signal sellersClicked()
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
        if (!hasSpec) return ""
        const fs = spec.filters.filter(f => filterSection(f.tag) === section)
        return fs.filter(f => f.enabled).length + " of " + fs.length
    }

    // Filters carry no checkbox, so say once what clicking them does.
    Label {
        visible: editor.expanded
        text: "Click a row to include it in the search."
        font.pointSize: TextScale.points(8)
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
                if (!editor.hasSpec) return ""
                if (editor.spec.use_base || !editor.spec.category) return "Base: " + editor.spec.base
                return "Any " + editor.spec.class + " (click for " + editor.spec.base + " only)"
            }
            on: editor.hasSpec && editor.spec.use_base
            onToggled: editor.baseToggled()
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
                readonly property string searched: editor.hasSpec ? editor.spec.search_corrupted : "any"
                on: searched !== "any"
                text: "Corrupted: " + searched
                onToggled: editor.corruptedSearchClicked()
            }
            SearchOption {
                objectName: "sellersOption"
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                cycles: true
                readonly property string status: editor.hasSpec ? editor.spec.status : "any"
                on: status !== "any"
                text: "Sellers: " + ListingStatus.label(status)
                onToggled: editor.sellersClicked()
            }
        }
    }

    // Over the number of filters, not the list: the spec is set again on every edit, and a new
    // list would rebuild every row, losing the focus of a min or max being typed in. The count
    // stays the same, so the rows stay and read their filter afresh.
    Repeater {
        model: editor.hasSpec && editor.expanded ? editor.spec.filters.length : 0
        delegate: ColumnLayout {
            id: group
            required property int index
            readonly property var filter: editor.spec.filters[index]
            readonly property string section: editor.filterSection(filter.tag)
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
                filter: group.filter
                on: group.filter.enabled
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                onToggled: editor.filterToggled(group.index)
                onBoundEdited: (bound, value) => {
                    if (value === null) editor.boundCleared(group.index, bound)
                    else editor.boundSet(group.index, bound, value)
                }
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
