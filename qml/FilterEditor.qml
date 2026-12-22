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
    // The search spec's single values (`SpecValues` in Rust, as JSON), set again after every edit.
    required property var spec
    // Off while there's no spec, so no binding reads into a null one.
    required property bool hasSpec
    // The spec's filters, a list model with the roles label, tag, tooltip, enabled, hasMin, hasMax,
    // min and max (the fields' text), tier (0 for none), section, firstInSection and sectionDetail
    // (the section's "2 of 6" on the row that opens it), and `tags`, the tags its rows show:
    // `SearchFilters` (src/search_filters.rs) in the overlay.
    required property var filters
    // The filters are shown; folded with the button below them, kept from one check to the next.
    property bool expanded: true
    readonly property bool hasFilters: hasSpec && filters.count > 0
    // The edits, a filter being its row `index` and a bound "min" or "max".
    signal filterToggled(int index)
    signal boundSet(int index, string bound, real value)
    signal boundCleared(int index, string bound)
    signal baseToggled()
    // Each moves on to the next option: corrupted any, no or yes; unidentified no, yes or any;
    // sellers any and back.
    signal corruptedSearchClicked()
    signal unidentifiedSearchClicked()
    signal sellersClicked()
    // A rarity picked from the list, by its name (`RaritySearch` in Rust).
    signal rarityChosen(string rarity)
    // Folded with no filters to unfold, nothing would show but the gap around it.
    visible: hasSpec && (expanded || hasFilters)
    spacing: 6

    // Filter groups the user folded away, by heading; kept for the rest of the session.
    property var collapsed: ({})
    function toggleSection(section) {
        const c = Object.assign({}, collapsed)
        c[section] = !c[section]
        collapsed = c
    }

    // The rows' tag column, as wide as the widest tag they show (in bold, as a top tier is), or
    // none when they show none.
    readonly property real tagPointSize: TextScale.points(8)
    FontMetrics {
        id: tagMetrics
        font.pointSize: editor.tagPointSize
        font.bold: true
    }
    readonly property real tagWidth: Math.ceil(Math.max(0, ...Array.from(filters.tags, tag => tagMetrics.advanceWidth(tag))))

    // The base option on its own line rather than flowing with the rest: its text changes length
    // when it's clicked, which would move the options after it from line to line. Those two wrap
    // where a narrow card or a wide font leaves no room for both, so what they search for shows.
    ColumnLayout {
        visible: editor.expanded
        spacing: 6
        SearchOption {
            objectName: "baseOption"
            Layout.fillWidth: true
            Layout.maximumWidth: Math.ceil(implicitWidth)
            accent: editor.palette.highlight
            bar: editor.appTheme.selectionBar
            faintText: editor.appTheme.faintText
            visible: editor.hasSpec && editor.spec.base != null
            // Off = search the whole item category (default for rares).
            readonly property bool anyOfClass: editor.hasSpec && !editor.spec.use_base && !!editor.spec.category
            text: !editor.hasSpec ? "" : anyOfClass ? "Any " + editor.spec.class : "Base: " + editor.spec.base
            on: editor.hasSpec && editor.spec.use_base
            onToggled: editor.baseToggled()
            // An item with no category to widen to has only its base.
            ToolTip.visible: hovered && editor.hasSpec && !!editor.spec.category
            ToolTip.delay: 500
            ToolTip.text: !editor.hasSpec ? "" : anyOfClass ? "Click for " + editor.spec.base + " only"
                                                            : "Click for any " + editor.spec.class
        }
        Flow {
            id: optionFlow
            Layout.fillWidth: true
            spacing: 6
            SearchOption {
                objectName: "corruptedOption"
                width: Math.min(implicitWidth, optionFlow.width)
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                mark: SearchOption.Mark.Cycle
                // Any, no or yes: each click moves on to the next.
                readonly property string searched: editor.hasSpec ? editor.spec.search_corrupted : "any"
                on: searched !== "any"
                text: "Corrupted: " + searched
                onToggled: editor.corruptedSearchClicked()
            }
            SearchOption {
                objectName: "unidentifiedOption"
                width: Math.min(implicitWidth, optionFlow.width)
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                mark: SearchOption.Mark.Cycle
                // Currency, gems and divination cards are never unidentified.
                visible: editor.hasSpec && editor.spec.search_unidentified != null
                // No, yes or any: each click moves on to the next.
                readonly property string searched: visible ? editor.spec.search_unidentified : "any"
                on: searched !== "any"
                text: "Unidentified: " + searched
                onToggled: editor.unidentifiedSearchClicked()
            }
            SearchChoice {
                objectName: "rarityOption"
                width: Math.min(implicitWidth, optionFlow.width)
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                // Currency, gems and divination cards have no rarity of their own.
                visible: editor.hasSpec && editor.spec.search_rarity != null
                title: "Rarity"
                // `RaritySearch`'s names, in its order.
                choices: ["any", "non-unique", "normal", "magic", "rare", "unique"]
                current: visible ? editor.spec.search_rarity : "any"
                onChosen: name => editor.rarityChosen(name)
            }
            SearchOption {
                objectName: "sellersOption"
                width: Math.min(implicitWidth, optionFlow.width)
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                mark: SearchOption.Mark.Cycle
                readonly property string status: editor.hasSpec ? editor.spec.status : "any"
                on: status !== "any"
                text: "Sellers: " + ListingStatus.label(status)
                onToggled: editor.sellersClicked()
            }
        }
    }

    // An edit changes its rows in place, so the rows keep their delegates, and the focus of a min
    // or max being typed in.
    Repeater {
        model: editor.expanded ? editor.filters : null
        delegate: ColumnLayout {
            id: group
            required property int index
            // The row's roles, read through `model`: `id` and `enabled` can't be properties of
            // their own here.
            required property var model
            readonly property bool folded: editor.collapsed[model.section] === true
            Layout.fillWidth: true
            spacing: 2
            // Hide folded rows entirely, so they don't leave layout spacing behind.
            visible: model.firstInSection || !folded

            // Totals and the mods they sum get headings, so they don't blur together.
            SectionHeader {
                visible: group.model.firstInSection
                Layout.fillWidth: true
                Layout.topMargin: group.index === 0 ? 0 : 6
                appTheme: editor.appTheme
                title: group.model.section
                detail: group.model.sectionDetail
                folded: group.folded
                onToggled: editor.toggleSection(group.model.section)
            }
            FilterRow {
                visible: !group.folded
                filter: group.model
                on: group.model.enabled
                accent: editor.palette.highlight
                bar: editor.appTheme.selectionBar
                faintText: editor.appTheme.faintText
                tagWidth: editor.tagWidth
                tagPointSize: editor.tagPointSize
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
        icon.source: editor.appTheme.iconSource(editor.expanded ? "qml/icons/arrow-up.svg"
                                                                : "qml/icons/arrow-down.svg")
        Layout.alignment: Qt.AlignHCenter
        onClicked: editor.expanded = !editor.expanded
    }
}
