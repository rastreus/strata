// The page's time, handed out a frame at a time, so that a take is the same on any machine.
// capture.cjs puts this in before the game's own scripts and calls tick(ms).
(() => {
  let now = 0, last = 0, seed = 42;
  const frames = new Map(), timers = new Map();
  performance.now = () => now;
  Date.now = () => 1766000000000 + now;
  Math.random = () => ((seed = seed * 16807 % 2147483647) - 1) / 2147483646;
  window.requestAnimationFrame = run => (frames.set(++last, run), last);
  window.cancelAnimationFrame = id => frames.delete(id);
  const after = every => (run, ms = 0, ...args) => (timers.set(++last, { run, args, at: now + Math.max(0, ms), every: every && Math.max(1, ms) }), last);
  window.setTimeout = after(false);
  window.setInterval = after(true);
  window.clearTimeout = window.clearInterval = id => timers.delete(id);
  window.tick = ms => {
    const to = now + ms;
    for (;;) {
      let next = null;
      for (const [id, timer] of timers) if (timer.at <= to && (!next || timer.at < next[1].at)) next = [id, timer];
      if (!next) break;
      const [id, timer] = next;
      now = Math.max(now, timer.at);
      if (timer.every) timer.at += timer.every; else timers.delete(id);
      timer.run(...timer.args);
    }
    now = to;
    const due = [...frames.values()];
    frames.clear();
    for (const run of due) run(now);
  };
})();
