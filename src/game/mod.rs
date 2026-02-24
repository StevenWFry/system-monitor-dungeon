pub mod combat;
pub mod enemy;
pub mod map;
pub mod player;

use map::{Map, Tile};
use player::Player;
use enemy::Enemy;
use combat::CombatAction;

use rand::Rng;

// ── Game mode ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum GameMode {
    MainMenu,
    Exploring,
    Combat,
    Dead,
    Victory,
}

// ── Server biome ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum Biome {
    WebServer,
    DatabaseServer,
    BareMetal,
    MessageQueue,
}

impl Biome {
    pub fn name(&self) -> &'static str {
        match self {
            Biome::WebServer      => "web_server",
            Biome::DatabaseServer => "db_server",
            Biome::BareMetal      => "bare_metal",
            Biome::MessageQueue   => "msg_queue",
        }
    }

    pub fn random() -> Self {
        match rand::thread_rng().gen_range(0..4) {
            0 => Biome::WebServer,
            1 => Biome::DatabaseServer,
            2 => Biome::BareMetal,
            _ => Biome::MessageQueue,
        }
    }
}

// ── Top-level game state ──────────────────────────────────────────────────────

pub struct GameState {
    pub mode:              GameMode,
    pub map:               Map,
    pub player:            Player,
    pub enemies:           Vec<Enemy>,
    pub log:               Vec<String>,
    pub floor:             u32,
    pub biome:             Biome,
    pub active_enemy_idx:  Option<usize>,
    pub turn:              u64,
    pub viewport_offset:   (i32, i32),
}

impl GameState {
    pub fn new() -> Self {
        Self {
            mode:             GameMode::MainMenu,
            map:              Map::empty(),
            player:           Player::new(),
            enemies:          Vec::new(),
            log:              Vec::new(),
            floor:            0,
            biome:            Biome::WebServer,
            active_enemy_idx: None,
            turn:             0,
            viewport_offset:  (0, 0),
        }
    }

    pub fn start_game(&mut self) {
        self.floor  = 1;
        self.biome  = Biome::random();
        self.player = Player::new();
        self.generate_floor();
        self.mode = GameMode::Exploring;
        self.push_log(format!("$ ssh root@corrupted-server-{}", self.floor));
        self.push_log(format!("Connected to {} environment.", self.biome.name()));
        self.push_log("WARNING: Anomalous processes detected.".to_string());
    }

    pub fn next_floor(&mut self) {
        self.floor += 1;
        self.biome  = Biome::random();
        self.generate_floor();
        self.mode = GameMode::Exploring;
        self.push_log(format!("$ cd /proc/floor_{}", self.floor));
        self.push_log(format!("Entering {} environment...", self.biome.name()));
    }

    fn generate_floor(&mut self) {
        self.map     = map::generate_floor(&self.biome, self.floor);
        self.enemies = enemy::spawn_enemies(&self.map, &self.biome, self.floor);
        self.player.pos = self.map.start_pos;
        self.center_viewport();
    }

    // ── Player actions ────────────────────────────────────────────────────────

    pub fn move_player(&mut self, dx: i32, dy: i32) {
        let nx = self.player.pos.0 as i32 + dx;
        let ny = self.player.pos.1 as i32 + dy;
        if nx < 0 || ny < 0 { return; }
        let (nx, ny) = (nx as usize, ny as usize);

        // Bump into enemy → enter combat
        if let Some(idx) = self.enemies.iter().position(|e| e.alive && e.pos == (nx, ny)) {
            self.start_combat(idx);
            return;
        }

        if !self.map.is_walkable(nx, ny) { return; }

        self.player.pos = (nx, ny);
        self.turn += 1;
        self.tick_enemies();
        self.player.tick();
        self.check_player_death("CPU overloaded to 0%");

        // Stepped on stairs?
        if self.map.tiles[ny][nx] == Tile::StairsDown {
            self.mode = GameMode::Victory;
            self.push_log("Found pathway to next process level!".to_string());
            self.push_log("[Press ENTER or > to descend]".to_string());
        }

        self.center_viewport();
    }

    pub fn wait_turn(&mut self) {
        self.turn += 1;
        self.tick_enemies();
        self.player.tick();
        self.check_player_death("CPU overloaded to 0%");
    }

    pub fn descend(&mut self) {
        let (px, py) = self.player.pos;
        if self.map.tiles[py][px] == Tile::StairsDown {
            self.next_floor();
        } else {
            self.push_log("$ # No pathway here.".to_string());
        }
    }

    // ── Combat ────────────────────────────────────────────────────────────────

    fn start_combat(&mut self, idx: usize) {
        self.active_enemy_idx = Some(idx);
        self.mode = GameMode::Combat;
        // Extract data before mutably borrowing self for push_log
        let (pid, stat, cpu_pct, mem_mb, name) = {
            let e = &self.enemies[idx];
            (e.pid, e.kind.stat_code(), e.cpu_pct, e.memory_mb, e.name.clone())
        };
        self.push_log(format!("$ ps -p {} -o pid,stat,pcpu,pmem,comm", pid));
        self.push_log(format!(
            "  {:>5} {:4} {:>5} {:>5} {}",
            pid, stat,
            format!("{:.1}", cpu_pct),
            format!("{:.1}", mem_mb as f32 / 10.24),
            name
        ));
        self.push_log("# Hostile process detected! Choose your action.".to_string());
    }

    pub fn combat_action(&mut self, action: CombatAction) {
        let Some(idx) = self.active_enemy_idx else {
            self.mode = GameMode::Exploring;
            return;
        };

        // Resolve – borrow enemy immutably then drop before mutating
        let (player_dmg, log_lines, cost) = {
            let e = &self.enemies[idx];
            combat::resolve(action, &self.player, e)
        };

        // Check resource cost
        if self.player.memory < cost.memory_cost {
            self.push_log("! Insufficient memory for that command.".to_string());
            return;
        }
        self.player.memory   = self.player.memory.saturating_sub(cost.memory_cost);
        self.player.fd_used  = (self.player.fd_used + cost.fd_cost).min(self.player.fd_max);

        for line in log_lines { self.push_log(line); }

        // Apply damage and collect results
        let (enemy_died, cpu_gain, mem_gain, counter_dmg, ename) = {
            let e = &mut self.enemies[idx];
            let cpu_gain    = e.cpu_gain();
            let mem_gain    = e.memory_gain();
            let counter_dmg = e.attack_power();
            let ename       = e.name.clone();
            if e.cpu_pct <= player_dmg {
                e.cpu_pct = 0;
                e.alive   = false;
                (true, cpu_gain, mem_gain, 0u8, ename)
            } else {
                e.cpu_pct -= player_dmg;
                (false, 0, 0, counter_dmg, ename)
            }
        };

        if enemy_died {
            self.player.cpu    = (self.player.cpu + cpu_gain).min(100);
            self.player.memory = (self.player.memory + mem_gain).min(self.player.max_memory);
            self.player.kills += 1;
            self.push_log(format!("[{}] Terminated", ename));
            self.push_log(format!("$ # Reclaimed +{}% CPU, +{}MB memory", cpu_gain, mem_gain));
            self.mode             = GameMode::Exploring;
            self.active_enemy_idx = None;
        } else {
            self.player.take_damage(counter_dmg);
            self.push_log(format!("! {} counter-attacked: -{} CPU", ename, counter_dmg));
        }

        self.check_player_death("process terminated in combat");
    }

    pub fn flee_combat(&mut self) {
        self.mode             = GameMode::Exploring;
        self.active_enemy_idx = None;
        // Fleeing costs CPU
        self.player.take_damage(8);
        self.push_log("$ # Fled — took 8 CPU damage.".to_string());
        self.center_viewport();
    }

    // ── Internals ─────────────────────────────────────────────────────────────

    fn tick_enemies(&mut self) {
        let player_pos = self.player.pos;
        let mut total_dmg: u8 = 0;
        let mut attacker: String = String::new();

        for i in 0..self.enemies.len() {
            if !self.enemies[i].alive { continue; }

            let epos = self.enemies[i].pos;
            if manhattan(epos, player_pos) > 10 { continue; }

            let dx = player_pos.0 as i32 - epos.0 as i32;
            let dy = player_pos.1 as i32 - epos.1 as i32;
            let nx = (epos.0 as i32 + dx.signum()) as usize;
            let ny = (epos.1 as i32 + dy.signum()) as usize;

            if !self.map.is_walkable(nx, ny) { continue; }

            // Is the target cell occupied by another enemy?
            let blocked = self.enemies.iter().enumerate()
                .any(|(j, e)| j != i && e.alive && e.pos == (nx, ny));
            if blocked { continue; }

            if (nx, ny) == player_pos {
                let dmg = self.enemies[i].attack_power();
                total_dmg = total_dmg.saturating_add(dmg);
                attacker  = self.enemies[i].name.clone();
            } else {
                self.enemies[i].pos = (nx, ny);
            }
        }

        if total_dmg > 0 {
            self.player.take_damage(total_dmg);
            self.push_log(format!("! {} attacked: -{} CPU", attacker, total_dmg));
        }
    }

    fn check_player_death(&mut self, reason: &str) {
        if self.player.cpu == 0 {
            self.mode = GameMode::Dead;
            self.push_log(format!("FATAL: Process terminated — {}", reason));
            self.push_log(format!("Processes killed: {} | Floors survived: {}", self.player.kills, self.floor));
            self.push_log("[r] Reboot Server  [q] Shutdown".to_string());
        }
    }

    pub fn push_log(&mut self, msg: String) {
        self.log.push(msg);
        if self.log.len() > 200 {
            self.log.remove(0);
        }
    }

    fn center_viewport(&mut self) {
        let (px, py) = self.player.pos;
        self.viewport_offset = (px as i32 - 35, py as i32 - 16);
    }
}

fn manhattan(a: (usize, usize), b: (usize, usize)) -> usize {
    a.0.abs_diff(b.0) + a.1.abs_diff(b.1)
}
