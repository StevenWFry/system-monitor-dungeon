use rand::Rng;
use crate::game::{Biome, map::Map};

// ── Enemy kind ────────────────────────────────────────────────────────────────

#[derive(Clone, Debug, PartialEq)]
pub enum EnemyKind {
    /// Zombie (Z) — already dead but consuming CPU, easy
    Zombie,
    /// Fork bomb fragment (f) — fast attacker, low HP
    ForkBomb,
    /// Rogue daemon (D) — tough, background aggressor
    Daemon,
    /// Memory leak (M) — drains player memory each round
    MemLeak,
    /// OOM Killer (O) — floor boss, high damage
    OomKiller,
    /// Rootkit (R) — mini-boss, stealthy, hits hard
    Rootkit,
}

impl EnemyKind {
    pub fn symbol(&self) -> char {
        match self {
            EnemyKind::Zombie    => 'Z',
            EnemyKind::ForkBomb  => 'f',
            EnemyKind::Daemon    => 'D',
            EnemyKind::MemLeak   => 'M',
            EnemyKind::OomKiller => 'O',
            EnemyKind::Rootkit   => 'R',
        }
    }

    /// ps STAT column
    pub fn stat_code(&self) -> &'static str {
        match self {
            EnemyKind::Zombie    => "Z",
            EnemyKind::ForkBomb  => "R+",
            EnemyKind::Daemon    => "Ss",
            EnemyKind::MemLeak   => "S+",
            EnemyKind::OomKiller => "D+",
            EnemyKind::Rootkit   => "Z+",
        }
    }

    pub fn base_cpu(&self) -> u8 {
        match self {
            EnemyKind::Zombie    => 18,
            EnemyKind::ForkBomb  => 12,
            EnemyKind::Daemon    => 45,
            EnemyKind::MemLeak   => 30,
            EnemyKind::OomKiller => 90,
            EnemyKind::Rootkit   => 65,
        }
    }

    pub fn base_attack(&self) -> u8 {
        match self {
            EnemyKind::Zombie    => 5,
            EnemyKind::ForkBomb  => 10,
            EnemyKind::Daemon    => 8,
            EnemyKind::MemLeak   => 4,
            EnemyKind::OomKiller => 22,
            EnemyKind::Rootkit   => 14,
        }
    }

    pub fn is_boss(&self) -> bool {
        matches!(self, EnemyKind::OomKiller | EnemyKind::Rootkit)
    }
}

// ── Enemy ─────────────────────────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct Enemy {
    pub pos:       (usize, usize),
    pub pid:       u32,
    pub kind:      EnemyKind,
    pub name:      String,
    pub cpu_pct:   u8,   // current HP as CPU%
    pub max_cpu:   u8,
    pub memory_mb: u32,
    pub alive:     bool,
}

impl Enemy {
    pub fn new(pos: (usize, usize), kind: EnemyKind, biome: &Biome, floor: u32) -> Self {
        let mut rng   = rand::thread_rng();
        let pid       = rng.gen_range(1000..65535u32);
        let scale     = 1 + floor / 3;
        let base      = kind.base_cpu();
        let cpu       = ((base as u32).saturating_mul(scale).min(95)) as u8;
        let name      = pick_name(&kind, biome, &mut rng);
        Enemy {
            pos,
            pid,
            name,
            cpu_pct:   cpu,
            max_cpu:   cpu,
            memory_mb: rng.gen_range(64..512),
            alive:     true,
            kind,
        }
    }

    pub fn attack_power(&self) -> u8 {
        self.kind.base_attack()
    }

    /// CPU points returned to player on kill
    pub fn cpu_gain(&self) -> u8 {
        match self.kind {
            EnemyKind::Zombie    => 6,
            EnemyKind::ForkBomb  => 4,
            EnemyKind::Daemon    => 12,
            EnemyKind::MemLeak   => 8,
            EnemyKind::OomKiller => 28,
            EnemyKind::Rootkit   => 18,
        }
    }

    /// Memory reclaimed on kill
    pub fn memory_gain(&self) -> u32 {
        self.memory_mb / 4
    }
}

fn pick_name(kind: &EnemyKind, biome: &Biome, rng: &mut impl Rng) -> String {
    let pool: &[&str] = match kind {
        EnemyKind::Zombie => match biome {
            Biome::WebServer      => &["zombie_worker", "dead_nginx",  "hung_php"   ],
            Biome::DatabaseServer => &["zombie_query",  "dead_conn",   "hung_lock"  ],
            Biome::BareMetal      => &["zombie_kthread","dead_irqd",   "hung_wq"    ],
            Biome::MessageQueue   => &["zombie_cons",   "dead_broker", "hung_offset"],
        },
        EnemyKind::ForkBomb => &[":(){ :|:& };:", "fork_flood", "spawn_storm", "fork_chain"],
        EnemyKind::Daemon => match biome {
            Biome::WebServer      => &["rogue_httpd",  "bad_proxy",   "evil_vhost" ],
            Biome::DatabaseServer => &["corrupt_pg",   "rogue_repl",  "evil_bgw"   ],
            Biome::BareMetal      => &["rogue_kworker","bad_sched",   "evil_irq"   ],
            Biome::MessageQueue   => &["rogue_broker", "bad_consumer","evil_topic" ],
        },
        EnemyKind::MemLeak   => &["mem_vampire",  "heap_ghost",  "leak_daemon", "slab_bloat"],
        EnemyKind::OomKiller => &["OOM_REAPER",   "KILL_9_ALL",  "MEMKILLER",   "oom_invader"],
        EnemyKind::Rootkit   => &["r00tkit",      "hidden_proc", "stealth_d",   "ghost_pid" ],
    };
    pool[rng.gen_range(0..pool.len())].to_string()
}

// ── Spawning ──────────────────────────────────────────────────────────────────

pub fn spawn_enemies(map: &Map, biome: &Biome, floor: u32) -> Vec<Enemy> {
    let mut rng     = rand::thread_rng();
    let mut enemies = Vec::new();
    if map.rooms.len() < 2 { return enemies; }

    let max_depth = map.rooms.iter().map(|r| r.depth).max().unwrap_or(0);

    for i in 1..map.rooms.len() {
        let room  = &map.rooms[i];
        let depth = room.depth;
        let (cx, cy) = room.center();

        // Boss in deepest leaf
        let is_boss_room =
            room.children.is_empty() && depth == max_depth;

        let kind = if is_boss_room {
            EnemyKind::OomKiller
        } else {
            match (depth, rng.gen_range(0u32..4)) {
                (1, _)    => EnemyKind::Zombie,
                (2, 0)    => EnemyKind::ForkBomb,
                (2, _)    => EnemyKind::Daemon,
                (3, 0)    => EnemyKind::MemLeak,
                (3, _)    => EnemyKind::Daemon,
                (_, 0)    => EnemyKind::Rootkit,
                _         => EnemyKind::MemLeak,
            }
        };

        // Slight positional jitter within the room
        let ex = (cx as i32 + rng.gen_range(-1..=1))
            .clamp(room.x as i32 + 1, (room.x + room.w - 2) as i32) as usize;
        let ey = (cy as i32 + rng.gen_range(-1..=1))
            .clamp(room.y as i32 + 1, (room.y + room.h - 2) as i32) as usize;

        enemies.push(Enemy::new((ex, ey), kind, biome, floor));
    }

    enemies
}
