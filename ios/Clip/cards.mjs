// Only the public drawing caption and name. No journey or encounter fields.
import { readFileSync, writeFileSync } from "node:fs";
import assert from "node:assert/strict";

const gallery = {};
new Function("window", readFileSync("../pieces.js", "utf8"))(gallery);
const faces = readFileSync(process.argv[2] + "/faces.bin");
const cards = gallery.RastreusPieces.slice(0, 64).map(({ id, name, description }) => {
    const hash = [...Buffer.from(id)].reduce((h, b) => Math.imul(h ^ b, 16777619) >>> 0, 2166136261);
    assert(Array.from({ length: faces.readUInt32LE(4) }, (_, i) => faces.readUInt32LE(8 + 4*i)).includes(hash));
    assert(name && description);
    return { name, description, hash };
});
assert.equal(cards.length, 64);
writeFileSync(process.argv[2] + "/cards.json", JSON.stringify(cards));
