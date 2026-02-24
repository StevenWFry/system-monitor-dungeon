use crossterm::event::KeyCode;
use crate::game::{GameState, GameMode};
use crate::game::combat::CombatAction;

pub struct App {
    pub game: GameState,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            game: GameState::new(),
            should_quit: false,
        }
    }

    pub fn handle_key(&mut self, key: KeyCode) {
        match self.game.mode {
            GameMode::MainMenu => self.handle_menu_key(key),
            GameMode::Exploring => self.handle_explore_key(key),
            GameMode::Combat => self.handle_combat_key(key),
            GameMode::Dead => self.handle_dead_key(key),
            GameMode::Victory => self.handle_victory_key(key),
        }
    }

    fn handle_menu_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter | KeyCode::Char(' ') => self.game.start_game(),
            KeyCode::Char('q') => self.should_quit = true,
            _ => {}
        }
    }

    fn handle_explore_key(&mut self, key: KeyCode) {
        match key {
            // Cardinal movement — vim keys and arrows
            KeyCode::Char('h') | KeyCode::Left  => self.game.move_player(-1,  0),
            KeyCode::Char('j') | KeyCode::Down  => self.game.move_player( 0,  1),
            KeyCode::Char('k') | KeyCode::Up    => self.game.move_player( 0, -1),
            KeyCode::Char('l') | KeyCode::Right => self.game.move_player( 1,  0),
            // Diagonals
            KeyCode::Char('y') => self.game.move_player(-1, -1),
            KeyCode::Char('u') => self.game.move_player( 1, -1),
            KeyCode::Char('b') => self.game.move_player(-1,  1),
            KeyCode::Char('n') => self.game.move_player( 1,  1),
            // Wait a turn
            KeyCode::Char('.') => self.game.wait_turn(),
            // Descend stairs
            KeyCode::Char('>') => self.game.descend(),
            KeyCode::Char('q') => self.should_quit = true,
            _ => {}
        }
    }

    fn handle_combat_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Char('k') => self.game.combat_action(CombatAction::Kill15),
            KeyCode::Char('K') => self.game.combat_action(CombatAction::Kill9),
            KeyCode::Char('n') => self.game.combat_action(CombatAction::Nice),
            KeyCode::Char('g') => self.game.combat_action(CombatAction::Grep),
            KeyCode::Char('s') => self.game.combat_action(CombatAction::Strace),
            KeyCode::Esc       => self.game.flee_combat(),
            _ => {}
        }
    }

    fn handle_dead_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter | KeyCode::Char('r') => {
                self.game = GameState::new();
                self.game.start_game();
            }
            KeyCode::Char('q') => self.should_quit = true,
            _ => {}
        }
    }

    fn handle_victory_key(&mut self, key: KeyCode) {
        match key {
            KeyCode::Enter | KeyCode::Char('>') => self.game.next_floor(),
            KeyCode::Char('q') => self.should_quit = true,
            _ => {}
        }
    }
}
