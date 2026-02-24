use rand::Rng;
use crate::game::Biome;

pub const MAP_WIDTH:  usize = 120;
pub const MAP_HEIGHT: usize = 60;

// ── Tile ──────────────────────────────────────────────────────────────────────

#[derive(Clone, PartialEq, Debug)]
pub enum Tile {
    Wall,
    Floor,
    Corridor,
    Door,
    StairsDown,
    StairsUp,
}

impl Tile {
    pub fn glyph(&self) -> char {
        match self {
            Tile::Wall      => '#',
            Tile::Floor     => '.',
            Tile::Corridor  => '·',
            Tile::Door      => '+',
            Tile::StairsDown => '>',
            Tile::StairsUp  => '<',
        }
    }

    pub fn is_walkable(&self) -> bool {
        !matches!(self, Tile::Wall)
    }
}

// ── Room ──────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct Room {
    pub x:            usize,
    pub y:            usize,
    pub w:            usize,
    pub h:            usize,
    pub process_name: String,
    pub pid:          u32,
    pub depth:        u32,
    pub children:     Vec<usize>,
    pub parent:       Option<usize>,
}

impl Room {
    pub fn center(&self) -> (usize, usize) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    fn overlaps_with_margin(&self, other: &Room) -> bool {
        let margin = 2usize;
        !(self.x + self.w + margin < other.x
            || other.x + other.w + margin < self.x
            || self.y + self.h + margin < other.y
            || other.y + other.h + margin < self.y)
    }
}

// ── Map ───────────────────────────────────────────────────────────────────────

pub struct Map {
    pub tiles:     Vec<Vec<Tile>>,
    pub rooms:     Vec<Room>,
    pub start_pos: (usize, usize),
    pub width:     usize,
    pub height:    usize,
}

impl Map {
    pub fn empty() -> Self {
        Map {
            tiles:     vec![vec![Tile::Wall; MAP_WIDTH]; MAP_HEIGHT],
            rooms:     Vec::new(),
            start_pos: (1, 1),
            width:     MAP_WIDTH,
            height:    MAP_HEIGHT,
        }
    }

    pub fn is_walkable(&self, x: usize, y: usize) -> bool {
        if x >= self.width || y >= self.height { return false; }
        self.tiles[y][x].is_walkable()
    }
}

// ── Proc-tree floor generation ────────────────────────────────────────────────

fn biome_roots(biome: &Biome) -> &'static [&'static str] {
    match biome {
        Biome::WebServer      => &["nginx",     "httpd",   "php-fpm",  "gunicorn",   "uwsgi",   "envoy"  ],
        Biome::DatabaseServer => &["postgres",  "mysqld",  "redis",    "mongod",     "pgbouncer","etcd"   ],
        Biome::BareMetal      => &["kworker",   "kthread", "ksoftirqd","migration",  "watchdog", "irqd"  ],
        Biome::MessageQueue   => &["rabbitmq",  "kafka",   "nats",     "consumer",   "producer", "broker"],
    }
}

pub fn generate_floor(biome: &Biome, floor: u32) -> Map {
    let mut rng = rand::thread_rng();
    let procs   = biome_roots(biome);

    // Target room count grows with floor depth
    let target_rooms = (6 + floor as usize * 2).min(20);
    let mut rooms: Vec<Room> = Vec::new();

    // Root room — init / systemd, near top-center
    let rw = rng.gen_range(7..=11);
    let rh = rng.gen_range(4..=6);
    rooms.push(Room {
        x: MAP_WIDTH / 2 - rw / 2,
        y: 3,
        w: rw,
        h: rh,
        process_name: "systemd".to_string(),
        pid: 1,
        depth: 0,
        children: Vec::new(),
        parent: None,
    });

    // Spread offsets — children tend downward, simulating ps-tree layout
    const OFFSETS: [(i32, i32); 8] = [
        (0, 16), (22, 12), (-22, 12),
        (30,  4), (-30, 4), (14, 18),
        (-14, 18), (0, -14),
    ];

    let mut attempts = 0;
    while rooms.len() < target_rooms && attempts < 800 {
        attempts += 1;
        let parent_idx = rng.gen_range(0..rooms.len());
        if rooms[parent_idx].depth >= 5 { continue; }

        let (ox, oy) = OFFSETS[rng.gen_range(0..OFFSETS.len())];
        let cw = rng.gen_range(4..=9usize);
        let ch = rng.gen_range(3..=5usize);
        let (pcx, pcy) = rooms[parent_idx].center();

        let cx = pcx as i32 + ox - cw as i32 / 2;
        let cy = pcy as i32 + oy - ch as i32 / 2;

        if cx < 1 || cy < 1
            || cx as usize + cw >= MAP_WIDTH  - 1
            || cy as usize + ch >= MAP_HEIGHT - 1
        { continue; }

        let candidate = Room {
            x: cx as usize, y: cy as usize,
            w: cw, h: ch,
            process_name: procs[rng.gen_range(0..procs.len())].to_string(),
            pid: rng.gen_range(100..65535u32),
            depth: rooms[parent_idx].depth + 1,
            children: Vec::new(),
            parent: Some(parent_idx),
        };

        if rooms.iter().any(|r| r.overlaps_with_margin(&candidate)) { continue; }

        let child_idx = rooms.len();
        rooms[parent_idx].children.push(child_idx);
        rooms.push(candidate);
    }

    // Carve rooms + corridors into tile grid
    let mut map = Map::empty();

    for room in &rooms {
        for y in room.y..room.y + room.h {
            for x in room.x..room.x + room.w {
                map.tiles[y][x] = Tile::Floor;
            }
        }
    }

    for i in 1..rooms.len() {
        if let Some(p) = rooms[i].parent {
            let (px, py) = rooms[p].center();
            let (cx, cy) = rooms[i].center();
            carve_corridor(&mut map, px, py, cx, cy, &mut rng);
        }
    }

    // Stairs in the deepest leaf room
    let max_depth = rooms.iter().map(|r| r.depth).max().unwrap_or(0);
    let stair_rooms: Vec<usize> = rooms.iter().enumerate()
        .filter(|(_, r)| r.children.is_empty() && r.depth == max_depth)
        .map(|(i, _)| i)
        .collect();

    if let Some(&si) = stair_rooms.first() {
        let (sx, sy) = rooms[si].center();
        map.tiles[sy][sx] = Tile::StairsDown;
    }

    map.start_pos = rooms[0].center();
    map.rooms     = rooms;
    map
}

fn carve_corridor(
    map: &mut Map,
    x1: usize, y1: usize,
    x2: usize, y2: usize,
    rng: &mut impl Rng,
) {
    if rng.gen_bool(0.5) {
        carve_h(map, x1, x2, y1);
        carve_v(map, y1, y2, x2);
    } else {
        carve_v(map, y1, y2, x1);
        carve_h(map, x1, x2, y2);
    }
}

fn carve_h(map: &mut Map, x1: usize, x2: usize, y: usize) {
    let (lo, hi) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
    for x in lo..=hi {
        if y < MAP_HEIGHT && x < MAP_WIDTH && map.tiles[y][x] == Tile::Wall {
            map.tiles[y][x] = Tile::Corridor;
        }
    }
}

fn carve_v(map: &mut Map, y1: usize, y2: usize, x: usize) {
    let (lo, hi) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
    for y in lo..=hi {
        if y < MAP_HEIGHT && x < MAP_WIDTH && map.tiles[y][x] == Tile::Wall {
            map.tiles[y][x] = Tile::Corridor;
        }
    }
}
