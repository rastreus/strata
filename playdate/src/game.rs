use crate::land;
use alloc::{boxed::Box, format, string::String, vec, vec::Vec};
use strata_core::seam::{
    ActKind, BattleAction, Command, Dir, Glance, Kept, MapEntityView, Session,
};

extern "C" {
    fn poll_input(delta: *mut f32, reduced: *mut i32) -> u32;
    fn paper();
    fn words(s: *const u8, len: usize, x: i32, y: i32, w: i32, h: i32);
    fn talk_lines(s: *const u8, len: usize) -> i32;
    fn talk_page(s: *const u8, len: usize, page: i32);
    fn raise_country();
    fn talk_window(name: *const u8, n: usize, mark: *const u8, m: usize);
    fn store(s: *const u8, len: u32) -> i32;
    fn restore(s: *mut u8, len: u32) -> i32;
}

const LEFT: u32 = 1;
const RIGHT: u32 = 2;
const UP: u32 = 4;
const DOWN: u32 = 8;
const B: u32 = 16;
const A: u32 = 32;
const SAVE: u32 = 64;
const DIR: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left];

/// How far short of the way it was turned to the head comes to rest, in degrees, and floats.
const SHORT: f32 = 30.;
/// Lines to a page of the window, and answers.
const ROWS: usize = 4;

fn lettered(s: &str) -> String {
    s.replace(['—', '–'], "-")
        .replace('×', "x")
        .replace('·', ".")
        .replace('→', ">")
}
fn round(degrees: f32) -> f32 {
    (degrees % 360. + 360.) % 360.
}
fn text(x: i32, y: i32, w: i32, h: i32, s: &str) {
    let s = lettered(s);
    unsafe { words(s.as_ptr(), s.len(), x, y, w, h) }
}
fn line(y: i32, s: &str) {
    text(12, y, 376, 20, s)
}
fn page(title: &str) {
    unsafe { paper() };
    line(9, title)
}
fn choice(y: i32, s: &str, selected: bool) {
    if selected {
        text(10, y, 14, 18, ">")
    }
    text(24, y, 370, 18, s)
}

fn load() -> Option<Session> {
    let n = unsafe { restore(core::ptr::null_mut(), 0) };
    if n <= 0 {
        return None;
    }
    let mut bytes = vec![0; n as usize];
    if unsafe { restore(bytes.as_mut_ptr(), n as u32) } != n {
        return None;
    }
    Session::open(core::str::from_utf8(&bytes).ok()?).ok()
}

struct Game {
    session: Session,
    view: Box<Glance>,
    kept: Kept,
    actors: Vec<MapEntityView>,
    /// Which way the head is turned, and where it is going to rest.
    angle: f32,
    aim: f32,
    /// Asked to be still, updates until a head let go of is shown.
    settle: u8,
    /// Where the country was last drawn from. It is good for as long as a conversation goes on there.
    seen: Option<(i32, i32, f32)>,
    journal: bool,
    page: usize,
    cursor: usize,
    crank: f32,
    resume: bool,
    notice: Option<&'static str>,
}

impl Game {
    fn new() -> Self {
        let session = Session::new(42);
        let view = Box::new(session.glance());
        Self {
            session,
            view,
            actors: Vec::new(),
            kept: Kept::default(),
            angle: 0.,
            aim: 0.,
            settle: 0,
            seen: None,
            journal: false,
            page: 0,
            cursor: 0,
            crank: 0.,
            resume: unsafe { restore(core::ptr::null_mut(), 0) } > 0,
            notice: None,
        }
    }
    fn save(&mut self, manual: bool) {
        if self.view.mode == "title" {
            return;
        }
        let s = self.session.save();
        if unsafe { store(s.as_ptr(), s.len() as u32) } == 0 {
            self.notice = Some("Save failed")
        } else if manual {
            self.notice = Some("Saved")
        }
    }
    #[inline(never)]
    fn refresh(&mut self, auto: bool) {
        let next = Box::new(self.session.glance());
        let gate = self.view.map.id != next.map.id
            || self.view.current_beat_index != next.current_beat_index
            || (self.view.battle.is_some() && next.battle.is_none());
        if self.session.changed(&mut self.kept).entities {
            self.actors = self.session.entities();
            // Nothing goes on behind the window.
            if self.view.dialogue.is_none() || next.dialogue.is_none() {
                self.seen = None
            }
        }
        if self.view.map.id != next.map.id {
            self.seen = None
        }
        self.view = next;
        self.cursor = 0;
        self.page = 0;
        self.crank = 0.;
        if auto && gate {
            self.save(false)
        }
    }
    fn tell(&mut self, c: Command) {
        self.session.tell(c);
        self.refresh(true)
    }
    fn heading(&self) -> usize {
        ((self.aim + 45.) / 90.) as usize % 4
    }
    fn arrive(&mut self) {
        self.angle = self.aim;
        self.settle = 0
    }
    /// Half of what is left, and the last of it whole: a turn is three pictures. Still, it is one.
    fn ease(&mut self, reduced: bool) -> bool {
        if self.angle == self.aim {
            return false;
        }
        let left = round(self.aim - self.angle + 180.) - 180.;
        self.angle = if reduced || left.abs() <= 15. {
            self.aim
        } else {
            round(self.angle + left / 2.)
        };
        true
    }
    /// A step, and nothing else, brings the head round to the way it is nearest to.
    fn walk(&mut self, back: bool, reduced: bool) {
        let h = self.heading();
        let at = (self.view.map.id.clone(), self.view.player_x, self.view.player_y);
        self.aim = h as f32 * 90.;
        self.tell(Command::Move(DIR[(h + if back { 2 } else { 0 }) % 4]));
        let v = &self.view;
        if v.mode == "overworld" && at == (v.map.id.clone(), v.player_x, v.player_y) {
            self.ease(reduced);
        } else {
            self.arrive()
        }
    }
    /// Lines of what is said, the first page with answers on it, and how many pages there are.
    fn leaves(&self) -> (usize, usize, usize) {
        let Some(d) = &self.view.dialogue else {
            return (0, 0, 1);
        };
        let s = lettered(&d.text);
        let n = unsafe { talk_lines(s.as_ptr(), s.len()) }.max(1) as usize;
        let (said, c) = (n.div_ceil(ROWS), d.choices.len());
        if c == 0 {
            (n, said, said)
        } else if (n - 1) % ROWS + 1 + c <= ROWS {
            (n, said - 1, said)
        } else {
            (n, said, said + c.div_ceil(ROWS))
        }
    }
    fn talk(&mut self, key: u32) {
        let (_, first, all) = self.leaves();
        let c = self.view.dialogue.as_ref().map_or(0, |d| d.choices.len());
        let asking = c > 0 && self.page >= first;
        let back = matches!(key, UP | LEFT);
        match key {
            B => self.tell(Command::Cancel),
            A if asking => self.tell(Command::Select(self.cursor)),
            A if self.page + 1 == all => self.tell(Command::Confirm),
            A => self.page += 1,
            _ if back && self.page > 0 && (!asking || self.cursor == 0) => self.page -= 1,
            _ if asking => {
                self.cursor = cycle(self.cursor, c, back);
                if all > first + 1 {
                    self.page = first + self.cursor / ROWS
                }
            }
            _ if !back && self.page + 1 < all => self.page += 1,
            _ => {}
        }
    }
    fn actions(&self) -> Vec<(&'static str, BattleAction)> {
        use ActKind::*;
        use BattleAction::*;
        let mut rows = vec![
            ("Fight", Fight),
            ("Inspect", Act(Inspect)),
            ("Listen", Act(Listen)),
            ("Offer", Act(Offer)),
            ("Mirror", Act(Mirror)),
            ("Soothe", Act(Soothe)),
            ("Befriend", Befriend),
            ("Skill", Skill),
        ];
        if let Some(b) = &self.view.battle {
            if b.can_speak {
                rows.push(("Speak", Speak))
            }
            if b.can_flee {
                rows.push(("Flee", Flee))
            }
        }
        rows
    }
    fn input(&mut self, key: u32, delta: f32, reduced: bool) -> bool {
        let field = self.view.mode == "overworld" && !self.journal;
        let book = self.journal || self.view.mode == "menu";
        if key == 0 && field {
            if delta.abs() > 0.01 {
                self.angle = round(self.angle + delta);
                self.aim = self.angle;
                // Asked to be still, she is shown only where the head comes to rest.
                self.settle = if reduced { 4 } else { 0 };
                return !reduced;
            }
            // Let go of, the head floats where it is.
            if self.settle == 0 {
                return self.ease(reduced);
            }
            self.settle -= 1;
            return self.settle == 0;
        }
        let mut key = key;
        if key == 0 && book {
            self.crank += delta;
            if self.crank.abs() >= 45. {
                key = if self.crank > 0. { RIGHT } else { LEFT };
                self.crank %= 45.;
            }
        }
        if key == 0 {
            return false;
        }
        self.notice = None;
        if !(field && matches!(key, LEFT | RIGHT)) {
            self.arrive()
        }
        let previous = matches!(key, UP | LEFT);
        let nav = matches!(key, UP | DOWN | LEFT | RIGHT);
        if key == SAVE {
            self.save(true)
        } else if book {
            match key {
                B => {
                    self.journal = false;
                    if self.view.mode == "menu" {
                        self.tell(Command::Cancel)
                    }
                }
                LEFT | RIGHT => {
                    self.page = cycle(self.page, 3, previous);
                    self.cursor = 0
                }
                UP | DOWN | A => {
                    let count = match self.page {
                        0 => self.session.beats().iter().filter(|b| b.visited).count(),
                        1 => self.session.party().len(),
                        _ => self.session.bestiary().iter().filter(|b| b.seen).count(),
                    };
                    self.cursor = cycle(self.cursor, count, previous)
                }
                _ => {}
            }
        } else if self.view.mode == "title" {
            if self.resume && nav {
                self.cursor ^= 1
            }
            if key == A {
                if self.resume && self.cursor == 0 {
                    if let Some(s) = load() {
                        self.session = s;
                        self.refresh(false)
                    } else {
                        self.notice = Some("Could not open save")
                    }
                } else {
                    self.tell(Command::NewGame)
                }
            }
        } else if self.view.dialogue.is_some() {
            self.talk(key)
        } else if let Some(b) = &self.view.battle {
            if b.outcome != "ongoing" {
                if matches!(key, A | B) {
                    self.tell(Command::Confirm)
                }
            } else if key == B {
                self.cursor = 0
            } else if nav {
                self.cursor = cycle(self.cursor, self.actions().len(), previous)
            } else if key == A {
                let (_, action) = self.actions().remove(self.cursor);
                self.tell(Command::BattleAction(action))
            }
        } else if field {
            let h = self.heading();
            match key {
                B => {
                    self.journal = true;
                    self.page = 0;
                    self.cursor = 0;
                    self.crank = 0.
                }
                LEFT | RIGHT => {
                    let short = if previous { SHORT } else { -SHORT };
                    self.aim = round(cycle(h, 4, previous) as f32 * 90. + short);
                    self.ease(reduced);
                }
                UP | DOWN => self.walk(key == DOWN, reduced),
                A => self.tell(Command::Interact(DIR[h])),
                _ => {}
            }
        }
        true
    }
    fn book(&self) {
        match self.page {
            0 => {
                page("Journal");
                line(48, &self.view.map.name);
                if let Some(b) = self
                    .session
                    .beats()
                    .iter()
                    .filter(|b| b.visited)
                    .nth(self.cursor)
                {
                    line(79, b.label);
                    text(12, 103, 376, 94, b.summary);
                }
            }
            1 => {
                page("Company");
                if let Some(p) = self.session.party().get(self.cursor) {
                    line(48, p.name);
                    land::face(p.slug, 248, 60);
                    line(80, p.distinctive);
                    line(110, &format!("HP {} / {}", p.hp, p.max_hp))
                }
            }
            _ => {
                page("Bestiary");
                if let Some(b) = self
                    .session
                    .bestiary()
                    .iter()
                    .filter(|b| b.seen)
                    .nth(self.cursor)
                {
                    line(48, b.name);
                    land::face(b.slug, 250, 60);
                    text(12, 82, 225, 116, b.field_note)
                }
            }
        }
        line(
            212,
            &format!(
                "<   {} / 3   >                                    B   Back",
                self.page + 1
            ),
        )
    }
    /// The country from where she stands, drawn or, while somebody speaks in it, as it was.
    fn country(&mut self) {
        let v = &self.view;
        let at = Some((v.player_x, v.player_y, self.angle));
        if v.dialogue.is_some() && self.seen == at {
            unsafe { crate::again() }
        } else {
            unsafe { land::show(v, &self.actors, self.angle) }
        }
        self.seen = at
    }
    /// The window of a conversation, over the lower part of whatever is there.
    fn window(&self) {
        let Some(d) = &self.view.dialogue else { return };
        let (lines, first, all) = self.leaves();
        let asking = !d.choices.is_empty() && self.page >= first;
        let mark = match (self.page + 1 < all || !asking && d.has_more, asking) {
            (true, _) => " >",
            (_, true) => "",
            _ => " .",
        };
        let mark = if all > 1 { format!("{}/{}{}", self.page + 1, all, mark) } else { String::from(mark.trim()) };
        let (name, said) = (lettered(&d.speaker), lettered(&d.text));
        unsafe { talk_window(name.as_ptr(), name.len(), mark.as_ptr(), mark.len()) }
        let under = self.page * ROWS < lines;
        if under {
            unsafe { talk_page(said.as_ptr(), said.len(), self.page as i32) }
        }
        if asking {
            let (row, from) = if under { (lines - self.page * ROWS, 0) } else { (0, (self.page - first) * ROWS) };
            for (i, s) in d.choices.iter().enumerate().skip(from).take(ROWS - row) {
                choice(168 + 16 * (row + i - from) as i32, s, i == self.cursor)
            }
        }
    }
    fn paint(&mut self) {
        let abroad = self.view.battle.is_none() && self.view.map.id == "doorstep";
        let open = self.journal || matches!(self.view.mode, "menu" | "title");
        if abroad && !open {
            self.country();
            if self.view.dialogue.is_some() {
                unsafe { raise_country() }
            }
        }
        let v = &self.view;
        if self.journal || v.mode == "menu" {
            self.book()
        } else if v.mode == "title" {
            page("Strata");
            land::face("lophius-geode", 136, 37);
            if self.resume {
                choice(170, "Continue", self.cursor == 0)
            }
            choice(193, "Begin", !self.resume || self.cursor == 1)
        } else if let Some(b) = &v.battle {
            page(&format!(
                "{}     HP {} / {}     Trust {} / {}",
                b.enemy_name, b.enemy_hp, b.enemy_max_hp, b.trust, b.trust_needed
            ));
            land::face(b.enemy_slug, 251, 35);
            line(
                38,
                &format!("HP {} / {}    SP {} / {}", v.hp, v.max_hp, v.sp, v.max_sp),
            );
            if v.dialogue.is_some() {
                // Who is met stays on the stage. What may be done comes back when it has spoken.
            } else if b.outcome == "ongoing" {
                for (i, (s, _)) in self.actions().iter().enumerate() {
                    let x = 12 + 110 * (i / 5) as i32;
                    text(
                        x,
                        65 + 19 * (i % 5) as i32,
                        110,
                        18,
                        &format!("{} {}", if i == self.cursor { ">" } else { " " }, s),
                    );
                }
            } else {
                line(80, "A   Continue")
            }
            if v.dialogue.is_none() {
                text(12, 168, 376, 69, &b.log.join(" "))
            }
        } else if !abroad {
            page(&v.map.name);
            line(70, "End of the Playdate preview")
        }
        if !open {
            self.window()
        }
        if let Some(s) = self.notice {
            unsafe { banner() };
            line(218, s)
        }
    }
}
extern "C" {
    fn banner();
}
fn cycle(i: usize, n: usize, back: bool) -> usize {
    if n == 0 {
        0
    } else {
        (i + if back { n - 1 } else { 1 }) % n
    }
}

// One callback, never re-entered. A still frame does no game or drawing work.
#[cfg(not(feature = "measure"))]
#[no_mangle]
unsafe extern "C" fn update(_: *mut core::ffi::c_void) -> i32 {
    static mut GAME: Option<Game> = None;
    let slot = &mut *core::ptr::addr_of_mut!(GAME);
    let first = slot.is_none();
    let g = slot.get_or_insert_with(Game::new);
    let (mut delta, mut reduced) = (0., 0);
    let keys = poll_input(&mut delta, &mut reduced);
    let key = keys & keys.wrapping_neg();
    if !g.input(key, delta, reduced != 0) && !first {
        return 0;
    }
    g.paint();
    1
}

#[cfg(feature = "measure")]
mod measure {
    use super::*;

    extern "C" {
        fn timer_reset();
        fn timer_us() -> u32;
        fn poll_measure_cmd() -> i32;
        fn hw_log_boot(us: u32, live: u32, peak: u32, live_hdr: u32, peak_hdr: u32, allocs: u32);
        fn hw_log_mem(live: u32, peak: u32, live_hdr: u32, peak_hdr: u32, allocs: u32);
        fn hw_log_frame(
            tag: *const u8,
            idx: u32,
            px_x10: i32,
            py_x10: i32,
            deg: i32,
            turn_us: u32,
            prep_us: u32,
            render_us: u32,
            draw_us: u32,
            update_us: u32,
        );
        fn hw_log_passes(
            tag: *const u8,
            idx: u32,
            mix: u32,
            ground: u32,
            blocks: u32,
            stands: u32,
            outline: u32,
            develop: u32,
            figures: u32,
            present: u32,
        );
        fn hw_log_tag(tag: *const u8);
    }

    const SCRIPT: &[u8] = b".AAAAAAAAAAAU U URUUUULUAAAAUUUUUAADDDDADDDDDADDDDADDDDDDAAB++-B>>....<....S.";
    const PATH_POSES: &[(i16, i16, i16)] = &[
        // Coordinates scaled x10, degrees integer
        (50, 170, 0),
        (50, 165, 0),
        (50, 160, 0),
        (50, 155, 0),
        (50, 150, 0),
        (50, 145, 0),
        (50, 140, 0),
        (50, 140, 45),
        (50, 140, 90),
        (55, 140, 90),
        (60, 140, 90),
        (65, 140, 90),
        (70, 140, 90),
        (75, 140, 90),
        (80, 140, 90),
        (85, 140, 90),
        (90, 140, 90),
        (90, 140, 45),
        (90, 140, 0),
        (90, 135, 0),
        (90, 130, 0),
        (90, 125, 0),
        (90, 120, 0),
        (90, 115, 0),
        (90, 110, 0),
        (90, 105, 0),
        (90, 100, 0),
        (60, 140, 0),
        (60, 140, 90),
        (60, 140, 180),
        (60, 140, 270),
        (80, 140, 0),
        (80, 140, 90),
        (80, 140, 180),
        (80, 140, 270),
        (90, 100, 300),
        (90, 100, 310),
        (90, 100, 320),
        (90, 100, 330),
        (90, 100, 340),
        (90, 100, 350),
        (90, 100, 10),
        (90, 100, 20),
        (90, 100, 30),
        (90, 100, 40),
        (90, 100, 50),
        (90, 100, 60),
    ];

    struct State {
        game: Game,
        boot_us: u32,
        boot_mem: (u32, u32, u32, u32, u32),
        mode: u8, // 0 idle, 1 script, 2 sweep
        step: usize,
        frame_no: u32,
    }

    fn script_step(ch: u8) -> (u32, f32) {
        match ch {
            b'A' => (A, 0.),
            b'B' => (B, 0.),
            b'U' => (UP, 0.),
            b'D' => (DOWN, 0.),
            b'L' => (LEFT, 0.),
            b'R' => (RIGHT, 0.),
            b'+' => (0, 45.),
            b'-' => (0, -45.),
            b'>' => (0, 35.),
            b'<' => (0, -90.),
            b'S' => (SAVE, 0.),
            _ => (0, 0.),
        }
    }

    fn sweep_pose(i: usize) -> Option<(&'static [u8], f32, f32, f32)> {
        if i == 0 {
            return Some((b"bench_rest\0", 5.0, 17.0, 0.0));
        }
        if i == 1 {
            return Some((b"bench_step\0", 5.0, 17.5, 0.0));
        }
        if i == 2 {
            return Some((b"bench_turn\0", 5.0, 17.0, 315.0));
        }
        let j = i - 3;
        if j < 24 {
            return Some((b"sweep_spawn\0", 5.0, 17.0, (j * 15) as f32));
        }
        let j = j - 24;
        if j < 24 {
            return Some((b"sweep_cast\0", 9.0, 10.0, (j * 15) as f32));
        }
        let j = j - 24;
        if j < PATH_POSES.len() {
            let (px, py, deg) = PATH_POSES[j];
            return Some((b"sweep_path\0", px as f32 * 0.1, py as f32 * 0.1, deg as f32));
        }
        None
    }

    fn frame_tag(g: &Game) -> &'static [u8] {
        if g.journal || g.view.mode == "menu" {
            b"book\0"
        } else if g.view.mode == "title" {
            b"title\0"
        } else if g.view.dialogue.is_some() {
            b"dialogue\0"
        } else if g.view.battle.is_some() {
            b"battle\0"
        } else if g.view.map.id == "doorstep" {
            b"country\0"
        } else {
            b"other\0"
        }
    }

    #[no_mangle]
    pub unsafe extern "C" fn update(_: *mut core::ffi::c_void) -> i32 {
        static mut STATE: Option<State> = None;
        let slot = &mut *core::ptr::addr_of_mut!(STATE);
        let first = slot.is_none();
        if first {
            timer_reset();
            let game = Game::new();
            let boot_us = timer_us();
            let boot_mem = crate::sys::mem_stats();
            hw_log_boot(boot_us, boot_mem.0, boot_mem.1, boot_mem.2, boot_mem.3, boot_mem.4);
            *slot = Some(State {
                game,
                boot_us,
                boot_mem,
                mode: 0,
                step: 0,
                frame_no: 0,
            });
        }
        let st = slot.as_mut().unwrap();
        let cmd = poll_measure_cmd();
        match cmd {
            1 => {
                let m = st.boot_mem;
                hw_log_boot(st.boot_us, m.0, m.1, m.2, m.3, m.4);
                let c = crate::sys::mem_stats();
                hw_log_mem(c.0, c.1, c.2, c.3, c.4);
            }
            2 => {
                let c = crate::sys::mem_stats();
                hw_log_mem(c.0, c.1, c.2, c.3, c.4);
            }
            3 => {
                st.mode = 1;
                st.step = 0;
                hw_log_tag(b"script_start\0".as_ptr());
            }
            4 => {
                st.mode = 2;
                st.step = 0;
                hw_log_tag(b"sweep_start\0".as_ptr());
            }
            _ => {}
        }

        if st.mode == 2 {
            if st.game.view.map.id != "doorstep" {
                st.mode = 0;
                hw_log_tag(b"sweep_not_doorstep\0".as_ptr());
                return 0;
            }
            if let Some((tag, px, py, deg)) = sweep_pose(st.step) {
                let idx = st.step as u32;
                st.step += 1;
                let mut prep_us = 0u32;
                let mut passes = [0u32; 8];
                timer_reset();
                let t0 = timer_us();
                land::show_measured(
                    &st.game.view,
                    &st.game.actors,
                    px,
                    py,
                    deg,
                    &mut prep_us,
                    &mut passes,
                );
                let t1 = timer_us();
                let render_us: u32 = passes.iter().sum();
                let draw_us = prep_us + render_us;
                let update_us = t1.wrapping_sub(t0);
                hw_log_frame(
                    tag.as_ptr(),
                    idx,
                    (px * 10.0) as i32,
                    (py * 10.0) as i32,
                    deg as i32,
                    0,
                    prep_us,
                    render_us,
                    draw_us,
                    update_us,
                );
                hw_log_passes(
                    tag.as_ptr(),
                    idx,
                    passes[0],
                    passes[1],
                    passes[2],
                    passes[3],
                    passes[4],
                    passes[5],
                    passes[6],
                    passes[7],
                );
                return 1;
            }
            st.mode = 0;
            let c = crate::sys::mem_stats();
            hw_log_mem(c.0, c.1, c.2, c.3, c.4);
            hw_log_tag(b"sweep_done\0".as_ptr());
            return 0;
        }

        let (mut delta, mut reduced) = (0., 0);
        let key = if st.mode == 1 {
            if st.step < SCRIPT.len() {
                let (k, d) = script_step(SCRIPT[st.step]);
                st.step += 1;
                delta = d;
                k
            } else {
                st.mode = 0;
                let c = crate::sys::mem_stats();
                hw_log_mem(c.0, c.1, c.2, c.3, c.4);
                hw_log_tag(b"script_done\0".as_ptr());
                return 0;
            }
        } else {
            let keys = poll_input(&mut delta, &mut reduced);
            keys & keys.wrapping_neg()
        };

        timer_reset();
        let t0 = timer_us();
        let changed = st.game.input(key, delta, reduced != 0);
        let t1 = timer_us();
        if !changed && !first {
            return 0;
        }
        let turn_us = t1.wrapping_sub(t0);
        let tag = frame_tag(&st.game);
        let is_country =
            !st.game.journal && st.game.view.mode == "overworld" && st.game.view.map.id == "doorstep";
        let (mut prep_us, mut render_us) = (0u32, 0u32);
        let mut passes = [0u32; 8];
        let draw_us = if is_country {
            land::show_measured(
                &st.game.view,
                &st.game.actors,
                st.game.view.player_x as f32,
                st.game.view.player_y as f32,
                st.game.angle,
                &mut prep_us,
                &mut passes,
            );
            render_us = passes.iter().sum();
            prep_us + render_us
        } else {
            let d0 = timer_us();
            st.game.paint();
            let d1 = timer_us();
            d1.wrapping_sub(d0)
        };
        let t2 = timer_us();
        let update_us = t2.wrapping_sub(t0);
        let idx = st.frame_no;
        st.frame_no += 1;
        hw_log_frame(
            tag.as_ptr(),
            idx,
            st.game.view.player_x * 10,
            st.game.view.player_y * 10,
            st.game.angle as i32,
            turn_us,
            prep_us,
            render_us,
            draw_us,
            update_us,
        );
        if is_country {
            hw_log_passes(
                tag.as_ptr(),
                idx,
                passes[0],
                passes[1],
                passes[2],
                passes[3],
                passes[4],
                passes[5],
                passes[6],
                passes[7],
            );
        }
        1
    }
}
