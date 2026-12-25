// Writes play_tests.blood: what web/strata-score.js plays in ten places, for score.blood to be held to.
//   node blood/play/score.mjs [--check]
import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";

const S = createRequire(import.meta.url)("../../web/strata-score.js");
const FILE = new URL("play_tests.blood", import.meta.url);
const base = { mode: "overworld", map: { id: "doorstep", interior: false }, chimes: [], beats_visited: 0, party: [], flags: [], battle: null, dialogue: null };
const C = n => "Chime of "+n;
const cases = [
 ["the shore",base,false,[0,1,2,3,4]],
 ["the Grown Country, one awake",{...base,map:{id:"grown"},chimes:[C("Growth")],beats_visited:5,party:[{distinctive:"Silentium"}]},false,[0,1,2]],
 ["a room, all four awake",{...base,map:{id:"cottage",interior:true},chimes:["Deep","Stone","Growth","Sky"].map(C),beats_visited:11,flags:["mola_awake"],party:[{distinctive:"Sonus"}]},false,[0,1,2,4,5]],
 ["asked to be still",{...base,map:{id:"stone"},chimes:[C("Deep"),C("Stone")],beats_visited:7},true,[0,1,2]],
 ["the title",{...base,mode:"title"},false,[0,1,2]],
 ...["Sonus","Somnus","Gravitas","Silentium","Vigilia"].map((d,i)=>["a battle with "+d,{...base,battle:{outcome:"ongoing",distinctive:d,trust:i%2*100,trust_needed:100}},false,[0,1]]),
];
const V = { chime: 0, lull: 2, stone: 3, damped: 4, glass: 5, breath: 6 };
const f = x => (+x).toFixed(5);
let out = `// Written by score.mjs. What strata-score.js plays in the same place, by \`Score.phrase\`. The dice, the pauses and every
// note have to be the web's.
namespace play

@derive(Copy)
struct Said { at: f32, tone: u32, hz: f32, gain: f32, ring: f32 }

priv fn number(t: Tone) -> u32 { match t { .Chime => 0, .Asleep => 1, .Lull => 2, .Stone => 3, .Damped => 4, .Glass => 5, .Breath => 6 } }

priv fn near(a: f32, b: f32) -> bool { std.num.max(a - b, b - a) <= 0.0002 * std.num.max(std.num.max(a, b), 1.0) }

priv fn holds(m: Mood, n: u32, rest: f32, said: [Said]) -> bool {
    let notes: Vec<Note> = []
    if !near(phrase(m, n, 42, mut notes), rest) || notes.len() != said.len() { return false }
    for i in 0..said.len() {
        let a = notes[i]
        let b = said[i]
        if number(a.tone) != b.tone || !near(a.at, b.at) || !near(a.hz, b.hz) || !near(a.gain, b.gain) || !near(a.ring, b.ring) { return false }
    }
    true
}

priv fn mood(chimes: [str], beats: u32) -> Mood { Mood { tuning: tuning(chimes, beats, false), beats: beats } }
`;
for (const [name, view, still, ns] of cases) {
  const s = S.score(view,still);
  out += `\ntest "${name}" {\n    let m = mood([${view.chimes.map(c=>`"${c}"`).join(", ")}], ${view.beats_visited})\n    m.map = "${view.map.id}"\n`;
  if (view.map.interior) out+="    m.interior = true\n";
  if (s.scene!=="world") out+=`    m.scene = .${s.scene==="title"?"Title":"Battle"}\n`;
  if (view.party[0]) out+=`    m.lead = "${view.party[0].distinctive}"\n`;
  if (s.foe) out+=`    m.foe = "${s.foe}"\n`;
  if (s.won) out+="    m.won = true\n"; if(s.mola) out+="    m.mola = true\n"; if(still) out+="    m.still = true\n";
  for (const n of ns) {
    const p = S.phrase(s, n, 42);
    out += `    assert(holds(m, ${n}, ${f(p.rest)}, [${p.notes.length?"\n":""}${p.notes.map(x=>`        Said { at: ${f(x.at)}, tone: ${x.voice==="chime"&&x.asleep?1:V[x.voice]}, hz: ${f(x.hz??x.from)}, gain: ${f(x.gain)}, ring: ${f(x.ring??x.dur)} },\n`).join("")}${p.notes.length?"    ":""}]))\n`;
  }
  out += "}\n";
}
if (process.argv[2] === "--check") {
  assert.equal(readFileSync(FILE, "utf8"), out, "play_tests.blood is not what the web's score plays now");
} else {
  writeFileSync(FILE, out);
}
