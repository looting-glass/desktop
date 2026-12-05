import QtQuick
import QtTest
import "../../qml/json.js" as Json

// Reading the JSON the Rust side sends: nothing yet and unreadable text both give the fallback,
// and only unreadable text is logged.
TestCase {
    name: "Json"

    function test_valid_json_is_read() {
        compare(Json.parse('{"rows":[1,2]}', null, "test"), { rows: [1, 2] })
        compare(Json.parse("[]", null, "test"), [])
        compare(Json.parse("false", true, "test"), false, "a falsy value isn't the fallback")
    }

    function test_nothing_yet_is_the_fallback_quietly() {
        compare(Json.parse("", [], "test"), [])
        compare(Json.parse(undefined, null, "test"), null)
    }

    function test_unreadable_text_is_logged_and_falls_back() {
        ignoreWarning(/listings: unreadable JSON .*: \{"rows":/)
        compare(Json.parse('{"rows":', [], "listings"), [])
    }
}
