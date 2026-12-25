/* strata-dex.js — the Bestiary: the index and cards (dex.js, pieces.js)
   on the paper of the book, with where the player stands with each creature.
   It only reads. Opening it, looking, and closing it send the game nothing, so the
   journey goes on from exactly where it was. */
(function () {
  var Dex = window.RastreusDex;
  var pieces = window.RastreusPieces;
  var drawer = document.getElementById('strata-dex');
  if (!Dex || !drawer || !pieces) return;

  var known = null; // the game's own bestiary, once a journey has begun
  var owned = null; // party and sanctuary companions by slug
  var chosen = 0;
  var fromList = false; // whether going back from this card means the list
  var fromCard = false; // and from the chart, the card

  var title = Dex.make('h2', 'dex-title', 'Bestiary');
  var all = Dex.make('button', 'game-btn-sm', 'All ' + pieces.length);
  all.type = 'button';
  all.addEventListener('click', showList);
  var five = Dex.make('button', 'game-btn-sm', 'Distinctives');
  five.type = 'button';
  five.addEventListener('click', function () { showChart(); });
  var prev = Dex.tool('prev', 'Previous creature', function () { leaf(-1); });
  var next = Dex.tool('next', 'Next creature', function () { leaf(1); });
  var close = Dex.tool('close', 'Close the Bestiary', closeBook);
  close.classList.add('dex-close');
  var bar = Dex.make('div', 'dex-bar');
  bar.append(title, all, five, prev, next, close);

  var tally = Dex.make('p', 'dex-tally');
  var find = Dex.make('div', 'dex-find');
  var filter = Dex.make('input', 'dex-filter');
  filter.type = 'search';
  filter.placeholder = 'Name or number';
  filter.autocomplete = 'off';
  filter.spellcheck = false;
  filter.enterKeyHint = 'search';
  filter.setAttribute('aria-label', 'Find a creature by name or number');
  var count = Dex.make('span', 'dex-count');
  count.setAttribute('role', 'status');
  find.append(filter, count);
  var grid = Dex.make('ul', 'dex-index');
  grid.setAttribute('role', 'list');
  var none = Dex.make('p', 'dex-none', 'Nothing found.');
  var list = Dex.make('div', 'dex-list');
  list.append(tally, find, grid, none);

  var card = Dex.card(null, showChart);
  card.name.setAttribute('aria-live', 'polite');
  var chart = Dex.chart();
  var body = Dex.make('div', 'dex-body');
  body.append(list, card.el, chart.el);
  var more = Dex.make('button', 'game-btn-sm dex-more');
  more.addEventListener('click', advance);
  var mark = Dex.make('span', 'dex-page');
  mark.setAttribute('aria-live', 'polite');
  bar.insertBefore(more, close);
  bar.insertBefore(mark, close);
  drawer.append(body, bar);
  var side, page, inMenu;
  var facts = card.el.querySelector('.dex-facts');
  var words = chart.el.querySelector('.dex-words');
  var live = document.getElementById('strata-live');

  // Each layer of the index takes a page. Filtered results are packed
  // in the same order. The shared index still owns its keyboard tab stop.
  function showEight(focus) {
    var found = Dex.find(filter.value);
    var at = Math.max(0, found.indexOf(chosen));
    if (found.length) chosen = found[at];
    var start = at - at % 8;
    var here = found.slice(start, start + 8);
    index.entries.forEach((entry, i) => { entry.parentNode.hidden = !here.includes(i); });
    mark.textContent = found.length ? (1 + start / 8) + '/' + Math.ceil(found.length / 8) : '';
    if (focus && found.length) index.focus(chosen);
    if (found.length) live.textContent = 'Bestiary. ' + pieces[chosen].name + '. ' + standing(chosen);
  }

  function detail(n) {
    page = n;
    if (side === 'card') {
      card.el.classList.toggle('facts', n > 0);
      Array.from(facts.children).forEach((row, i) => {
        row.hidden = n === 0 ? i !== 2 : n === 1 ? i > 4 : i < 5;
      });
      more.textContent = n === 2 ? 'Chart' : 'Read on';
      mark.textContent = (n + 1) + '/3';
      live.textContent = card.el.innerText;
    } else if (side === 'chart') {
      chart.el.querySelector('table').hidden = !!n;
      words.hidden = !n;
      Array.from(words.children).forEach((el, i) => { el.hidden = i + 1 !== n; });
      more.textContent = n === 5 ? 'Table' : 'Read on';
      mark.textContent = (n + 1) + '/6';
      live.textContent = chart.el.innerText;
    }
  }

  function advance() {
    if (side === 'list') {
      if (Dex.find(filter.value).length) { fromList = true; showCard(chosen); }
    } else if (side === 'card' && page === 2) showChart(pieces[chosen].distinctive);
    else detail((page + 1) % 6);
  }

  // The pictures are wanted only once it is opened.
  var index = null;
  function fill() {
    if (index) return;
    index = Dex.index({ list: grid, filter: filter, count: count, none: none }, function (i) {
      fromList = true;
      showCard(i);
    });
    filter.addEventListener('input', () => showEight(false));
    index.entries.forEach(function (entry, i) {
      entry.addEventListener('focus', () => { chosen = i; });
      entry.querySelector('.dex-no').append(Dex.make('span', 'dex-mark'), Dex.make('span', 'sr-only'));
    });
  }

  // The game's cast is the first sixty-four. The pieces after them can be looked up
  // here, but not met.
  function standing(i) {
    if (!known) return '';
    if (!known[i]) return 'Only in the Bestiary';
    return known[i].befriended ? 'Befriended' : known[i].seen ? 'Seen' : 'Not yet seen';
  }

  function showSides(which) {
    side = which;
    more.hidden = side === 'list';
    card.turning(side === 'card');
    list.hidden = title.hidden = five.hidden = side !== 'list';
    card.el.hidden = side !== 'card';
    chart.el.hidden = side !== 'chart';
    all.hidden = side === 'list';
  }

  // Each creature is heard as its card is turned to.
  function sound(name, more) {
    if (window.StrataAudio) window.StrataAudio.cue(name, more);
  }

  function showCard(i) {
    if (i !== chosen || card.el.hidden) sound('signature', { kind: pieces[i].distinctive });
    chosen = i;
    card.show(i, standing(i), owned && owned[pieces[i].id]);
    index.mark(i);
    showSides('card');
    detail(0);
    if (!drawer.contains(document.activeElement) || !document.activeElement.offsetParent) all.focus();
  }

  function showList() {
    showSides('list');
    showEight(true);
  }

  // Of all five, or opened from a card, with its own marked.
  function showChart(name) {
    fromCard = Boolean(name);
    chart.mark(name);
    showSides('chart');
    detail(0);
    all.focus();
  }

  function leaf(d) {
    if (side === 'list') {
      var found = Dex.find(filter.value);
      if (!found.length) return;
      var nextPage = (Math.floor(found.indexOf(chosen) / 8) + d + Math.ceil(found.length / 8)) % Math.ceil(found.length / 8);
      chosen = found[nextPage * 8];
      showEight(true);
    } else if (side === 'chart') detail((page + 6 + d) % 6);
    else showCard(index.beside(chosen, d));
  }

  function changed() {
    document.dispatchEvent(new Event('strata:dexchange'));
  }

  // With a creature in front of the player, its card is the first thing wanted.
  function facing(view) {
    var slug = view.battle ? view.battle.enemy_slug : view.dialogue && view.dialogue.speaker_slug;
    return pieces.findIndex(function (p) { return p.id === slug; });
  }

  function open(view, inBook) {
    if (!drawer.hidden || !view) return;
    fill();
    known = view.mode === 'title' ? null : view.bestiary;
    owned = null;
    if (known) {
      owned = {};
      view.party.concat(view.sanctuary).forEach(function (c) { owned[c.slug] = c; });
    }
    index.entries.forEach(function (entry, i) {
      var says = known && known[i] && known[i].seen ? standing(i) : '';
      entry.querySelector('.dex-mark').className = 'dex-mark' + (says ? ' is-' + says.toLowerCase() : '');
      entry.querySelector('.sr-only').textContent = says;
    });
    tally.hidden = !known;
    tally.textContent = 'Seen ' + view.seen_count + '/' + view.bestiary.length + ' · Befriended ' + view.befriend_count + '/' + view.bestiary.length;
    var i = facing(view);
    if (i < 0) sound('leaf');
    inMenu = inBook;
    drawer.hidden = false;
    index.clear();
    chosen = 0;
    fromList = i < 0;
    if (i >= 0) showCard(i);
    else showList();
    changed();
  }

  // One step out: from the chart to where it was opened, from a card to the list it was
  // chosen from, or to the game.
  function back() {
    if (!chart.el.hidden && fromCard) {
      showCard(chosen);
      card.el.querySelector('.dex-kind').focus({ preventScroll: true });
    } else if (!chart.el.hidden) showList();
    else if (!card.el.hidden && fromList) showList();
    else closeBook();
  }

  function closeBook() {
    if (drawer.hidden) return;
    card.turning(false);
    drawer.hidden = true;
    document.getElementById('strata-stage').focus({ preventScroll: true });
    sound('back');
    changed();
  }

  function key(name) {
    if (name === 'Cancel') return back();
    if (name === 'Confirm') return advance();
    var d = name === 'Up' || name === 'Left' ? -1 : 1;
    if (name === 'Left' || name === 'Right') {
      if (inMenu) document.dispatchEvent(new CustomEvent('strata:section', { detail: d }));
      else leaf(d);
    } else if (side === 'list') {
      chosen = index.beside(chosen, d);
      showEight(true);
    } else leaf(d);
  }

  drawer.addEventListener('keydown', function (e) {
    if (e.metaKey || e.ctrlKey || e.altKey) return;
    if (e.target === filter && e.key !== 'Escape') return;
    var name = { Escape: 'Cancel', ArrowLeft: 'Left', ArrowRight: 'Right',
      ArrowUp: 'Up', ArrowDown: 'Down' }[e.key];
    if (e.key === 'Enter' && e.target === all && side !== 'list') name = 'Confirm';
    if (inMenu) name = name || { w: 'Up', s: 'Down', a: 'Left', d: 'Right', z: 'Confirm', x: 'Cancel' }[e.key];
    if (e.key === 'Home' || e.key === 'End') {
      var found = Dex.find(filter.value);
      if (!found.length || side !== 'list') return;
      chosen = found[e.key === 'Home' ? 0 : found.length - 1];
      showEight(true);
    } else if (name) key(name);
    else return;
    e.preventDefault();
    e.stopPropagation();
  }, true);

  window.StrataDex = {
    isOpen: () => !drawer.hidden,
    open, close: closeBook, back, key
  };
})();
