// Only trusted, build-time tables reach the renderer's raw offsets.
// Reserve mutable space for one eye, busy tiles and the live cast.
import { writeFileSync } from "node:fs";
import { join } from "node:path";
import assert from "node:assert/strict";

export function pack({ out, now, own, stage, stand, figureAt, drawnOf, Country, put, parts, record }) {
  assert.equal(now.map.id, "doorstep");
  const { met, extras, barred } = stage(now);
  assert.equal(barred.length, 0);
  const fixed = extras.filter(s => s.name || s.span);
  const props = fixed.map(s => stand(s, own.used));
  const world = put(own.fields());
  const busy = put(Buffer.alloc(Math.ceil(own.world.cols * own.world.rows / 8)));
  const actors = met.map(e => {
    const on = Country.perch(now.map, e.x, e.y);
    const shadow = put(stand({ x: on.x, y: on.y, size: 1, shade: 0.17 }, own.used));
    const views = Array.from({ length: 48 }, (_, side) => {
      const key = e.slug + ":" + side;
      const [n, ink, all] = figureAt(key);
      return record([["f", on.x], ["f", on.y], ["f", on.up], ["f", drawnOf(key).bare],
        ["u", n], ["u", ink], ["u", all]]);
    });
    return '(' + JSON.stringify(e.slug) + ', ' + shadow + ', ' + put(Buffer.concat(views)) + ')';
  });
  const stands = put(Buffer.concat([...props, Buffer.alloc(56 * actors.length)]));
  const figures = put(Buffer.alloc(28 * actors.length));
  const scene = put(Uint32Array.from([world, 0,0,0,0,0,0,0,0,0, stands, props.length,
    figures, 0, busy, 0, 0, own.barredSkin]));
  writeFileSync(join(out, "opening.bin"), Buffer.concat(parts));
  writeFileSync(join(out, "opening.rs"), `
const SCENE: usize = ${scene / 4};
const FIXED: usize = ${props.length};
const ACTORS: &[(&str, usize, usize)] = &[${actors.join(", ")}];
`);
}
