const { existsSync } = require("node:fs");
const { join } = require("node:path");

exports.shout = (words) => words.toUpperCase() + "!";
exports.installed = () => existsSync(join(__dirname, "installed.txt"));
