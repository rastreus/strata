// One surveyed map and the first set of actors, through the end of the
// opening scene. No raster from the reference image enters the frame.
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const dir = process.env.ART;
const first = JSON.parse(readFileSync(join(dir, "scenes.json"))).scenes[0];
if (first.map !== "doorstep") throw Error(first.map);
const bytes = readFileSync(join(dir, "scenes.bin")).subarray(0, first.scene + 72);
bytes.fill(0, first.want, first.want + 52 * 240);
writeFileSync(join(dir, "opening.bin"), bytes);
writeFileSync(join(dir, "opening.rs"), String(first.scene));
