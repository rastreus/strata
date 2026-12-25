use crate::land;
use alloc::{boxed::Box, format, vec, vec::Vec};
use strata_core::seam::{
    ActKind, BattleAction, Command, Dir, Glance, Kept, MapEntityView, Session,
};

extern "C" {
    fn poll_input(delta: *mut f32, reduced: *mut i32) -> u32;
    fn paper();
    fn words(s: *const u8, len: usize, x: i32, y: i32, w: i32, h: i32);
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

fn text(x: i32, y: i32, w: i32, h: i32, s: &str) {
    let s = s
        .replace(['—', '–'], "-")
        .replace('×', "x")
        .replace('·', ".")
        .replace('→', ">");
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
    angle: f32,
    settle: u8,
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
            settle: 0,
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
        ((self.angle + 45.) / 90.) as usize % 4
    }
    fn snap(&mut self) {
        self.angle = self.heading() as f32 * 90.;
        self.settle = 0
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
                self.angle = ((self.angle + delta) % 360. + 360.) % 360.;
                self.settle = 4;
                return !reduced;
            }
            if self.settle > 0 {
                self.settle -= 1;
                if self.settle == 0 {
                    self.snap();
                    return true;
                }
            }
            return false;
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
        self.snap();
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
        } else if let Some(d) = &self.view.dialogue {
            match key {
                A if d.choices.is_empty() => self.tell(Command::Confirm),
                A => self.tell(Command::Select(self.cursor)),
                B => self.tell(Command::Cancel),
                _ if nav => self.cursor = cycle(self.cursor, d.choices.len(), previous),
                _ => {}
            }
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
                LEFT | RIGHT => self.angle = cycle(h, 4, previous) as f32 * 90.,
                UP | DOWN => self.tell(Command::Move(
                    DIR[(h + if key == DOWN { 2 } else { 0 }) % 4],
                )),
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
    fn paint(&self) {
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
        } else if let Some(d) = &v.dialogue {
            page(&d.speaker);
            text(12, 46, 376, 95, &d.text);
            if d.choices.is_empty() {
                line(211, "A   Continue")
            }
            for (i, s) in d
                .choices
                .iter()
                .enumerate()
                .skip(self.cursor / 4 * 4)
                .take(4)
            {
                choice(145 + 20 * (i % 4) as i32, s, i == self.cursor)
            }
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
            if b.outcome == "ongoing" {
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
            text(12, 168, 376, 69, &b.log.join(" "))
        } else if v.map.id == "doorstep" {
            unsafe { land::show(v, &self.actors, self.angle) }
        } else {
            page(&v.map.name);
            line(70, "End of the Playdate preview")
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
