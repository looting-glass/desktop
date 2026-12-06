.pragma library

// Every warning but the one the off-screen platform logs for each window's raise(), which it can't
// do, for failOnWarning.
const unexpected = /^(?!.*This plugin does not support raise\(\)).*/
