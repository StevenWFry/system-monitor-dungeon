pub struct Player {
    pub pos:        (usize, usize),
    pub pid:        u32,
    /// Health analogue — CPU% headroom (0 = dead)
    pub cpu:        u8,
    pub max_cpu:    u8,
    /// Mana / stamina — megabytes of free memory
    pub memory:     u32,
    pub max_memory: u32,
    /// Open file descriptors used by active "commands"
    pub fd_used:    u8,
    pub fd_max:     u8,
    /// Total rogue processes killed
    pub kills:      u32,
    /// Turns survived
    pub uptime:     u64,
}

impl Player {
    pub fn new() -> Self {
        Player {
            pos:        (1, 1),
            pid:        1337,
            cpu:        100,
            max_cpu:    100,
            memory:     512,
            max_memory: 512,
            fd_used:    0,
            fd_max:     64,
            kills:      0,
            uptime:     0,
        }
    }

    pub fn take_damage(&mut self, dmg: u8) {
        self.cpu = self.cpu.saturating_sub(dmg);
    }

    /// Called once per turn for passive effects.
    pub fn tick(&mut self) {
        self.uptime += 1;
        // Slow memory recovery — garbage collection metaphor
        if self.uptime % 8 == 0 && self.memory < self.max_memory {
            self.memory = (self.memory + 12).min(self.max_memory);
        }
        // Slow CPU recovery
        if self.uptime % 15 == 0 && self.cpu < self.max_cpu {
            self.cpu = (self.cpu + 1).min(self.max_cpu);
        }
    }

    pub fn is_alive(&self) -> bool {
        self.cpu > 0
    }
}
