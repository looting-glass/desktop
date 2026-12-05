import QtQuick
import QtTest
import "../../qml"

// Settings → Trade: loads and stores its part of the config.
Item {
    width: 600
    height: 300

    TradePage { id: page; anchors.fill: parent }

    TestCase {
        name: "TradePage"
        when: windowShown

        function test_what_is_loaded_is_stored_back() {
            const saved = { trade: { status: "securable", stat_tolerance: 15, min_from_tier: true, max_results: 8 }, contact: "Ann" }
            page.load(saved)
            const cfg = { trade: {}, contact: "" }
            page.store(cfg)
            compare(cfg, saved)
        }

        function test_an_unknown_status_is_online() {
            page.load({ trade: { status: "nonsense", stat_tolerance: 10, min_from_tier: false, max_results: 10 }, contact: "" })
            const cfg = { trade: {}, contact: "" }
            page.store(cfg)
            compare(cfg.trade.status, "online")
        }
    }
}
