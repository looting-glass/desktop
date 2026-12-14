.pragma library

// Every warning but the ones the off-screen platform logs for what it can't do, for failOnWarning:
// each window's raise(), and passing a window's minimum size on (propagateSizeHints), which a new
// text size changes.
const unexpected = /^(?!.*This plugin does not support (raise|propagateSizeHints)\(\)).*/
