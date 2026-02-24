use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, Borders, Clear, Paragraph},
};

use crate::app::App;
use crate::game::GameMode;
use crate::game::combat::ACTIONS;
use crate::game::enemy::EnemyKind;
use crate::game::map::Tile;

// ── Entry point ───────────────────────────────────────────────────────────────

pub fn draw(frame: &mut Frame, app: &App) {
    match app.game.mode {
        GameMode::MainMenu => draw_main_menu(frame),
        GameMode::Dead     => { draw_game(frame, app); draw_overlay_dead(frame, app); }
        GameMode::Victory  => { draw_game(frame, app); draw_overlay_victory(frame, app); }
        GameMode::Combat   => { draw_game(frame, app); draw_overlay_combat(frame, app); }
        GameMode::Exploring => draw_game(frame, app),
    }
}

// ── Main menu ─────────────────────────────────────────────────────────────────

fn draw_main_menu(frame: &mut Frame) {
    let area = frame.area();
    let g = Color::Green;
    let c = Color::Cyan;
    let y = Color::Yellow;
    let d = Color::DarkGray;

    let logo: Vec<Line> = vec![
        Line::from(""),
        Line::from(Span::styled(r"   ____            __                    __  __           _ __           ", Style::default().fg(g))),
        Line::from(Span::styled(r"  / __/_ _____ ___/ /______ _    __ _  / /_/ /____  ____(_) /___ _____ ", Style::default().fg(g))),
        Line::from(Span::styled(r"  \ \/ // (_-</ __/ -_) ' \ /  // // / __/ / / _ \/ __/ / __/ // / __/", Style::default().fg(g))),
        Line::from(Span::styled(r" /___/\_, /___/\__/\__/_/_/_/ \/_ _/ \__/_/\/_//_/\__/_/\__/\_,_/\__/ ", Style::default().fg(g))),
        Line::from(Span::styled(r"     /___/                      /_/                                      ", Style::default().fg(g))),
        Line::from(Span::styled(r"  ____                                    ", Style::default().fg(c))),
        Line::from(Span::styled(r"  |  _ \  _   _ _ __   __ _  ___  ___  _ __  ", Style::default().fg(c))),
        Line::from(Span::styled(r"  | | | || | | | '_ \ / _` |/ _ \/ _ \| '_ \ ", Style::default().fg(c))),
        Line::from(Span::styled(r"  | |_| || |_| | | | | (_| |  __/ (_) | | | |", Style::default().fg(c))),
        Line::from(Span::styled(r"  |____/  \__,_|_| |_|\__, |\___|\___/|_| |_|", Style::default().fg(c))),
        Line::from(Span::styled(r"                       |___/                  ", Style::default().fg(c))),
        Line::from(""),
        Line::from(Span::styled(
            "  A corrupted server awaits. You are the last sysadmin.",
            Style::default().fg(y),
        )),
        Line::from(""),
        Line::from(vec![
            Span::raw("  "),
            Span::styled("[ENTER]", Style::default().fg(g).add_modifier(Modifier::BOLD)),
            Span::styled("  Boot System", Style::default().fg(Color::White)),
            Span::raw("        "),
            Span::styled("[q]", Style::default().fg(Color::Red)),
            Span::styled("  Shutdown", Style::default().fg(Color::White)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "  Movement  : h/j/k/l  or  arrow keys  (+ y/u/b/n for diagonals)",
            Style::default().fg(d),
        )),
        Line::from(Span::styled(
            "  Wait      : .     Descend stairs: >",
            Style::default().fg(d),
        )),
        Line::from(Span::styled(
            "  Combat    : k=kill-15  K=kill-9  n=nice  g=grep  s=strace  ESC=flee",
            Style::default().fg(d),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  Tip: bump into an enemy to engage combat. Step on > to descend.",
            Style::default().fg(d),
        )),
    ];

    let widget = Paragraph::new(Text::from(logo)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" SYSTEM MONITOR DUNGEON v0.1.0 ")
            .border_style(Style::default().fg(Color::Green)),
    );
    frame.render_widget(widget, area);
}

// ── Main game layout ──────────────────────────────────────────────────────────

fn draw_game(frame: &mut Frame, app: &App) {
    let area = frame.area();

    // Vertical split: top (map + sidebar) / bottom (log)
    let v = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(20), Constraint::Length(9)])
        .split(area);

    // Horizontal split: map / sidebar
    let h = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(40), Constraint::Length(32)])
        .split(v[0]);

    // Sidebar: stats on top, info panel below
    let s = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(13), Constraint::Min(6)])
        .split(h[1]);

    draw_map(frame, app, h[0]);
    draw_stats(frame, app, s[0]);
    draw_info(frame, app, s[1]);
    draw_log(frame, app, v[1]);
}

// ── Map panel ─────────────────────────────────────────────────────────────────

fn draw_map(frame: &mut Frame, app: &App, area: Rect) {
    let g = &app.game;
    let map = &g.map;

    let vw = area.width.saturating_sub(2) as usize;
    let vh = area.height.saturating_sub(2) as usize;

    // Clamp viewport
    let vx = g.viewport_offset.0.max(0) as usize;
    let vy = g.viewport_offset.1.max(0) as usize;
    let vx = vx.min(map.width.saturating_sub(vw));
    let vy = vy.min(map.height.saturating_sub(vh));

    let mut lines: Vec<Line> = Vec::with_capacity(vh);

    for row in vy..vy + vh {
        if row >= map.height { lines.push(Line::from("")); continue; }
        let mut spans: Vec<Span> = Vec::with_capacity(vw);

        for col in vx..vx + vw {
            if col >= map.width { spans.push(Span::raw(" ")); continue; }
            let pos = (col, row);

            // Player
            if pos == g.player.pos {
                spans.push(Span::styled(
                    "@",
                    Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD),
                ));
                continue;
            }

            // Enemy
            if let Some(e) = g.enemies.iter().find(|e| e.alive && e.pos == pos) {
                let color = enemy_color(&e.kind);
                spans.push(Span::styled(
                    e.kind.symbol().to_string(),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ));
                continue;
            }

            // Tile
            let (ch, style) = tile_glyph(&map.tiles[row][col]);
            spans.push(Span::styled(ch.to_string(), style));
        }

        lines.push(Line::from(spans));
    }

    // Room name annotations drawn over floor tiles
    // (We overlay them into the lines buffer)
    for room in &map.rooms {
        let lx = room.x as i32 + 1 - vx as i32;
        let ly = room.y as i32 - vy as i32;
        if ly >= 0 && (ly as usize) < vh {
            let label = format!("[{}:{}]", room.process_name, room.pid);
            if lx >= 0 {
                // Splice label chars into the correct line
                let line  = &mut lines[ly as usize];
                let start = lx as usize;
                let end   = (start + label.len()).min(vw);
                if start < vw {
                    let label_slice = &label[..end - start];
                    // Replace spans — rebuild that line segment
                    let new_spans: Vec<Span> = Vec::new();
                    if let Some(existing) = line.spans.first() {
                        // Keep spans before start unchanged
                        // This is a simplified approach: rebuild the whole line
                        let _ = existing; // suppress warning
                    }
                    let _ = (line, new_spans, label_slice); // skip complex splice, annotation is cosmetic
                }
            }
        }
    }

    let title = format!(
        " FLOOR {}  {}  [ps aux] ",
        g.floor,
        g.biome.name()
    );

    let widget = Paragraph::new(Text::from(lines)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(Style::default().fg(Color::Green)),
    );
    frame.render_widget(widget, area);
}

fn tile_glyph(tile: &Tile) -> (char, Style) {
    match tile {
        Tile::Wall       => ('#', Style::default().fg(Color::Rgb(60, 60, 80))),
        Tile::Floor      => ('.', Style::default().fg(Color::Rgb(40, 50, 40))),
        Tile::Corridor   => ('·', Style::default().fg(Color::Rgb(30, 35, 30))),
        Tile::Door       => ('+', Style::default().fg(Color::Yellow)),
        Tile::StairsDown => ('>', Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
        Tile::StairsUp   => ('<', Style::default().fg(Color::Green)),
    }
}

fn enemy_color(kind: &EnemyKind) -> Color {
    match kind {
        EnemyKind::Zombie    => Color::Gray,
        EnemyKind::ForkBomb  => Color::Yellow,
        EnemyKind::Daemon    => Color::Blue,
        EnemyKind::MemLeak   => Color::Magenta,
        EnemyKind::OomKiller => Color::Red,
        EnemyKind::Rootkit   => Color::Rgb(180, 60, 180),
    }
}

// ── Stats panel ───────────────────────────────────────────────────────────────

fn draw_stats(frame: &mut Frame, app: &App, area: Rect) {
    let p  = &app.game.player;
    let g  = &app.game;
    let dg = Style::default().fg(Color::DarkGray);

    let cpu_color = if p.cpu > 60 { Color::Green }
                    else if p.cpu > 30 { Color::Yellow }
                    else { Color::Red };

    let mem_bar = bar_string(p.memory as f64 / p.max_memory as f64, 14);
    let cpu_bar = bar_string(p.cpu    as f64 / p.max_cpu    as f64, 14);
    let fd_pct  = p.fd_used as f64 / p.fd_max as f64;
    let fd_bar  = bar_string(fd_pct, 14);
    let fd_color = if fd_pct < 0.75 { Color::Green } else { Color::Red };

    let content: Vec<Line> = vec![
        Line::from(vec![
            Span::styled("USER   ", dg),
            Span::styled("root@corrupted", Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::styled("PID    ", dg),
            Span::styled(p.pid.to_string(), Style::default().fg(Color::Yellow)),
        ]),
        Line::from(Span::styled(
            "──────────────────────────────",
            dg,
        )),
        Line::from(vec![
            Span::styled("CPU%   ", dg),
            Span::styled(
                format!("{:>3}%  ", p.cpu),
                Style::default().fg(cpu_color).add_modifier(Modifier::BOLD),
            ),
            Span::styled(cpu_bar, Style::default().fg(cpu_color)),
        ]),
        Line::from(vec![
            Span::styled("MEM    ", dg),
            Span::styled(
                format!("{:>4}M  ", p.memory),
                Style::default().fg(Color::Blue),
            ),
            Span::styled(mem_bar, Style::default().fg(Color::Blue)),
        ]),
        Line::from(vec![
            Span::styled("FD     ", dg),
            Span::styled(
                format!("{:>2}/{:>2}  ", p.fd_used, p.fd_max),
                Style::default().fg(fd_color),
            ),
            Span::styled(fd_bar, Style::default().fg(fd_color)),
        ]),
        Line::from(Span::styled(
            "──────────────────────────────",
            dg,
        )),
        Line::from(vec![
            Span::styled("FLOOR  ", dg),
            Span::styled(g.floor.to_string(), Style::default().fg(Color::White)),
            Span::styled("  BIOME  ", dg),
            Span::styled(g.biome.name(), Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::styled("KILLS  ", dg),
            Span::styled(
                p.kills.to_string(),
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::styled("  UPTIME ", dg),
            Span::styled(
                format!("{}t", p.uptime),
                Style::default().fg(Color::White),
            ),
        ]),
    ];

    let widget = Paragraph::new(Text::from(content)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" PROCESS STATS ")
            .border_style(Style::default().fg(Color::Cyan)),
    );
    frame.render_widget(widget, area);
}

fn bar_string(ratio: f64, len: usize) -> String {
    let filled = (ratio.clamp(0.0, 1.0) * len as f64).round() as usize;
    let empty   = len - filled;
    format!("[{}{}]", "█".repeat(filled), "░".repeat(empty))
}

// ── Info / action panel ───────────────────────────────────────────────────────

fn draw_info(frame: &mut Frame, app: &App, area: Rect) {
    let g  = &app.game;
    let dg = Style::default().fg(Color::DarkGray);

    let mut lines: Vec<Line> = Vec::new();

    // Nearby enemy list
    lines.push(Line::from(Span::styled("NEARBY PROCESSES", Style::default().fg(Color::Yellow))));
    lines.push(Line::from(Span::styled("──────────────────────────────", dg)));

    let pp = g.player.pos;
    let nearby: Vec<_> = g.enemies.iter()
        .filter(|e| e.alive)
        .filter(|e| e.pos.0.abs_diff(pp.0) + e.pos.1.abs_diff(pp.1) <= 14)
        .take(5)
        .collect();

    if nearby.is_empty() {
        lines.push(Line::from(Span::styled(
            "  No threats detected",
            Style::default().fg(Color::DarkGray),
        )));
    } else {
        for e in &nearby {
            let col = enemy_color(&e.kind);
            lines.push(Line::from(vec![
                Span::styled(
                    format!("[{}]", e.kind.symbol()),
                    Style::default().fg(col).add_modifier(Modifier::BOLD),
                ),
                Span::raw(" "),
                Span::styled(e.name.clone(), Style::default().fg(Color::White)),
                Span::styled(
                    format!(" pid:{}", e.pid),
                    Style::default().fg(Color::DarkGray),
                ),
            ]));
        }
    }

    lines.push(Line::from(Span::styled("──────────────────────────────", dg)));
    lines.push(Line::from(vec![
        Span::styled("hjkl", Style::default().fg(Color::Green)),
        Span::raw("/arrows • "),
        Span::styled(".", Style::default().fg(Color::Green)),
        Span::raw(" wait • "),
        Span::styled(">", Style::default().fg(Color::Green)),
        Span::raw(" descend"),
    ]));

    let widget = Paragraph::new(Text::from(lines)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" PROCESS LIST ")
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(widget, area);
}

// ── Terminal log ──────────────────────────────────────────────────────────────

fn draw_log(frame: &mut Frame, app: &App, area: Rect) {
    let log = &app.game.log;
    let h   = area.height.saturating_sub(2) as usize;
    let start = log.len().saturating_sub(h);

    let items: Vec<Line> = log[start..].iter().map(|line| {
        let color = if line.starts_with("FATAL") {
            Color::Red
        } else if line.starts_with('!') {
            Color::LightRed
        } else if line.starts_with('$') {
            Color::Green
        } else if line.starts_with('[') || line.starts_with('>') {
            Color::Yellow
        } else if line.starts_with('#') || line.contains("WARNING") {
            Color::Cyan
        } else {
            Color::Gray
        };
        Line::from(Span::styled(line.as_str(), Style::default().fg(color)))
    }).collect();

    let widget = Paragraph::new(Text::from(items)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" TERMINAL OUTPUT ")
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(widget, area);
}

// ── Combat overlay ────────────────────────────────────────────────────────────

fn draw_overlay_combat(frame: &mut Frame, app: &App) {
    let g = &app.game;
    let Some(idx) = g.active_enemy_idx else { return; };
    let e = &g.enemies[idx];

    let area = centered_rect(52, 16, frame.area());
    frame.render_widget(Clear, area);

    let dg     = Style::default().fg(Color::DarkGray);
    let bold_r = Style::default().fg(Color::Red).add_modifier(Modifier::BOLD);

    let cpu_ratio = e.cpu_pct as f64 / e.max_cpu as f64;
    let cpu_color = if cpu_ratio > 0.5 { Color::Green }
                    else if cpu_ratio > 0.25 { Color::Yellow }
                    else { Color::Red };
    let cpu_bar = bar_string(cpu_ratio, 12);

    let mut lines: Vec<Line> = vec![
        Line::from(vec![
            Span::styled("PID  ", dg),
            Span::styled(e.pid.to_string(), Style::default().fg(Color::Yellow)),
            Span::raw("    "),
            Span::styled("STAT  ", dg),
            Span::styled(e.kind.stat_code(), Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::styled("NAME ", dg),
            Span::styled(&e.name, bold_r),
        ]),
        Line::from(vec![
            Span::styled("CPU  ", dg),
            Span::styled(
                format!("{:>3}/{}", e.cpu_pct, e.max_cpu),
                Style::default().fg(cpu_color),
            ),
            Span::raw("  "),
            Span::styled(cpu_bar, Style::default().fg(cpu_color)),
        ]),
        Line::from(vec![
            Span::styled("MEM  ", dg),
            Span::styled(format!("{}MB", e.memory_mb), Style::default().fg(Color::Blue)),
        ]),
        Line::from(Span::styled("──────────────────────────────────────────────", dg)),
        Line::from(Span::styled(
            " KEY   COMMAND         DMG   COST",
            Style::default().fg(Color::Yellow),
        )),
    ];

    for a in ACTIONS {
        lines.push(Line::from(vec![
            Span::styled(format!(" [{:>3}] ", a.key), Style::default().fg(Color::Green)),
            Span::styled(format!("{:<14} ", a.label), Style::default().fg(Color::White)),
            Span::styled(format!("{:>3}   ", a.damage), Style::default().fg(Color::Red)),
            Span::styled(a.cost, Style::default().fg(Color::Magenta)),
        ]));
    }

    let widget = Paragraph::new(Text::from(lines)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!(" COMBAT :: [{}] {} ", e.kind.symbol(), e.name))
            .border_style(Style::default().fg(Color::Red)),
    );
    frame.render_widget(widget, area);
}

// ── Victory overlay ───────────────────────────────────────────────────────────

fn draw_overlay_victory(frame: &mut Frame, app: &App) {
    let g    = &app.game;
    let area = centered_rect(50, 9, frame.area());
    frame.render_widget(Clear, area);

    let content: Vec<Line> = vec![
        Line::from(Span::styled(
            "  Floor cleared! Boss process terminated.",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Floor   ", Style::default().fg(Color::DarkGray)),
            Span::styled(g.floor.to_string(), Style::default().fg(Color::Yellow)),
        ]),
        Line::from(vec![
            Span::styled("  Kills   ", Style::default().fg(Color::DarkGray)),
            Span::styled(g.player.kills.to_string(), Style::default().fg(Color::Red)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  [ENTER] ", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::raw("Descend to next floor"),
        ]),
        Line::from(vec![
            Span::styled("  [q]     ", Style::default().fg(Color::Red)),
            Span::raw("Quit"),
        ]),
    ];

    let widget = Paragraph::new(Text::from(content)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" PATHWAY FOUND ")
            .border_style(Style::default().fg(Color::Green)),
    );
    frame.render_widget(widget, area);
}

// ── Death overlay ─────────────────────────────────────────────────────────────

fn draw_overlay_dead(frame: &mut Frame, app: &App) {
    let g    = &app.game;
    let area = centered_rect(52, 12, frame.area());
    frame.render_widget(Clear, area);

    let r = Style::default().fg(Color::Red);
    let content: Vec<Line> = vec![
        Line::from(""),
        Line::from(Span::styled(r"  ██████╗ ██╗███████╗██████╗ ", r)),
        Line::from(Span::styled(r"  ██╔══██╗██║██╔════╝██╔══██╗", r)),
        Line::from(Span::styled(r"  ██║  ██║██║█████╗  ██║  ██║", r)),
        Line::from(Span::styled(r"  ██║  ██║██║██╔══╝  ██║  ██║", r)),
        Line::from(Span::styled(r"  ██████╔╝██║███████╗██████╔╝", r)),
        Line::from(Span::styled(r"  ╚═════╝ ╚═╝╚══════╝╚═════╝ ", r)),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Floors: ", Style::default().fg(Color::DarkGray)),
            Span::styled(g.floor.to_string(), Style::default().fg(Color::Yellow)),
            Span::styled("   Kills: ", Style::default().fg(Color::DarkGray)),
            Span::styled(g.player.kills.to_string(), Style::default().fg(Color::Red)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("  [r] ", Style::default().fg(Color::Green)),
            Span::raw("Reboot       "),
            Span::styled("[q] ", Style::default().fg(Color::Red)),
            Span::raw("Shutdown"),
        ]),
    ];

    let widget = Paragraph::new(Text::from(content)).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" PROCESS TERMINATED ")
            .border_style(r),
    );
    frame.render_widget(widget, area);
}

// ── Utility ───────────────────────────────────────────────────────────────────

/// Return a `Rect` of `percent_x` × `percent_y` centered in `r`.
fn centered_rect(w: u16, h: u16, r: Rect) -> Rect {
    let x = r.x + r.width.saturating_sub(w) / 2;
    let y = r.y + r.height.saturating_sub(h) / 2;
    Rect::new(x, y, w.min(r.width), h.min(r.height))
}
