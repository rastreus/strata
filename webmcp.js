/* WebMCP tools loaded by theme.js in browsers with document.modelContext:

     the game      strata_state, strata_choose, strata_new_game, strata_save
     bestiary/     get_bestiary_piece
     country/      none

   The game tools go through window.StrataGame (strata-app.js), whose choices are
   the very ones the buttons draw. A tool never throws: agents would see only
   "UnknownError". It answers with a line that begins "Error:" and says what to do.
   Tested by tests/webmcp.test.js; described in llms.txt and llms-full.txt. */
(function () {
  var context = document.modelContext;
  var root = new URL('.', document.currentScript.src);

  // The directory of the project this page is in: '' is the game's
  function section() {
    return new URL(location.href).pathname.slice(root.pathname.length).replace(/(^|\/)index(\.html)?$/, '$1').replace(/\/$/, '');
  }

  function names(list, key) {
    return list.map(function (item) { return item[key]; }).join(', ');
  }

  function fail(message) {
    return 'Error: ' + message;
  }

  function isWhole(value, least, most) {
    return Number.isInteger(value) && value >= least && value <= most;
  }

  var NOTHING = { type: 'object', properties: {} };

  var bestiaryTools = [
    {
      name: 'get_bestiary_piece',
      description: 'Tells what is known of a Bestiary piece by its number: name, description, its part in Strata, address, and artwork file. Without a number, lists all the pieces with theirs. Strata’s creatures are 1 to 64; the rest are only in the Bestiary.',
      inputSchema: {
        type: 'object',
        properties: {
          number: { type: 'integer', minimum: 1, maximum: 80, description: 'The piece’s number, in Bestiary order. Leave out to list them all.' }
        }
      },
      annotations: { readOnlyHint: true },
      run: function (input) {
        var pieces = window.RastreusPieces; // pieces.js: what the page itself shows
        if (!pieces) return fail('the Bestiary is not ready. Call again in a moment.');
        if (input.number === undefined) {
          return pieces.map(function (piece, i) { return i + 1 + ' ' + piece.name; }).join('; ');
        }
        if (!isWhole(input.number, 1, pieces.length)) {
          return fail('number must be a whole number from 1 to ' + pieces.length + '.');
        }
        var piece = pieces[input.number - 1];
        return {
          number: input.number,
          name: piece.name,
          description: piece.description,
          layer: piece.layer,
          temperament: piece.temperament,
          distinctive: piece.distinctive,
          skill: piece.skill + ', ' + piece.effect,
          base: { hp: piece.hp, attack: piece.attack, defence: piece.defence },
          url: new URL('bestiary/#' + piece.id, root).href,
          art: new URL(piece.art, root).href
        };
      }
    }
  ];

  // What each letter of the map is. A step onto wall, water, or a tree is refused;
  // the capitals from bramble to locked need something the player must find first.
  var TILES = {
    '#': 'wall', '.': 'ground', ',': 'path', '"': 'wild growth, where creatures appear', '~': 'water',
    '=': 'bridge', '_': 'floor', '+': 'rug', B: 'bramble', R: 'cracked rock', D: 'dark mist', V: 'gap in the sky',
    L: 'locked door', H: 'shrine, which heals', Z: 'bed', T: 'tree', d: 'door'
  };
  var MAX_STEPS = 20;

  function away(dx, dy) {
    var parts = [];
    if (dx) parts.push(Math.abs(dx) + (dx > 0 ? ' right' : ' left'));
    if (dy) parts.push(Math.abs(dy) + (dy > 0 ? ' down' : ' up'));
    return parts.join(', ') || 'here';
  }

  // The part of the map in the picture, and no more than the player sees there.
  function surroundings(view, cam) {
    var rows = [];
    for (var y = 0; y < cam.rows; y++) {
      rows.push((view.map.tiles[cam.y + y] || '').slice(cam.x, cam.x + cam.cols).split(''));
    }
    var legend = { '@': 'you' };
    rows.forEach(function (row) {
      row.forEach(function (tile) { legend[tile] = TILES[tile] || 'wall'; });
    });
    if (view.map.interior && legend.T) legend.T = 'shelf or pillar';

    var near = [];
    view.map.entities.forEach(function (e) {
      var x = e.x - cam.x;
      var y = e.y - cam.y;
      if (!(e.active || e.asks) || !rows[y] || !rows[y][x]) return;
      var thing = { where: away(e.x - view.player_x, e.y - view.player_y) };
      if (e.kind === 'npc') {
        thing.what = e.name;
        if (e.beckons) thing.beckons = true;
      } else if (e.kind === 'chest') thing.what = 'cache';
      else if (e.kind === 'prop') thing.what = e.name.toLowerCase();
      else if (e.kind === 'mark') thing.what = 'stack of stones: stand on it and interact';
      else if (e.kind === 'trace') thing.what = e.name.toLowerCase() + ': face it and interact';
      else if (e.asks) thing.what = 'barred way, marked ' + e.asks;
      else return; // an open way out looks like the tile it is on
      near.push(thing);
    });
    rows[view.player_y - cam.y][view.player_x - cam.x] = '@';
    return {
      position: [view.player_x, view.player_y],
      facing: view.facing,
      rows: rows.map(function (row) { return row.join(''); }),
      legend: legend,
      near: near
    };
  }

  function bestiary(view) {
    var met = view.bestiary.filter(function (b) { return b.seen; });
    return {
      page: 'bestiary',
      befriended: names(met.filter(function (b) { return b.befriended; }), 'name'),
      onlySeen: names(met.filter(function (b) { return !b.befriended; }), 'name')
    };
  }

  // Who waits in the Sanctuary is in the choices already, as whom to swap in.
  function menuPage(view) {
    if (view.menu_tab === 0) return { page: 'party', inSanctuary: view.sanctuary.length };
    if (view.menu_tab === 1) {
      return {
        page: 'bag',
        items: view.items.filter(function (it) { return it.qty; }).map(function (it) { return it.qty + ' ' + it.name + ': ' + it.desc; }),
        keyItems: view.key_items.map(function (k) { return k.name + ': ' + k.desc; }),
        abilities: view.abilities
      };
    }
    if (view.menu_tab === 2) return bestiary(view);
    if (view.menu_tab === 4) return { page: 'settings' };
    return {
      page: 'journal',
      when: view.when || undefined,
      roundel: view.flags.indexOf('called_to_adventure') >= 0 ? view.hum : undefined,
      decided: view.decisions.slice(-8).map(function (d) { return d.place + ': ' + d.choice + (d.unpicked ? ' (unpicked)' : ''); })
    };
  }

  function describe(game) {
    var view = game.view();
    var state = { scene: game.screen() };
    if (view.mode === 'title') {
      state.text = 'The title screen. strata_new_game starts a journey.';
    } else {
      Object.assign(state, {
        place: view.map.region + ', ' + view.map.name,
        act: view.act,
        // How long the journey is stays unsaid until its last act
        beat: view.current_beat_index + (view.act.indexOf('III') === 0 ? '/' + view.beats.length : '') + ' ' + view.current_beat_label,
        seed: view.seed,
        turn: view.turn,
        when: view.when || undefined,
        you: { hp: view.hp + '/' + view.max_hp, sp: view.sp + '/' + view.max_sp, level: view.level },
        party: view.party.map(function (c) {
          return {
            name: c.name, distinctive: c.distinctive, level: c.level,
            hp: c.hp + '/' + c.max_hp, attack: c.attack, defence: c.defence,
            lessons: c.lessons + '/' + c.lessons_max, roads: c.roads, mood: c.mood, skill: c.skill_name
          };
        })
      });
      if (view.threads && view.threads.length) state.threads = view.threads.slice(-5);
      if (view.toast) state.text = view.toast;
    }
    if (view.battle && (view.mode === 'battle' || view.mode === 'dialogue')) {
      var b = view.battle;
      state.battle = {
        enemy: b.enemy_name, level: b.enemy_level, hp: b.enemy_hp + '/' + b.enemy_max_hp,
        temperament: b.temperament, distinctive: b.distinctive,
        strikes: b.strikes, struck: b.struck,
        trust: b.trust + '/' + b.trust_needed, outcome: b.outcome
      };
      if (b.preferred_acts.length) state.battle.likes = b.preferred_acts;
      state.text = b.log.join(' ');
    }
    if (view.mode === 'overworld') state.map = surroundings(view, game.camera());
    if (view.mode === 'dialogue' && view.dialogue) state.text = view.dialogue.speaker + ': ' + view.dialogue.text;
    if (state.scene === 'bestiary') state.menu = bestiary(view); // open over any scene
    else if (view.mode === 'menu') state.menu = menuPage(view);
    if (view.mode === 'victory') state.text = view.ending ? view.ending.title + '. ' + view.ending.lines.join(' ') : 'The strata are awake.';
    // As { id: label }: the shortest form, and it is sent with every answer.
    state.choices = {};
    game.choices().forEach(function (c) { state.choices[c.id] = c.label; });
    return state;
  }

  // Every game tool waits for the game, so all of them can register at once.
  function play(run) {
    return async function (input) {
      if (!window.StrataReady) return fail('Strata has not started. Call again in a moment.');
      var game = await window.StrataReady;
      if (!game) return fail('Strata could not load. Reloading the page may help.');
      return run(game, input);
    };
  }

  // A walk is that many single steps. It ends early when there is something to
  // notice: a new scene or place, a message, or a way that is blocked.
  function walk(game, id, steps) {
    for (var taken = 0; taken < steps; taken++) {
      var before = game.view();
      game.choose(id);
      var now = game.view();
      if (now.mode !== before.mode || now.map.id !== before.map.id || now.toast) break;
      if (now.player_x === before.player_x && now.player_y === before.player_y) break;
    }
  }

  var strata = [
    {
      name: 'strata_state',
      description: 'Reads the game as it stands: scene, place, health, party, what is being said, the map around the player, and the choices open now, as the id strata_choose takes and its label.',
      inputSchema: NOTHING,
      annotations: { readOnlyHint: true },
      run: play(describe)
    },
    {
      name: 'strata_choose',
      description: 'Takes one of the choices open now, as if its button were pressed, and returns the state that follows. Walk with move-up, move-down, move-left, and move-right, which are north, south, west, and east on the map, whichever way the picture faces; walk into a creature or cache to meet or open it.',
      inputSchema: {
        type: 'object',
        properties: {
          id: { type: 'string', description: 'The id of a choice from the latest state.' },
          steps: { type: 'integer', minimum: 1, maximum: MAX_STEPS, description: 'For the move choices: how far to walk. The walk stops early if something happens. Default 1.' }
        },
        required: ['id']
      },
      run: play(function (game, input) {
        var open = game.choices();
        var steps = input.steps === undefined ? 1 : input.steps;
        if (!open.some(function (c) { return c.id === input.id; })) {
          return fail('that choice is not open now. ' + (open.length ? 'Open: ' + names(open, 'id') + '.' : 'strata_new_game starts a journey.'));
        }
        if (!isWhole(steps, 1, MAX_STEPS)) return fail('steps must be a whole number from 1 to ' + MAX_STEPS + '.');
        if (/^move-/.test(input.id)) walk(game, input.id, steps);
        else if (steps > 1) return fail('steps is only for the move choices.');
        else if (!game.choose(input.id)) return fail('that did not work, and nothing changed. The saved journey may be damaged.');
        return describe(game);
      })
    },
    {
      name: 'strata_new_game',
      description: 'Starts a new journey and returns its state. It replaces the journey in progress, and its first autosave replaces the saved one. The same seed always gives the same world.',
      inputSchema: {
        type: 'object',
        properties: {
          seed: { type: 'integer', minimum: 0, maximum: 999999999, description: 'The world to play. Leave out for the seed the title screen offers.' }
        }
      },
      annotations: { consequentialHint: true },
      run: play(function (game, input) {
        if (input.seed !== undefined && !isWhole(input.seed, 0, 999999999)) {
          return fail('seed must be a whole number from 0 to 999999999.');
        }
        if (game.screen() === 'bestiary') return fail('the Bestiary is open over the game. Take close-bestiary with strata_choose first.');
        if (game.screen() === 'settings') return fail('the Controller settings are open over the game. Take close-controller with strata_choose first.');
        game.begin(input.seed);
        return describe(game);
      })
    },
    {
      name: 'strata_save',
      description: 'Saves the journey in this browser, replacing the last save. The game also saves itself at new places and story beats. Useful before leaving the page.',
      inputSchema: NOTHING,
      run: play(function (game) {
        if (game.view().mode === 'title') return fail('there is no journey to save on the title screen.');
        return game.persist() ? 'Saved in this browser.' : fail('this browser would not store the save.');
      })
    }
  ];

  function forAgent(tool) {
    var run = tool.run;
    return {
      name: tool.name,
      description: tool.description,
      inputSchema: tool.inputSchema,
      annotations: tool.annotations || {},
      execute: async function (input) {
        try {
          return await run(input || {});
        } catch (e) {
          return fail('this tool failed (' + e.message + '). The page still works by hand.');
        }
      }
    };
  }

  // All of a page's tools or none: half a set would mislead an agent.
  async function register() {
    var here = section();
    var tools = here === '' ? strata : here === 'bestiary' ? bestiaryTools : [];
    var batch = new AbortController();
    try {
      await Promise.all(tools.map(function (tool) {
        return context.registerTool(forAgent(tool), { signal: batch.signal });
      }));
    } catch (e) {
      batch.abort();
    }
  }

  try {
    var registered = register();
    if (typeof context.waitForToolsUntil === 'function') context.waitForToolsUntil(registered);
  } catch (e) {}
})();
