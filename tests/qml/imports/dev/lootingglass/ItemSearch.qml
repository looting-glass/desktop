import QtQuick

// Stands in for the Rust ItemSearch model (src/item_search_model.rs) in the QML tests: search()
// fills it the way the model's reset does (clear, then append), from the Market stand-in's items,
// with its roles: itemId, name, icon, price and change.
ListModel {
    // Every item whose name has `query` in it; the real search ranks by how well names fit.
    function search(query) {
        const q = query.toLowerCase()
        clear()
        for (const i of Market.items.filter(i => i.name.toLowerCase().includes(q)))
            append({ itemId: i.id, name: i.name, icon: i.icon, price: i.price, change: i.change })
    }
}
