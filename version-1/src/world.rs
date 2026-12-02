use std::collections::{HashSet, VecDeque};

pub const WIDTH: i32 = 92;
pub const HEIGHT: i32 = 44;
const CELLS: usize = (WIDTH * HEIGHT) as usize;
pub const DT: f32 = 0.05;
const MOVE: f32 = 0.18;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Pos(pub i32, pub i32);
impl Pos {
    pub fn index(self) -> Option<usize> {
        (self.0 >= 0 && self.0 < WIDTH && self.1 >= 0 && self.1 < HEIGHT)
            .then(|| (self.1 * WIDTH + self.0) as usize)
    }
    fn of(i: usize) -> Self {
        Self(i as i32 % WIDTH, i as i32 / WIDTH)
    }
    pub fn distance(self, other: Self) -> i32 {
        (self.0 - other.0).abs() + (self.1 - other.1).abs()
    }
    fn adjacent(self) -> [Self; 4] {
        [
            Self(self.0 + 1, self.1),
            Self(self.0 - 1, self.1),
            Self(self.0, self.1 + 1),
            Self(self.0, self.1 - 1),
        ]
    }
    fn lerp(self, to: Self, t: f32) -> [f32; 2] {
        [
            self.0 as f32 + (to.0 - self.0) as f32 * t,
            self.1 as f32 + (to.1 - self.1) as f32 * t,
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Mine,
    Carriere,
    Centrale,
    Acierie,
    Gare,
    Port,
    Ponton,
    GrueRail,
    GruePort,
    Train,
    Cargo,
    Champ,
    Elevage,
    Machine,
}
impl Kind {
    pub fn code(self) -> &'static str {
        match self {
            Self::Mine => "mine",
            Self::Carriere => "carriere",
            Self::Centrale => "centrale",
            Self::Acierie => "acierie",
            Self::Gare => "gare",
            Self::Port => "port",
            Self::Ponton => "ponton",
            Self::GrueRail => "grue-rail",
            Self::GruePort => "grue-port",
            Self::Train => "train",
            Self::Cargo => "cargo",
            Self::Champ => "champ",
            Self::Elevage => "elevage",
            Self::Machine => "machine",
        }
    }
    pub fn from(text: &str) -> Option<Self> {
        [
            Self::Mine,
            Self::Carriere,
            Self::Centrale,
            Self::Acierie,
            Self::Gare,
            Self::Port,
            Self::Ponton,
            Self::GrueRail,
            Self::GruePort,
            Self::Train,
            Self::Cargo,
            Self::Champ,
            Self::Elevage,
            Self::Machine,
        ]
        .into_iter()
        .find(|k| k.code() == text)
    }
    fn rail_site(self) -> bool {
        matches!(
            self,
            Self::Mine
                | Self::Carriere
                | Self::Centrale
                | Self::Acierie
                | Self::Gare
                | Self::Port
                | Self::Train
        )
    }
    fn period(self) -> f32 {
        match self {
            Self::Centrale => 3.8,
            Self::Acierie => 1.9,
            Self::Port => 1.1,
            Self::Champ => 4.0,
            Self::Elevage => 5.0,
            _ => 1.25,
        }
    }
}

pub const COAL: usize = 0;
pub const IRON: usize = 1;
pub const BEAMS: usize = 2;
pub const POWER: usize = 3;
pub const WHEAT: usize = 4;
pub const MEAT: usize = 5;
pub const MATERIALS: [&str; 6] = [
    "charbon",
    "fer",
    "poutrelles",
    "electricite",
    "ble",
    "viande",
];
pub const RESOURCE_LABELS: [&str; 6] = [
    "Charbon",
    "Minerai de fer",
    "Poutrelles",
    "Électricité",
    "Blé",
    "Viande",
];

#[derive(Clone)]
pub struct Site {
    pub id: u32,
    pub name: String,
    pub kind: Kind,
    pub pos: Pos,
    pub enabled: bool,
    pub stock: [u32; 6],
    pub capacity: u32,
    pub period: f32,
    next: f32,
    pub worked: f32,
}

#[derive(Default, Debug)]
pub struct Ledger {
    pub made: [u64; 6],
    pub used: [u64; 6],
    pub exported: [u64; 6],
}

#[derive(Clone, Copy, Debug)]
struct Job {
    source: u32,
    dest: u32,
    resource: usize,
    aboard: bool,
}

#[derive(Debug)]
pub struct Train {
    pub id: u32,
    pub pos: Pos,
    pub previous: Pos,
    pub progress: f32,
    pub direction: [i32; 2],
    pub stock: [u32; 6],
    route: VecDeque<Pos>,
    history: VecDeque<Pos>,
    job: Option<Job>,
    refuge: Option<Pos>,
    remaining: f32,
    pub phase: &'static str,
    pub puff: f32,
}
impl Train {
    fn new(id: u32, pos: Pos, direction: [i32; 2]) -> Self {
        Self {
            id,
            pos,
            previous: pos,
            progress: 0.,
            direction,
            stock: [0; 6],
            route: VecDeque::new(),
            history: VecDeque::new(),
            job: None,
            refuge: None,
            remaining: 0.,
            phase: "attente",
            puff: 0.,
        }
    }
    pub fn location(&self) -> [f32; 2] {
        self.pos.lerp(
            self.route.front().copied().unwrap_or(self.pos),
            self.progress,
        )
    }
    pub fn wagons(&self) -> [[f32; 2]; 2] {
        let moving = self.progress > 0.0 && !self.route.is_empty();
        let loc = self.location();
        let dir = if moving {
            let end = self.route[0];
            [end.0 - self.pos.0, end.1 - self.pos.1]
        } else {
            self.direction
        };
        let mut points = vec![loc];
        points.push([self.pos.0 as f32, self.pos.1 as f32]);
        points.extend(self.history.iter().map(|p| [p.0 as f32, p.1 as f32]));
        let last = *points.last().unwrap();
        points.push([last[0] - dir[0] as f32 * 4., last[1] - dir[1] as f32 * 4.]);
        [1.32, 2.52].map(|mut left| {
            for pair in points.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                let d = (b[0] - a[0]).abs() + (b[1] - a[1]).abs();
                if d >= left && d > 0. {
                    return [
                        a[0] + (b[0] - a[0]) * left / d,
                        a[1] + (b[1] - a[1]) * left / d,
                    ];
                }
                left -= d;
            }
            last
        })
    }
    fn occupied(&self) -> HashSet<Pos> {
        let mut area = HashSet::from([self.pos, self.previous]);
        for [x, y] in self.wagons() {
            area.insert(Pos(x.round() as i32, y.round() as i32));
        }
        for p in self.history.iter().take(3) {
            area.insert(*p);
        }
        area
    }
    pub fn heading(&self) -> [i32; 2] {
        self.route
            .front()
            .map(|p| [p.0 - self.pos.0, p.1 - self.pos.1])
            .unwrap_or(self.direction)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Trip {
    Quai,
    Sortie,
    Entree,
}

pub struct Ship {
    pub id: u32,
    pub pos: Pos,
    pub direction: [i32; 2],
    pub stock: u32,
    pub progress: f32,
    route: VecDeque<Pos>,
    trip: Trip,
    next: f32,
}
impl Ship {
    fn new(id: u32, pos: Pos) -> Self {
        Self {
            id,
            pos,
            direction: [1, 0],
            stock: 0,
            progress: 0.,
            route: VecDeque::new(),
            trip: Trip::Quai,
            next: 0.,
        }
    }
    pub fn location(&self) -> [f32; 2] {
        self.pos.lerp(
            self.route.front().copied().unwrap_or(self.pos),
            self.progress,
        )
    }
    pub fn phase(&self) -> &'static str {
        match self.trip {
            Trip::Quai => "à quai",
            Trip::Sortie => "sortie",
            Trip::Entree => "arrivée",
        }
    }
}

pub struct Transfer {
    pub kind: &'static str,
    pub at: Pos,
    pub to: Pos,
    pub resource: usize,
    pub since: f32,
    pub duration: f32,
}

#[derive(Clone)]
pub struct Combat {
    pub stage: &'static str,
    pub position: [f32; 2],
    pub direction: [i32; 2],
    pub enemy: [f32; 2],
    pub shot_at: f32,
    pub aim_since: f32,
    pub next: f32,
    route: Vec<Pos>,
    cursor: usize,
    progress: f32,
}
impl Combat {
    fn new() -> Self {
        Self {
            stage: "attente",
            position: [69., 22.],
            direction: [1, 0],
            enemy: [91., 20.],
            shot_at: -100.,
            aim_since: -100.,
            next: 4.,
            route: vec![],
            cursor: 0,
            progress: 0.,
        }
    }
    pub fn active(&self) -> bool {
        self.stage != "attente"
    }
}

pub struct World {
    pub terrain: Vec<u8>,
    pub rail: Vec<bool>,
    connected: Vec<bool>,
    pub sites: Vec<Site>,
    pub trains: Vec<Train>,
    pub ships: Vec<Ship>,
    pub ledger: Ledger,
    pub effects: Vec<Transfer>,
    pub combat: Combat,
    pub time: f32,
    pub revision: u32,
    next_id: u32,
    dispatched: Option<u32>,
    urban_next: f32,
}

fn island() -> Vec<u8> {
    (0..CELLS)
        .map(|i| {
            let Pos(x, y) = Pos::of(i);
            let coast = ((x * 29 + y * 17 + x * y * 3) % 17) as f32 / 200.;
            let coast_bend = (y as f32 - 19.).abs() / 270.;
            let shape =
                ((x as f32 - 31.) / 27.4).powi(2) + ((y as f32 - 19.5) / 15.4).powi(2) + coast;
            let harbor = x >= 49 && y >= 27;
            let farmland = (60..=86).contains(&x) && (5..=25).contains(&y);
            let bridge = (50..=64).contains(&x) && (17..=26).contains(&y);
            let cape = (52..=57).contains(&x) && (22..=26).contains(&y);
            if ((!cape && shape > 1. + coast_bend) && !farmland && !bridge) || harbor {
                return b'~';
            }
            if farmland {
                return if x >= 85 || y <= 6 { b's' } else { b'g' };
            }
            let hill = ((x - 17) as f32 / 13.).powi(2) + ((y - 12) as f32 / 8.).powi(2);
            let grove = ((x - 46) as f32 / 13.).powi(2) + ((y - 13) as f32 / 9.).powi(2);
            if shape > 0.88 || cape && x >= 55 {
                b's'
            } else if hill + coast * 3. < 0.70 {
                b'r'
            } else if grove + coast * 4. < 0.90
                || (y >= 29 && x >= 22 && x <= 39 && (x + y) % 5 != 0)
            {
                b'f'
            } else {
                b'g'
            }
        })
        .collect()
}

fn path(from: Pos, goal: impl Fn(Pos) -> bool, permit: impl Fn(Pos) -> bool) -> Option<Vec<Pos>> {
    let source = from.index()?;
    if !permit(from) {
        return None;
    }
    let mut trace = vec![usize::MAX; CELLS];
    trace[source] = source;
    let mut frontier = VecDeque::from([source]);
    while let Some(i) = frontier.pop_front() {
        let p = Pos::of(i);
        if goal(p) {
            let mut steps = Vec::new();
            let mut cursor = i;
            while cursor != source {
                steps.push(Pos::of(cursor));
                cursor = trace[cursor];
            }
            steps.reverse();
            return Some(steps);
        }
        for neighbor in p.adjacent() {
            if let Some(j) = neighbor.index()
                && trace[j] == usize::MAX
                && permit(neighbor)
            {
                trace[j] = i;
                frontier.push_back(j);
            }
        }
    }
    None
}

impl World {
    pub fn preset() -> Self {
        let mut w = Self {
            terrain: island(),
            rail: vec![false; CELLS],
            connected: vec![false; CELLS],
            sites: vec![],
            trains: vec![],
            ships: vec![],
            ledger: Ledger::default(),
            effects: vec![],
            combat: Combat::new(),
            time: 0.,
            revision: 0,
            next_id: 1,
            dispatched: None,
            urban_next: 0.,
        };
        for (start, end) in [
            (Pos(11, 25), Pos(55, 25)),
            (Pos(17, 17), Pos(17, 25)),
            (Pos(30, 17), Pos(30, 25)),
            (Pos(44, 23), Pos(44, 25)),
            (Pos(25, 20), Pos(25, 25)),
            (Pos(37, 20), Pos(37, 25)),
            (Pos(48, 30), Pos(48, 25)),
            (Pos(50, 18), Pos(50, 25)),
            (Pos(50, 18), Pos(80, 18)),
            (Pos(72, 18), Pos(72, 22)),
            (Pos(66, 22), Pos(72, 22)),
            (Pos(80, 18), Pos(80, 24)),
            (Pos(80, 24), Pos(83, 24)),
        ] {
            w.edit_rail(start, end, true)
                .expect("rail initial sur l’île");
        }
        for (kind, name, p) in [
            (Kind::Mine, "mine", Pos(17, 17)),
            (Kind::Carriere, "carriere", Pos(11, 25)),
            (Kind::Centrale, "centrale", Pos(30, 17)),
            (Kind::Acierie, "acierie", Pos(44, 23)),
            (Kind::Gare, "gare", Pos(27, 25)),
            (Kind::Port, "port", Pos(55, 25)),
            (Kind::Ponton, "ponton", Pos(55, 27)),
            (Kind::GrueRail, "grue-rail", Pos(53, 24)),
            (Kind::GruePort, "grue-port", Pos(54, 27)),
            (Kind::Cargo, "cargo", Pos(55, 29)),
            (Kind::Train, "train", Pos(17, 20)),
            (Kind::Gare, "gare-agricole", Pos(76, 18)),
            (Kind::Champ, "champ-de-ble", Pos(68, 11)),
            (Kind::Elevage, "elevage", Pos(82, 11)),
            (Kind::Machine, "batteuse-a-vapeur", Pos(68, 7)),
        ] {
            w.add(kind, name, p).expect("emplacement initial valide");
        }
        w
    }
    pub fn site(&self, id: u32) -> Option<&Site> {
        self.sites.iter().find(|s| s.id == id)
    }
    fn site_mut(&mut self, id: u32) -> Option<&mut Site> {
        self.sites.iter_mut().find(|s| s.id == id)
    }
    pub fn find(&self, name: &str) -> Option<&Site> {
        self.sites
            .iter()
            .find(|s| s.name == name || s.id.to_string() == name)
    }
    pub fn is_rail(&self, p: Pos) -> bool {
        p.index().is_some_and(|i| self.rail[i])
    }
    fn sea(&self, p: Pos) -> bool {
        p.index().is_some_and(|i| self.terrain[i] == b'~')
    }
    fn on_network(&self, p: Pos) -> bool {
        p.index().is_some_and(|i| self.connected[i])
    }
    pub fn linked(&self, s: &Site) -> bool {
        !s.kind.rail_site() || self.on_network(s.pos)
    }

    fn reconnect(&mut self) {
        self.connected.fill(false);
        let mut queue = VecDeque::new();
        for s in &self.sites {
            if s.kind == Kind::Gare && s.enabled && self.is_rail(s.pos) {
                queue.push_back(s.pos);
                self.connected[s.pos.index().unwrap()] = true;
            }
        }
        while let Some(p) = queue.pop_front() {
            for q in p.adjacent() {
                if let Some(i) = q.index()
                    && self.rail[i]
                    && !self.connected[i]
                {
                    self.connected[i] = true;
                    queue.push_back(q);
                }
            }
        }
        self.revision += 1;
    }
    fn train_clearance(&self, except: u32) -> HashSet<Pos> {
        let mut area = HashSet::new();
        for t in self.trains.iter().filter(|t| t.id != except) {
            let occupied = t.occupied();
            for p in &occupied {
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        area.insert(Pos(p.0 + dx, p.1 + dy));
                    }
                }
            }
        }
        area
    }
    fn initial_direction(&self, p: Pos) -> [i32; 2] {
        [[1, 0], [0, -1], [-1, 0], [0, 1]]
            .into_iter()
            .find(|&[dx, dy]| self.is_rail(Pos(p.0 - dx, p.1 - dy)))
            .unwrap_or([1, 0])
    }
    fn validate_position(&self, kind: Kind, pos: Pos, id: u32) -> Result<(), String> {
        pos.index()
            .ok_or("Coordonnées hors de l’île et de ses eaux.")?;
        if self
            .sites
            .iter()
            .any(|s| s.id != id && s.pos == pos && s.kind != Kind::Train && kind != Kind::Train)
        {
            return Err("Un élément de ce type occupe déjà cette case.".into());
        }
        match kind {
            Kind::Train => {
                if !self.is_rail(pos) {
                    return Err("Place le train sur une voie ferrée.".into());
                }
                let clear = self.train_clearance(id);
                let [dx, dy] = self.initial_direction(pos);
                let can_enter =
                    (0..=3).all(|d| !clear.contains(&Pos(pos.0 - d * dx, pos.1 - d * dy)));
                let spawn_overlap = self
                    .sites
                    .iter()
                    .filter(|s| s.kind == Kind::Train && s.id != id)
                    .any(|s| {
                        let [sx, sy] = self.initial_direction(s.pos);
                        (0..=3).any(|i| {
                            (0..=3).any(|j| {
                                let (ax, ay) = (pos.0 - i * dx, pos.1 - i * dy);
                                let (bx, by) = (s.pos.0 - j * sx, s.pos.1 - j * sy);
                                (ax - bx).abs() <= 1 && (ay - by).abs() <= 1
                            })
                        })
                    });
                if !can_enter
                    || spawn_overlap
                    || self
                        .trains
                        .iter()
                        .any(|t| t.id != id && t.route.iter().any(|q| q.distance(pos) <= 4))
                {
                    return Err("Cette zone est occupée ou réservée par un train.".into());
                }
            }
            Kind::Cargo | Kind::Ponton => {
                if !self.sea(pos) {
                    return Err("Choisis une case d’eau.".into());
                }
            }
            Kind::GruePort => (),
            _ => {
                if self.sea(pos) {
                    return Err("Choisis une case à terre.".into());
                }
            }
        }
        Ok(())
    }
    pub fn add(&mut self, kind: Kind, name: &str, pos: Pos) -> Result<u32, String> {
        if self.sites.len() >= 150 {
            return Err("La carte atteint 150 éléments.".into());
        }
        if self.find(name).is_some() {
            return Err(format!("Le nom « {name} » est déjà utilisé."));
        }
        self.validate_position(kind, pos, 0)?;
        let id = self.next_id;
        self.next_id += 1;
        let capacity = match kind {
            Kind::Train => 8,
            Kind::Cargo => 10,
            Kind::Gare => 60,
            Kind::Centrale => 24,
            _ => 40,
        };
        self.sites.push(Site {
            id,
            name: name.into(),
            kind,
            pos,
            enabled: true,
            stock: [0; 6],
            capacity,
            period: kind.period(),
            next: self.time,
            worked: -100.,
        });
        if kind == Kind::Train {
            self.trains
                .push(Train::new(id, pos, self.initial_direction(pos)));
        }
        if kind == Kind::Cargo {
            self.ships.push(Ship::new(id, pos));
        }
        self.reconnect();
        Ok(id)
    }
    pub fn relocate(&mut self, id: u32, pos: Pos) -> Result<(), String> {
        let kind = self.site(id).ok_or("Élément introuvable.")?.kind;
        self.validate_position(kind, pos, id)?;
        self.site_mut(id).unwrap().pos = pos;
        let direction = self.initial_direction(pos);
        if let Some(t) = self.trains.iter_mut().find(|t| t.id == id) {
            let stock = t.stock;
            *t = Train::new(id, pos, direction);
            t.stock = stock;
            if self.dispatched == Some(id) {
                self.dispatched = None;
            }
        }
        if let Some(ship) = self.ships.iter_mut().find(|t| t.id == id) {
            let stock = ship.stock;
            *ship = Ship::new(id, pos);
            ship.stock = stock;
        }
        self.effects.clear();
        self.reconnect();
        Ok(())
    }
    pub fn remove(&mut self, id: u32) {
        self.sites.retain(|s| s.id != id);
        self.trains.retain(|t| t.id != id);
        self.ships.retain(|s| s.id != id);
        if self.dispatched == Some(id) {
            self.dispatched = None;
        }
        self.effects.clear();
        self.reconnect();
    }
    pub fn edit_rail(&mut self, start: Pos, end: Pos, add: bool) -> Result<(), String> {
        if start.index().is_none() || end.index().is_none() {
            return Err("Coordonnées de voie hors carte.".into());
        }
        let xs = start.0.min(end.0)..=start.0.max(end.0);
        let ys = start.1.min(end.1)..=start.1.max(end.1);
        let strip: Vec<_> = xs
            .map(|x| Pos(x, start.1))
            .chain(ys.map(|y| Pos(end.0, y)))
            .collect();
        if add && strip.iter().any(|&p| self.sea(p)) {
            return Err("La voie traverse l’eau. Les ponts sont hors de ce prototype.".into());
        }
        if !add
            && self.trains.iter().any(|t| {
                strip
                    .iter()
                    .any(|&p| p == t.pos || t.progress > 0. && t.route.front() == Some(&p))
            })
        {
            return Err("Attends que le train quitte les cases à couper.".into());
        }
        for p in strip {
            self.rail[p.index().unwrap()] = add;
        }
        self.reconnect();
        Ok(())
    }
    pub fn terrain_at(&mut self, p: Pos, value: u8) -> Result<(), String> {
        let i = p.index().ok_or("Coordonnées hors carte.")?;
        if self.rail[i] || self.sites.iter().any(|s| s.pos == p) {
            return Err("Libère cette case avant de changer son terrain.".into());
        }
        if self
            .ships
            .iter()
            .any(|ship| ship.pos == p || ship.route.contains(&p))
        {
            return Err("Un cargo emprunte cette case.".into());
        }
        self.terrain[i] = value;
        self.revision += 1;
        Ok(())
    }
    pub fn enable(&mut self, id: u32, value: bool) {
        if let Some(s) = self.site_mut(id) {
            s.enabled = value;
        }
        self.reconnect();
    }
    pub fn restart(&mut self) {
        self.time = 0.;
        self.ledger = Ledger::default();
        for site in &mut self.sites {
            site.stock = [0; 6];
            site.next = 0.;
            site.worked = -100.;
        }
        self.trains = self
            .sites
            .iter()
            .filter(|s| s.kind == Kind::Train)
            .map(|s| Train::new(s.id, s.pos, self.initial_direction(s.pos)))
            .collect();
        self.ships = self
            .sites
            .iter()
            .filter(|s| s.kind == Kind::Cargo)
            .map(|s| Ship::new(s.id, s.pos))
            .collect();
        self.effects.clear();
        self.combat = Combat::new();
        self.dispatched = None;
        self.urban_next = 0.;
        self.reconnect();
    }
    pub fn set_stock(&mut self, id: u32, resource: usize, amount: u32) -> Result<(), String> {
        let s = self.site(id).ok_or("Élément inconnu.")?;
        let capacity = s.capacity;
        if amount > capacity {
            return Err(format!("Capacité actuelle : {capacity} unités."));
        }
        match s.kind {
            Kind::Train => {
                let t = self.trains.iter_mut().find(|t| t.id == id).unwrap();
                if t.stock
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != resource)
                    .map(|(_, n)| *n)
                    .sum::<u32>()
                    + amount
                    > capacity
                {
                    return Err("Capacité totale de la rame dépassée.".into());
                }
                t.stock[resource] = amount;
            }
            Kind::Cargo if resource == BEAMS => {
                self.ships.iter_mut().find(|v| v.id == id).unwrap().stock = amount
            }
            _ => self.site_mut(id).unwrap().stock[resource] = amount,
        }
        Ok(())
    }
    pub fn set_capacity(&mut self, id: u32, value: u32) -> Result<(), String> {
        let mut used = self
            .site(id)
            .ok_or("Élément inconnu.")?
            .stock
            .into_iter()
            .max()
            .unwrap_or(0);
        if let Some(t) = self.trains.iter().find(|v| v.id == id) {
            used = t.stock.iter().sum();
        }
        if let Some(v) = self.ships.iter().find(|v| v.id == id) {
            used = v.stock;
        }
        if value < used {
            return Err("Le chargement actuel dépasse cette capacité.".into());
        }
        self.site_mut(id).unwrap().capacity = value;
        Ok(())
    }
    pub fn set_period(&mut self, id: u32, value: f32) {
        let now = self.time;
        if let Some(s) = self.site_mut(id) {
            s.period = value;
            s.next = now;
        }
    }

    fn usable(&self, s: &Site) -> bool {
        s.enabled && self.linked(s)
    }
    fn near(&self, pos: Pos, kind: Kind, radius: i32) -> Option<Pos> {
        self.sites
            .iter()
            .filter(|s| s.kind == kind && s.enabled && pos.distance(s.pos) <= radius)
            .min_by_key(|s| pos.distance(s.pos))
            .map(|s| s.pos)
    }
    fn port_rail(&self, s: &Site) -> Option<Pos> {
        self.near(s.pos, Kind::GrueRail, 4)
    }
    fn port_sea(&self, s: &Site) -> Option<Pos> {
        let ponton = self.near(s.pos, Kind::Ponton, 5)?;
        self.near(ponton, Kind::GruePort, 4)
    }
    fn farm_station(&self, pos: Pos) -> Option<u32> {
        self.sites
            .iter()
            .find(|s| {
                s.kind == Kind::Gare
                    && s.name == "gare-agricole"
                    && self.usable(s)
                    && s.stock[COAL] > 0
                    && s.pos.distance(pos) <= 20
            })
            .map(|s| s.id)
    }
    fn power_source(&self, plant: &Site) -> Option<u32> {
        self.sites
            .iter()
            .find(|s| {
                s.kind == Kind::Centrale
                    && self.usable(s)
                    && s.stock[POWER] >= 2
                    && self.rail_path(plant.pos, s.pos, &HashSet::new()).is_some()
            })
            .map(|s| s.id)
    }
    pub fn status(&self, s: &Site) -> &'static str {
        if !s.enabled {
            return "Arrêt MJ";
        }
        if !self.linked(s) {
            return "Hors réseau ferroviaire";
        }
        match s.kind {
            Kind::Machine if self.near(s.pos, Kind::Champ, 4).is_none() => "Champ trop éloigné",
            Kind::Machine if self.farm_station(s.pos).is_none() => "Gare agricole sans charbon",
            Kind::Champ if self.near(s.pos, Kind::Machine, 4).is_none() => "Batteuse trop éloignée",
            Kind::Champ | Kind::Elevage if self.farm_station(s.pos).is_none() => {
                "Gare agricole sans charbon"
            }
            Kind::Mine if s.stock[COAL] >= s.capacity => "Stock plein",
            Kind::Carriere if s.stock[IRON] >= s.capacity => "Stock plein",
            Kind::Centrale if s.stock[POWER] + 4 > s.capacity => "Réserve électrique pleine",
            Kind::Centrale if s.stock[COAL] == 0 => "Attend du charbon",
            Kind::Acierie if s.stock[BEAMS] + 2 > s.capacity => "Stock plein",
            Kind::Acierie if s.stock[COAL] == 0 => "Attend du charbon",
            Kind::Acierie if s.stock[IRON] < 2 => "Attend du minerai",
            Kind::Acierie if self.power_source(s).is_none() => "Attend de l’électricité",
            Kind::Port if self.port_rail(s).is_none() => "Grue ferroviaire manquante",
            Kind::Port if self.port_sea(s).is_none() => "Quai ou grue portuaire manquants",
            Kind::Train => self
                .trains
                .iter()
                .find(|t| t.id == s.id)
                .map(|t| t.phase)
                .unwrap_or("attente"),
            Kind::Cargo => self
                .ships
                .iter()
                .find(|v| v.id == s.id)
                .map(|v| v.phase())
                .unwrap_or("à quai"),
            _ => "En service",
        }
    }
    fn produce(&mut self, dt: f32) {
        for index in 0..self.sites.len() {
            let s = &self.sites[index];
            if self.time < s.next || !self.usable(s) {
                continue;
            }
            let mut used = [0; 6];
            let mut produced = [0; 6];
            let mut grid = None;
            match s.kind {
                Kind::Mine | Kind::Carriere => {
                    let r = if s.kind == Kind::Mine { COAL } else { IRON };
                    produced[r] = s.capacity.saturating_sub(s.stock[r]).min(4);
                }
                Kind::Centrale if s.stock[COAL] > 0 && s.stock[POWER] + 4 <= s.capacity => {
                    used[COAL] = 1;
                    produced[POWER] = 4;
                }
                Kind::Champ
                    if self.near(s.pos, Kind::Machine, 4).is_some()
                        && self.farm_station(s.pos).is_some() =>
                {
                    produced[WHEAT] = s.capacity.saturating_sub(s.stock[WHEAT]).min(2);
                }
                Kind::Elevage if self.farm_station(s.pos).is_some() => {
                    produced[MEAT] = s.capacity.saturating_sub(s.stock[MEAT]).min(1);
                }
                Kind::Acierie
                    if s.stock[COAL] > 0
                        && s.stock[IRON] >= 2
                        && s.stock[BEAMS] + 2 <= s.capacity =>
                {
                    if let Some(id) = self.power_source(s) {
                        grid = Some(id);
                        used[COAL] = 1;
                        used[IRON] = 2;
                        used[POWER] = 2;
                        produced[BEAMS] = 2;
                    }
                }
                _ => (),
            }
            if produced == [0; 6] {
                continue;
            }
            if matches!(s.kind, Kind::Champ | Kind::Elevage) {
                if let Some(id) = self.farm_station(s.pos) {
                    self.site_mut(id).unwrap().stock[COAL] -= 1;
                    self.ledger.used[COAL] += 1;
                }
            }
            if let Some(id) = grid {
                self.site_mut(id).unwrap().stock[POWER] -= 2;
            }
            let s = &mut self.sites[index];
            for i in 0..6 {
                s.stock[i] += produced[i];
                if i != POWER {
                    s.stock[i] -= used[i];
                }
                self.ledger.made[i] += u64::from(produced[i]);
                self.ledger.used[i] += u64::from(used[i]);
            }
            s.next = self.time + s.period - dt / 2.;
            s.worked = self.time;
        }
    }
    fn rail_path(&self, start: Pos, to: Pos, blocked: &HashSet<Pos>) -> Option<Vec<Pos>> {
        path(
            start,
            |p| p == to,
            |p| self.on_network(p) && (p == start || !blocked.contains(&p)),
        )
    }
    fn unload_destination(&self, s: &Site, r: usize) -> bool {
        self.usable(s)
            && s.stock[r] < s.capacity
            && match r {
                COAL => {
                    matches!(s.kind, Kind::Centrale | Kind::Acierie)
                        || s.kind == Kind::Gare && s.name == "gare-agricole"
                }
                IRON => s.kind == Kind::Acierie,
                BEAMS => s.kind == Kind::Port && self.port_rail(s).is_some(),
                WHEAT | MEAT => s.kind == Kind::Gare && s.name == "gare",
                _ => false,
            }
    }
    fn pick_job(&self, t: &Train, blocked: &HashSet<Pos>) -> Option<(Job, Vec<Pos>)> {
        if let Some(resource) = t.stock.iter().position(|&n| n > 0) {
            return self
                .sites
                .iter()
                .filter(|s| self.unload_destination(s, resource))
                .find_map(|s| {
                    self.rail_path(t.pos, s.pos, blocked).map(|p| {
                        (
                            Job {
                                source: 0,
                                dest: s.id,
                                resource,
                                aboard: true,
                            },
                            p,
                        )
                    })
                });
        }
        let mut requests = [
            (Kind::Port, Kind::Acierie, BEAMS, 4, u32::MAX),
            (Kind::Centrale, Kind::Mine, COAL, 1, 3),
            (Kind::Acierie, Kind::Mine, COAL, 1, 3),
            (Kind::Acierie, Kind::Carriere, IRON, 2, 5),
            (Kind::Gare, Kind::Mine, COAL, 1, 4),
            (Kind::Gare, Kind::Gare, WHEAT, 1, u32::MAX),
            (Kind::Gare, Kind::Gare, MEAT, 1, u32::MAX),
        ];
        if (self.time as u32 / 45) % 3 == 2 {
            requests.rotate_right(2);
        }
        for (target, origin, r, batch, threshold) in requests {
            for dest in self.sites.iter().filter(|s| {
                s.kind == target
                    && (target != Kind::Gare || r != COAL || s.name == "gare-agricole")
                    && s.stock[r] < threshold
                    && self.unload_destination(s, r)
            }) {
                for src in self.sites.iter().filter(|s| {
                    s.kind == origin
                        && (origin != Kind::Gare || s.name == "gare-agricole")
                        && self.usable(s)
                        && s.stock[r] >= batch
                }) {
                    if self.rail_path(src.pos, dest.pos, blocked).is_some()
                        && let Some(route) = self.rail_path(t.pos, src.pos, blocked)
                    {
                        return Some((
                            Job {
                                source: src.id,
                                dest: dest.id,
                                resource: r,
                                aboard: false,
                            },
                            route,
                        ));
                    }
                }
            }
        }
        None
    }
    fn refuge_route(&self, train: &Train, blocked: &HashSet<Pos>) -> Option<(Pos, Vec<Pos>)> {
        let footprint = train.occupied();
        let mut critical = HashSet::new();
        for other in self
            .trains
            .iter()
            .filter(|t| self.site(t.id).is_some_and(|s| s.enabled))
        {
            let open = self.train_clearance(other.id);
            let mut closed = open.clone();
            for p in &footprint {
                for dx in -1..=1 {
                    for dy in -1..=1 {
                        closed.insert(Pos(p.0 + dx, p.1 + dy));
                    }
                }
            }
            if self.pick_job(other, &closed).is_some() {
                continue;
            }
            let Some((job, route)) = self.pick_job(other, &open) else {
                continue;
            };
            critical.extend(route);
            if !job.aboard
                && let (Some(source), Some(dest)) = (self.site(job.source), self.site(job.dest))
            {
                if let Some(steps) = self.rail_path(source.pos, dest.pos, &open) {
                    critical.extend(steps);
                    critical.insert(source.pos);
                }
            }
        }
        if critical.is_empty() {
            return None;
        }

        // Wait at dead-end sidings whose entire train fits clear of the freight path.
        let mut best: Option<(Pos, Vec<Pos>)> = None;
        for i in 0..CELLS {
            let end = Pos::of(i);
            if end == train.pos
                || !self.on_network(end)
                || blocked.contains(&end)
                || self
                    .sites
                    .iter()
                    .any(|s| s.pos == end && s.kind != Kind::Train)
            {
                continue;
            }
            let mut exits = end.adjacent().into_iter().filter(|&p| self.is_rail(p));
            let (Some(tail), None) = (exits.next(), exits.next()) else {
                continue;
            };
            let dx = tail.0 - end.0;
            let dy = tail.1 - end.1;
            let fits = (0..4).all(|n| {
                let p = Pos(end.0 + dx * n, end.1 + dy * n);
                self.is_rail(p)
                    && !blocked.contains(&p)
                    && p.adjacent()
                        .into_iter()
                        .filter(|&q| self.is_rail(q))
                        .count()
                        <= 2
                    && (-1..=1)
                        .all(|x| (-1..=1).all(|y| !critical.contains(&Pos(p.0 + x, p.1 + y))))
            });
            if !fits {
                continue;
            }
            if let Some(route) = self.rail_path(train.pos, end, blocked)
                && route.len() >= 3
                && best.as_ref().is_none_or(|(_, old)| route.len() < old.len())
            {
                best = Some((end, route));
            }
        }
        best
    }

    fn advance_train(train: &mut Train, dt: f32) {
        let Some(&next) = train.route.front() else {
            return;
        };
        train.progress += dt / MOVE;
        if train.progress >= 1. {
            train.history.push_front(train.pos);
            train.history.truncate(5);
            train.previous = train.pos;
            train.direction = [next.0 - train.pos.0, next.1 - train.pos.1];
            train.pos = next;
            train.progress -= 1.;
            train.route.pop_front();
            if train.route.is_empty() {
                train.progress = 0.;
                train.puff = 0.75;
            }
        }
    }

    fn set_route(t: &mut Train, route: Vec<Pos>) {
        if let Some(first) = route.first() {
            let new = [first.0 - t.pos.0, first.1 - t.pos.1];
            if new == [-t.direction[0], -t.direction[1]] {
                t.history.clear();
            }
            t.puff = 2.8;
        }
        t.route = VecDeque::from(route);
        t.remaining = 0.9;
        t.progress = 0.;
    }
    fn abort_train(&mut self, t: &mut Train, status: &'static str) {
        t.phase = status;
        t.job = None;
        t.refuge = None;
        t.route.clear();
        t.progress = 0.;
        if self.dispatched == Some(t.id) {
            self.dispatched = None;
        }
    }
    fn step_train(&mut self, t: &mut Train, dt: f32) {
        t.puff = (t.puff - dt).max(0.);
        let Some(config) = self.site(t.id) else {
            return;
        };
        let capacity = config.capacity;
        if !config.enabled || !self.on_network(t.pos) {
            self.abort_train(t, "hors service");
            return;
        }
        if self.combat.active() {
            t.phase = "attend le canon côtier";
            return;
        }
        if self.dispatched.is_some_and(|id| id != t.id) {
            t.phase = "attend le signal";
            return;
        }
        let blocked = self.train_clearance(t.id);
        if let Some(refuge) = t.refuge {
            if let Some(&next) = t.route.front() {
                if !self.on_network(next) || blocked.contains(&next) {
                    self.abort_train(t, "Évitement interrompu");
                    return;
                }
                t.phase = "Vers une voie d’évitement";
                Self::advance_train(t, dt);
            } else if t.pos == refuge {
                self.abort_train(t, "En attente sur l’évitement");
            } else {
                self.abort_train(t, "Évitement interrompu");
            }
            return;
        }
        if t.job.is_none() {
            if let Some((job, route)) = self.pick_job(t, &blocked) {
                t.job = Some(job);
                Self::set_route(t, route);
                self.dispatched = Some(t.id);
            } else if !blocked.is_empty()
                && let Some((refuge, route)) = self.refuge_route(t, &blocked)
            {
                t.refuge = Some(refuge);
                Self::set_route(t, route);
                self.dispatched = Some(t.id);
                t.phase = "Vers une voie d’évitement";
                return;
            } else {
                t.phase = if blocked.is_empty() || self.pick_job(t, &HashSet::new()).is_none() {
                    if t.stock.iter().any(|&v| v > 0) {
                        "chargement en attente"
                    } else {
                        "attente de fret"
                    }
                } else {
                    "Voie occupée · aucun itinéraire sûr"
                };
                return;
            }
        }
        let mut job = t.job.unwrap();
        let target = if job.aboard { job.dest } else { job.source };
        let Some(site) = self.site(target) else {
            self.abort_train(t, "destination supprimée");
            return;
        };
        if !self.usable(site) {
            self.abort_train(t, "destination hors réseau");
            return;
        }
        let destination = site.pos;
        let crane = if job.aboard && site.kind == Kind::Port {
            let Some(p) = self.port_rail(site) else {
                self.abort_train(t, "grue ferroviaire indisponible");
                return;
            };
            p
        } else {
            destination
        };
        if let Some(&next) = t.route.front() {
            if !self.on_network(next)
                || blocked.contains(&next)
                || t.route.back().is_some_and(|&last| last != destination)
            {
                self.abort_train(t, "trajet interrompu");
                return;
            }
            t.phase = "en route";
            Self::advance_train(t, dt);
            return;
        }
        if t.pos != destination {
            let Some(route) = self.rail_path(t.pos, destination, &blocked) else {
                self.abort_train(t, "voie occupée");
                return;
            };
            Self::set_route(t, route);
            return;
        }
        let resource = job.resource;
        t.phase = if job.aboard {
            "déchargement"
        } else {
            "chargement"
        };
        if (t.remaining - 0.9).abs() < 0.001 {
            self.effects.push(Transfer {
                kind: if job.aboard { "rail-decharge" } else { "rail" },
                at: crane,
                to: t.pos,
                resource,
                since: self.time,
                duration: 0.9,
            });
        }
        t.remaining -= dt;
        if t.remaining > 0. {
            return;
        }
        if job.aboard {
            let place = self.site_mut(job.dest).unwrap();
            let amount =
                t.stock[resource].min(place.capacity.saturating_sub(place.stock[resource]));
            t.stock[resource] -= amount;
            place.stock[resource] += amount;
            self.abort_train(t, "manœuvre terminée");
        } else {
            let src = self.site_mut(job.source).unwrap();
            let amount = src.stock[resource].min(capacity);
            src.stock[resource] -= amount;
            t.stock[resource] += amount;
            if amount == 0 {
                self.abort_train(t, "source vide");
                return;
            }
            let dest = self.site(job.dest).map(|s| s.pos);
            let Some(route) = dest.and_then(|p| self.rail_path(t.pos, p, &blocked)) else {
                self.abort_train(t, "voie occupée");
                return;
            };
            job.aboard = true;
            t.job = Some(job);
            Self::set_route(t, route);
        }
    }
    fn shipping_lane(&self, berth: Pos) -> Option<Vec<Pos>> {
        let border = |p: Pos| p.0 == 0 || p.0 == WIDTH - 1 || p.1 == 0 || p.1 == HEIGHT - 1;
        let preferred = |p: Pos| {
            if berth.0 >= WIDTH / 2 {
                p.0 == WIDTH - 1
            } else {
                p.0 == 0
            }
        };
        let mut route = path(berth, preferred, |p| self.sea(p))
            .or_else(|| path(berth, border, |p| self.sea(p)))?;
        let edge = route.last().copied().unwrap_or(berth);
        let last = match edge {
            Pos(0, y) => Pos(-4, y),
            Pos(x, y) if x == WIDTH - 1 => Pos(WIDTH + 4, y),
            Pos(x, 0) => Pos(x, -4),
            Pos(x, _) => Pos(x, HEIGHT + 4),
        };
        let delta = [(last.0 - edge.0).signum(), (last.1 - edge.1).signum()];
        let mut p = edge;
        while p != last {
            p = Pos(p.0 + delta[0], p.1 + delta[1]);
            route.push(p);
        }
        Some(route)
    }
    fn step_ship(&mut self, v: &mut Ship, dt: f32) {
        let Some(config) = self.site(v.id) else {
            return;
        };
        if !config.enabled {
            return;
        }
        let berth = config.pos;
        let capacity = config.capacity;
        if v.trip != Trip::Quai {
            if let Some(&next) = v.route.front() {
                v.direction = [next.0 - v.pos.0, next.1 - v.pos.1];
                v.progress += dt / 0.23;
                if v.progress >= 1. {
                    v.pos = next;
                    v.progress -= 1.;
                    v.route.pop_front();
                }
            } else if v.trip == Trip::Sortie {
                self.ledger.exported[BEAMS] += u64::from(v.stock);
                v.stock = 0;
                if let Some(mut route) = self.shipping_lane(berth) {
                    route.pop();
                    route.insert(0, berth);
                    route.reverse();
                    v.route = route.into();
                    v.trip = Trip::Entree;
                } else {
                    v.pos = berth;
                    v.trip = Trip::Quai;
                }
                v.progress = 0.;
            } else {
                v.trip = Trip::Quai;
                v.direction = [1, 0];
                v.progress = 0.;
            }
            return;
        }
        if v.stock >= capacity {
            if v.next <= self.time
                && let Some(route) = self.shipping_lane(berth)
            {
                v.route = route.into();
                v.trip = Trip::Sortie;
                v.progress = 0.;
                v.next = self.time + 0.9;
            }
            return;
        }
        if self.time < v.next {
            return;
        }
        let available = self
            .sites
            .iter()
            .filter(|s| {
                s.kind == Kind::Port
                    && self.usable(s)
                    && self.port_rail(s).is_some()
                    && s.stock[BEAMS] > 0
                    && berth.distance(s.pos) <= 7
            })
            .filter_map(|s| {
                self.port_sea(s)
                    .map(|c| (s.id, s.period, c, berth.distance(s.pos)))
            })
            .min_by_key(|e| e.3);
        if let Some((port, period, crane, _)) = available {
            let store = self.site_mut(port).unwrap();
            store.stock[BEAMS] -= 1;
            v.stock += 1;
            v.next = self.time + period;
            self.effects.push(Transfer {
                kind: "port",
                at: crane,
                to: berth,
                resource: BEAMS,
                since: self.time,
                duration: period.min(0.95),
            });
        }
    }
    fn farm_transfer(&mut self) {
        let Some(gare) = self.sites.iter().position(|s| s.name == "gare-agricole") else {
            return;
        };
        if self.sites[gare].stock[COAL] == 0 {
            return;
        }
        for kind in [Kind::Champ, Kind::Elevage] {
            let r = if kind == Kind::Champ { WHEAT } else { MEAT };
            let Some(source) = self.sites.iter().position(|s| s.kind == kind) else {
                continue;
            };
            let amount = self.sites[source].stock[r].min(
                self.sites[gare]
                    .capacity
                    .saturating_sub(self.sites[gare].stock[r]),
            );
            self.sites[source].stock[r] -= amount;
            self.sites[gare].stock[r] += amount;
        }
    }
    fn consume_urban(&mut self) {
        if self.time < self.urban_next {
            return;
        }
        self.urban_next = self.time + 4.;
        if let Some(gare) = self.sites.iter_mut().find(|s| s.name == "gare") {
            for (resource, amount) in [(WHEAT, 2), (MEAT, 1)] {
                let spent = gare.stock[resource].min(amount);
                gare.stock[resource] -= spent;
                self.ledger.used[resource] += u64::from(spent);
            }
        }
    }
    fn combat_route() -> Vec<Pos> {
        let mut v = (69..=72).map(|x| Pos(x, 22)).collect::<Vec<_>>();
        for y in (18..22).rev() {
            v.push(Pos(72, y));
        }
        for x in 73..=80 {
            v.push(Pos(x, 18));
        }
        for y in 19..=24 {
            v.push(Pos(80, y));
        }
        for x in 81..=83 {
            v.push(Pos(x, 24));
        }
        v
    }
    fn step_combat(&mut self, dt: f32) {
        if self.combat.stage == "attente" {
            if self.time < self.combat.next || self.dispatched.is_some() {
                return;
            }
            let footprint = Self::combat_route();
            let occupied: HashSet<_> = self.trains.iter().flat_map(|t| t.occupied()).collect();
            if footprint.iter().any(|p| occupied.contains(p)) {
                return;
            }
            self.combat.route = footprint;
            self.combat.cursor = 0;
            self.combat.progress = 0.;
            self.combat.stage = "vers le littoral";
            return;
        }
        if self.combat.stage == "visée" {
            self.combat.enemy[0] = (self.combat.enemy[0] - dt * 2.9).max(87.);
            if self.time >= self.combat.next {
                self.combat.stage = "tir";
                self.combat.shot_at = self.time;
                self.combat.next = self.time + 1.5;
            }
            return;
        }
        if self.combat.stage == "tir" {
            if self.time >= self.combat.next {
                self.combat.stage = "naufrage";
                self.combat.next = self.time + 2.4;
            }
            return;
        }
        if self.combat.stage == "naufrage" {
            if self.time >= self.combat.next {
                self.combat.stage = "retour";
                self.combat.cursor = self.combat.route.len() - 1;
                self.combat.progress = 0.;
            }
            return;
        }
        let outward = self.combat.stage == "vers le littoral";
        let next = if outward {
            self.combat.cursor + 1
        } else {
            self.combat.cursor.saturating_sub(1)
        };
        if next >= self.combat.route.len() || !outward && self.combat.cursor == 0 {
            self.combat.stage = if outward { "visée" } else { "attente" };
            if outward {
                self.combat.aim_since = self.time;
            }
            self.combat.next = self.time + if outward { 1.4 } else { 60. };
            if !outward {
                self.combat.enemy = [91., 20.];
            }
            return;
        }
        let from = self.combat.route[self.combat.cursor];
        let to = self.combat.route[next];
        self.combat.direction = [to.0 - from.0, to.1 - from.1];
        self.combat.progress += dt / 0.25;
        if self.combat.progress >= 1. {
            self.combat.cursor = next;
            self.combat.progress -= 1.;
        }
        let from = self.combat.route[self.combat.cursor];
        let next = if outward {
            self.combat.cursor + 1
        } else {
            self.combat.cursor.saturating_sub(1)
        };
        let to = self.combat.route.get(next).copied().unwrap_or(from);
        self.combat.position = from.lerp(to, self.combat.progress);
    }
    pub fn step(&mut self, dt: f32) {
        self.time += dt;
        self.produce(dt);
        self.farm_transfer();
        self.consume_urban();
        self.step_combat(dt);
        for i in 0..self.trains.len() {
            let mut t = self.trains.remove(i);
            self.step_train(&mut t, dt);
            self.trains.insert(i, t);
        }
        for i in 0..self.ships.len() {
            let mut v = self.ships.remove(i);
            self.step_ship(&mut v, dt);
            self.ships.insert(i, v);
        }
        self.effects.retain(|e| self.time - e.since < e.duration);
    }
    pub fn stocks(&self) -> [u32; 6] {
        let mut stock = [0; 6];
        for s in &self.sites {
            for (stored, n) in stock.iter_mut().zip(s.stock) {
                *stored += n;
            }
        }
        for t in &self.trains {
            for (stored, n) in stock.iter_mut().zip(t.stock) {
                *stored += n;
            }
        }
        for v in &self.ships {
            stock[BEAMS] += v.stock;
        }
        stock
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn production_exports_and_replaces_cargo() {
        let mut game = World::preset();
        let mut inbound = false;
        for _ in 0..6400 {
            game.step(DT);
            inbound |= game.ships[0].trip == Trip::Entree && game.ships[0].stock == 0;
            if inbound {
                break;
            }
        }
        assert!(game.ledger.made[BEAMS] >= 10, "{:?}", game.ledger);
        assert!(game.ledger.used[COAL] > 0);
        assert_eq!(game.ledger.exported[BEAMS], 10);
        assert!(inbound);
        let stock = game.stocks();
        for (i, n) in stock.into_iter().enumerate() {
            assert_eq!(
                game.ledger.made[i],
                u64::from(n) + game.ledger.used[i] + game.ledger.exported[i]
            );
        }
    }
    #[test]
    fn agriculture_needs_machine_and_delivers_food_by_rail() {
        let mut game = World::preset();
        let machine = game.find("batteuse-a-vapeur").unwrap().id;
        game.remove(machine);
        for _ in 0..4000 {
            game.step(DT);
        }
        assert_eq!(game.ledger.made[WHEAT], 0);
        assert!(game.ledger.made[MEAT] > 0);
        let machine_pos = Pos(68, 7);
        game.add(Kind::Machine, "batteuse-restauree", machine_pos)
            .unwrap();
        let mut saw_shot = false;
        let mut saw_home = false;
        for _ in 0..20000 {
            game.step(DT);
            saw_shot |= game.combat.stage == "tir";
            saw_home |= saw_shot && game.combat.stage == "attente";
            if game.ledger.used[WHEAT] > 0 && game.ledger.used[MEAT] > 0 && saw_home {
                break;
            }
        }
        assert!(game.ledger.made[WHEAT] > 0);
        assert!(
            game.ledger.used[WHEAT] > 0,
            "Le blé doit rejoindre la ville par train"
        );
        assert!(
            game.ledger.used[MEAT] > 0,
            "La viande doit rejoindre la ville par train"
        );
        assert!(
            saw_shot && saw_home,
            "Le canon doit tirer puis rentrer au dépôt"
        );
    }
    #[test]
    fn disconnected_plant_spends_no_resources_and_restores() {
        let mut game = World::preset();
        let plant = game.find("acierie").unwrap().id;
        let central = game.find("centrale").unwrap().id;
        game.set_stock(plant, COAL, 8).unwrap();
        game.set_stock(plant, IRON, 8).unwrap();
        game.set_stock(central, POWER, 20).unwrap();
        game.edit_rail(Pos(44, 24), Pos(44, 24), false).unwrap();
        for _ in 0..80 {
            game.step(DT);
        }
        assert_eq!(game.ledger.made[BEAMS], 0);
        assert_eq!(game.site(plant).unwrap().stock[IRON], 8);
        assert_eq!(
            game.status(game.site(plant).unwrap()),
            "Hors réseau ferroviaire"
        );
        game.edit_rail(Pos(44, 24), Pos(44, 24), true).unwrap();
        game.step(DT);
        assert_eq!(game.ledger.made[BEAMS], 2);
    }
    #[test]
    fn trains_clear_a_single_track_when_a_refuge_is_available() {
        let mut game = World::preset();
        for name in ["mine", "carriere"] {
            let id = game.find(name).unwrap().id;
            game.enable(id, false);
        }
        let blocker = game.add(Kind::Train, "bouchon", Pos(25, 25)).unwrap();
        game.trains[0].stock[COAL] = 6;
        let mut moved_aside = false;
        for _ in 0..800 {
            game.step(DT);
            moved_aside |= game
                .trains
                .iter()
                .any(|t| t.id == blocker && t.phase == "Vers une voie d’évitement");
            assert!(
                game.trains[0]
                    .occupied()
                    .is_disjoint(&game.trains[1].occupied())
            );
            if moved_aside && game.ledger.used[COAL] > 0 {
                break;
            }
        }
        assert!(moved_aside, "{:?}", game.trains);
        assert!(game.ledger.used[COAL] > 0, "la centrale a reçu son charbon");
    }

    #[test]
    fn two_trains_use_clear_routes() {
        let mut game = World::preset();
        game.add(Kind::Train, "renfort", Pos(25, 21)).unwrap();
        for _ in 0..2000 {
            game.step(DT);
            let [a, b] = game.trains.as_slice() else {
                panic!("deux trains")
            };
            assert!(
                a.occupied().is_disjoint(&b.occupied()),
                "{} {:?} {:?}",
                game.time,
                a,
                b
            );
            assert!(a.progress == 0. || b.progress == 0.);
        }
        assert!(game.ledger.made[BEAMS] > 0);
    }
}
