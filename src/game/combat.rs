use crate::game::player::Player;
use crate::game::enemy::Enemy;

// ── Action menu ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum CombatAction {
    /// kill -15 — polite, moderate damage
    Kill15,
    /// kill -9  — forceful, high damage, higher cost
    Kill9,
    /// nice +19 — lowers priority, small damage but cheap
    Nice,
    /// grep — analyzes process, moderate damage + diagnostic
    Grep,
    /// strace — attaches and freezes, skips enemy counter, high cost
    Strace,
}

pub struct ActionCost {
    pub memory_cost: u32,
    pub fd_cost:     u8,
}

// ── Resolution ────────────────────────────────────────────────────────────────

/// Returns `(damage_to_enemy, log_lines, resource_cost)`.
/// Counter-attack is handled by the caller after this returns.
pub fn resolve(
    action:  CombatAction,
    _player:  &Player,
    enemy:   &Enemy,
) -> (u8, Vec<String>, ActionCost) {
    match action {
        CombatAction::Kill15 => {
            let dmg = 20u8;
            let log = vec![
                format!("$ kill -15 {}", enemy.pid),
                format!("Sending SIGTERM to {}...", enemy.name),
                format!("  {} CPU reduced by {}%", enemy.pid, dmg),
            ];
            (dmg, log, ActionCost { memory_cost: 10, fd_cost: 1 })
        }

        CombatAction::Kill9 => {
            let dmg = 45u8;
            let log = vec![
                format!("$ kill -9 {}", enemy.pid),
                format!("Sending SIGKILL to {}({})...", enemy.name, enemy.pid),
                format!("  [{}]: Forced termination (-{}%)", enemy.pid, dmg),
            ];
            (dmg, log, ActionCost { memory_cost: 30, fd_cost: 2 })
        }

        CombatAction::Nice => {
            let dmg = 10u8;
            let log = vec![
                format!("$ renice +19 -p {}", enemy.pid),
                format!("  {} priority downgraded to 19", enemy.name),
                format!("  Process slowed: -{} CPU", dmg),
            ];
            (dmg, log, ActionCost { memory_cost: 5, fd_cost: 0 })
        }

        CombatAction::Grep => {
            let dmg = 18u8;
            let log = vec![
                format!("$ grep -r 'vulnerability' /proc/{}/", enemy.pid),
                format!(
                    "  /proc/{}/mem:0x{:08x}: buffer overflow detected",
                    enemy.pid,
                    0xdeadbeef_u32
                ),
                format!("  Exploiting weakness: -{} CPU", dmg),
            ];
            (dmg, log, ActionCost { memory_cost: 15, fd_cost: 1 })
        }

        CombatAction::Strace => {
            // High cost, but the enemy doesn't counter-attack this turn
            // (caller checks enemy_dmg which we signal via 0 counter in combat_action)
            let dmg = 12u8;
            let log = vec![
                format!("$ strace -p {}", enemy.pid),
                format!(
                    "  strace: attach: ptrace(PTRACE_SEIZE, {}): success",
                    enemy.pid
                ),
                format!("  Process frozen — dealing {} damage", dmg),
                "  [Enemy skip turn]".to_string(),
            ];
            (dmg, log, ActionCost { memory_cost: 25, fd_cost: 2 })
        }
    }
}

// ── Helpers for UI ────────────────────────────────────────────────────────────

pub struct ActionInfo {
    pub key:    &'static str,
    pub label:  &'static str,
    pub damage: &'static str,
    pub cost:   &'static str,
}

pub const ACTIONS: &[ActionInfo] = &[
    ActionInfo { key: "k", label: "kill -15",  damage: "20", cost: "10MB  1FD" },
    ActionInfo { key: "K", label: "kill -9",   damage: "45", cost: "30MB  2FD" },
    ActionInfo { key: "n", label: "nice +19",  damage: "10", cost: " 5MB  0FD" },
    ActionInfo { key: "g", label: "grep",      damage: "18", cost: "15MB  1FD" },
    ActionInfo { key: "s", label: "strace",    damage: "12", cost: "25MB  2FD (no counter)" },
    ActionInfo { key: "ESC", label: "flee",    damage: "-",  cost: "-8 CPU"    },
];
