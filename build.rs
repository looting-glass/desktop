use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let builder = CxxQtBuilder::new_qml_module(QmlModule::new("dev.lootingglass").qml_files([
        "qml/Main.qml",
        "qml/OverlayDrag.qml",
        "qml/OverlayHeader.qml",
        "qml/MoveHandle.qml",
        "qml/ResizeEdge.qml",
        "qml/Chip.qml",
        "qml/NinjaPrice.qml",
        "qml/BulkExchange.qml",
        "qml/MapCheckView.qml",
        "qml/SearchOption.qml",
        "qml/SearchChoice.qml",
        "qml/StateOption.qml",
        "qml/FilterEditor.qml",
        "qml/ResultActions.qml",
        "qml/ListingsTable.qml",
        "qml/ItemPane.qml",
        "qml/LinkedSockets.qml",
        "qml/AugmentSockets.qml",
        "qml/OverlayFooter.qml",
        "qml/AppWindow.qml",
        "qml/Settings.qml",
        "qml/GamePage.qml",
        "qml/TradePage.qml",
        "qml/ShortcutsPage.qml",
        "qml/ShortcutEdits.qml",
        "qml/BoundKeys.qml",
        "qml/MapsPage.qml",
        "qml/AboutPage.qml",
        "qml/ManualCheck.qml",
        "qml/CurrencyWindow.qml",
        "qml/RouteLine.qml",
        "qml/ItemPicker.qml",
        "qml/ItemIcon.qml",
        "qml/LazyWindow.qml",
        "qml/FirstFrameMark.qml",
        "qml/OverlayFrameMarks.qml",
        "qml/DevRun.qml",
        "qml/Snapshotter.qml",
        "qml/FormPage.qml",
        "qml/FormLabel.qml",
        "qml/AccentTint.qml",
        "qml/ToggleRow.qml",
        "qml/json.js",
        "qml/textScale.js",
        "qml/listingStatus.js",
        "qml/colors.js",
        "qml/FilterRow.qml",
        "qml/LgCheckBox.qml",
        "qml/AppTheme.qml",
        "qml/AppearancePage.qml",
        "qml/SectionHeader.qml",
        "qml/Tag.qml",
        "qml/KeyButton.qml",
        "qml/ShortcutKeys.qml",
        "qml/ShortcutFileBox.qml",
        "qml/ResultButton.qml",
        "qml/LinkButton.qml",
        "qml/CopyButton.qml",
        "qml/Clipboard.qml",
        "qml/ThemePreview.qml",
        "qml/ThemeTile.qml",
        "qml/ColorField.qml",
    ]))
    .files([
        "src/bridge.rs",
        "src/market_bridge.rs",
        "src/list_model.rs",
        "src/listings_model.rs",
        "src/pane_mods_model.rs",
        "src/search_filters.rs",
        "src/shortcut_rows_model.rs",
        "src/chat_commands_model.rs",
        "src/pinned_trades_model.rs",
        "src/checked_route_model.rs",
        "src/item_search_model.rs",
        "src/tray_clicks_model.rs",
    ])
    // Bundled icons: the app icon plus fallbacks for theme icons missing outside KDE. In the
    // module's resources at their paths here, so QML names them by the same path
    // ("image://bundled/qml/icons/close.svg", cpp/bundled_svgs.h) and the Qt Quick tests read the
    // same files from the checkout.
    .qrc_resources([
        "qml/icons/add.svg",
        "qml/icons/arrow-down.svg",
        "qml/icons/arrow-up.svg",
        "qml/icons/check.svg",
        "qml/icons/chevron-down.svg",
        "qml/icons/chevron-left.svg",
        "qml/icons/chevron-right.svg",
        "qml/icons/clear.svg",
        "qml/icons/close.svg",
        "qml/icons/delete.svg",
        "qml/icons/download.svg",
        "qml/icons/drag-handle.svg",
        "qml/icons/edit.svg",
        "qml/icons/external-link.svg",
        "qml/icons/folder.svg",
        "qml/icons/keyboard.svg",
        "qml/icons/nav-about.svg",
        "qml/icons/nav-appearance.svg",
        "qml/icons/nav-game.svg",
        "qml/icons/nav-maps.svg",
        "qml/icons/nav-shortcuts.svg",
        "qml/icons/nav-trade.svg",
        "qml/icons/paste.svg",
        "qml/icons/pin.svg",
        "qml/icons/refresh.svg",
        "qml/icons/save.svg",
        "qml/icons/settings.svg",
        "qml/icons/warning.svg",
        "data/icons/dev.lootingglass.LootingGlass.svg",
    ])
    .qt_module("Quick")
    .qt_module("QuickControls2")
    .qt_module("Network")
    .qt_module("Widgets");
    // Target OS, not host OS (build scripts run on the host).
    let linux = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux");
    // SAFETY: only adds our C++ sources (the bootstrap, the overlay window and the image providers)
    // and platform defines (plus the LayerShellQt include path on Linux).
    let builder = unsafe {
        builder.cc_builder(|cc| {
            cc.files([
                "cpp/main.cpp",
                "cpp/bundled_svgs.cpp",
                "cpp/item_icons.cpp",
                "cpp/overlay.cpp",
                "cpp/overlay_properties.cpp",
                "cpp/tool_window_overlay.cpp",
            ]);
            if linux {
                cc.file("cpp/layer_shell_overlay.cpp");
                cc.include("/usr/include").define("LOOTINGGLASS_LAYER_SHELL", None);
            } else {
                // MSVC reads sources as the ANSI code page unless told otherwise (… in strings).
                cc.define("LOOTINGGLASS_QT_TRAY", None).flag_if_supported("/utf-8");
            }
        })
    };
    builder.build();
    if linux {
        println!("cargo:rustc-link-lib=LayerShellQtInterface");
    }
    println!("cargo:rerun-if-changed=cpp");
    println!("cargo:rerun-if-changed=qml/icons");
}
