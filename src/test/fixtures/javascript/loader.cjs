// CommonJS. A limitation: `require` is a call, so it adds nothing to import breadth.
const fs = require("fs");
const path = require("path");

// cyclomatic complexity: clean.
function load(name) {
    return fs.readFileSync(path.join(__dirname, name), "utf8");
}

module.exports = { load };
