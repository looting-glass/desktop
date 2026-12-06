.pragma library

// Every warning but those the test setup causes, for failOnWarning: the bundled icons load only from
// the app's resources, and the off-screen platform can't raise a window.
const unexpected = /^(?!.*(Cannot open: qrc:\/lootingglass\/icons|This plugin does not support raise\(\))).*/
