use eframe::egui::{self, vec2, Align2, Color32, FontId, Key, Pos2, Rect, Rounding, Sense, Vec2};
use std::time::Instant;

const SURFACE: Color32 = Color32::from_rgb(20, 18, 24);
const ON_SURFACE: Color32 = Color32::from_rgb(230, 224, 233);
const NUM: Color32 = Color32::from_rgb(54, 52, 59);
const PRIMARY: Color32 = Color32::from_rgb(208, 188, 255);
const ON_PRIMARY: Color32 = Color32::from_rgb(56, 30, 114);
const SECONDARY: Color32 = Color32::from_rgb(74, 68, 88);
const TERTIARY: Color32 = Color32::from_rgb(239, 184, 200);
const ON_TERTIARY: Color32 = Color32::from_rgb(73, 37, 50);
const BOOM_SECONDS: f32 = 1.8;
const SHAKE_SECONDS: f32 = 0.6;

const KEYS: [[&str; 4]; 5] = [
    ["C", "(", ")", "÷"],
    ["7", "8", "9", "×"],
    ["4", "5", "6", "−"],
    ["1", "2", "3", "+"],
    ["0", ".", "DEL", "="],
];

#[derive(Default)]
struct Calc {
    expr: String,
    result: String,
    boom: Option<Instant>,
}

impl Calc {
    fn press(&mut self, k: &str) {
        match k {
            "C" => { self.expr.clear(); self.result.clear(); }
            "DEL" => { self.expr.pop(); self.result.clear(); }
            "=" => match eval(&self.expr) {
                Some(v) => {
                    self.expr = format!("{}", (v * 1e10).round() / 1e10).replace('-', "−");
                    self.result.clear();
                }
                None => self.result = "Check the expression".into(),
            },
            _ if self.expr.chars().count() < 24 => { self.expr.push_str(k); self.result.clear(); }
            _ => {}
        }
        // Any button at all is fatal
        self.boom = Some(Instant::now());
    }

    fn keyboard(&mut self, ctx: &egui::Context) {
        for event in ctx.input(|i| i.events.clone()) {
            if self.boom.is_some() { break; }
            match event {
                egui::Event::Text(t) => {
                    for c in t.chars() {
                        let k = match c {
                            '*' | 'x' => "×".to_string(),
                            '/' => "÷".to_string(),
                            '-' => "−".to_string(),
                            'c' => "C".to_string(),
                            '0'..='9' | '+' | '.' | '(' | ')' | '=' => c.to_string(),
                            _ => continue,
                        };
                        self.press(&k);
                        if self.boom.is_some() { break; }
                    }
                }
                egui::Event::Key { key: Key::Enter, pressed: true, .. } => self.press("="),
                egui::Event::Key { key: Key::Backspace, pressed: true, .. } => self.press("DEL"),
                egui::Event::Key { key: Key::Escape, pressed: true, .. } => self.press("C"),
                _ => {}
            }
        }
    }
}

// Recursive descent: sum -> product -> atom
fn eval(s: &str) -> Option<f64> {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    let v = sum(&c, &mut i)?;
    (i == c.len() && v.is_finite()).then_some(v)
}

fn sum(c: &[char], i: &mut usize) -> Option<f64> {
    let mut v = product(c, i)?;
    while let Some(&op @ ('+' | '−')) = c.get(*i) {
        *i += 1;
        let r = product(c, i)?;
        if op == '+' { v += r } else { v -= r }
    }
    Some(v)
}

fn product(c: &[char], i: &mut usize) -> Option<f64> {
    let mut v = atom(c, i)?;
    while let Some(&op @ ('×' | '÷')) = c.get(*i) {
        *i += 1;
        let r = atom(c, i)?;
        if op == '×' { v *= r } else { v /= r }
    }
    Some(v)
}

fn atom(c: &[char], i: &mut usize) -> Option<f64> {
    match c.get(*i)? {
        '−' => { *i += 1; Some(-atom(c, i)?) }
        '(' => {
            *i += 1;
            let v = sum(c, i)?;
            if c.get(*i) != Some(&')') { return None; }
            *i += 1;
            Some(v)
        }
        _ => {
            let start = *i;
            while c.get(*i).is_some_and(|d| d.is_ascii_digit() || *d == '.') { *i += 1; }
            c[start..*i].iter().collect::<String>().parse().ok()
        }
    }
}

fn colors(k: &str) -> (Color32, Color32) {
    match k {
        "=" => (PRIMARY, ON_PRIMARY),
        "C" => (TERTIARY, ON_TERTIARY),
        "÷" | "×" | "−" | "+" | "(" | ")" | "DEL" => (SECONDARY, ON_SURFACE),
        _ => (NUM, ON_SURFACE),
    }
}

fn key_rect(screen: Rect, row: usize, col: usize) -> Rect {
    let pad = 16.0;
    let gap = 10.0;
    let top = screen.top() + 170.0;
    let w = (screen.width() - 2.0 * pad - 3.0 * gap) / 4.0;
    let h = (screen.bottom() - top - pad - 4.0 * gap) / 5.0;
    let min = Pos2::new(screen.left() + pad + col as f32 * (w + gap), top + row as f32 * (h + gap));
    Rect::from_min_size(min, vec2(w, h))
}

// Cheap repeatable "random" number in 0..1
fn rnd(n: usize) -> f32 {
    ((n as f32 * 12.9898).sin() * 43758.547).rem_euclid(1.0)
}

fn explode(p: &egui::Painter, screen: Rect, t: f32) {
    let center = screen.center();
    let fade = (1.0 - t / BOOM_SECONDS).clamp(0.0, 1.0);
    let fly = |from: Pos2, seed: usize| {
        let dir = (from - center).normalized() + vec2(rnd(seed) - 0.5, rnd(seed + 1) - 0.5);
        from + dir * (180.0 + 320.0 * rnd(seed + 2)) * t + vec2(0.0, 260.0 * t * t)
    };
    // The window background breaks into tiles
    let tile = vec2(screen.width() / 6.0, screen.height() / 9.0);
    for n in 0..54 {
        let offset = vec2((n % 6) as f32 + 0.5, (n / 6) as f32 + 0.5) * tile;
        let pos = fly(screen.min + offset, n * 7);
        p.rect_filled(Rect::from_center_size(pos, tile * fade), Rounding::same(4.0), SURFACE.gamma_multiply(fade));
    }
    // So does every button
    for (r, row) in KEYS.iter().enumerate() {
        for (c, k) in row.iter().enumerate() {
            let rect = key_rect(screen, r, c);
            let pos = fly(rect.center(), 500 + r * 40 + c * 9);
            let (bg, fg) = colors(k);
            p.rect_filled(Rect::from_center_size(pos, rect.size() * fade), Rounding::same(20.0), bg.gamma_multiply(fade));
            p.text(pos, Align2::CENTER_CENTER, k, FontId::proportional(24.0 * fade + 1.0), fg.gamma_multiply(fade));
        }
    }
    // Sparks, shockwave, fireball, flash
    for n in 0..220 {
        let angle = rnd(n * 3 + 900) * std::f32::consts::TAU;
        let dist = (80.0 + 420.0 * rnd(n * 3 + 901)) * t.sqrt();
        let pos = center + Vec2::angled(angle) * dist + vec2(0.0, 120.0 * t * t);
        let color = [Color32::YELLOW, Color32::from_rgb(255, 130, 0), Color32::RED][n % 3];
        p.circle_filled(pos, (2.0 + 6.0 * rnd(n * 3 + 902)) * fade, color.gamma_multiply(fade));
    }
    p.circle_stroke(center, 600.0 * t, (12.0 * fade, Color32::WHITE.gamma_multiply(fade)));
    let fire = (1.0 - t / 0.8).max(0.0);
    p.circle_filled(center, 40.0 + 250.0 * t, Color32::from_rgb(255, 120, 20).gamma_multiply(fire));
    p.circle_filled(center, 20.0 + 140.0 * t, Color32::from_rgb(255, 235, 150).gamma_multiply(fire));
    p.rect_filled(screen, Rounding::ZERO, Color32::WHITE.gamma_multiply((1.0 - t / 0.2).max(0.0)));
}

impl eframe::App for Calc {
    // Transparent, so the desktop shows through as the window breaks apart
    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4]
    }

    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let was_alive = self.boom.is_none();
        self.keyboard(ctx);
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            let mut screen = ui.max_rect();
            if let Some(start) = self.boom {
                let t = start.elapsed().as_secs_f32();
                ctx.request_repaint();
                // Builds up before the blast, then dies down after it
                let strength = if t < SHAKE_SECONDS {
                    18.0 * t / SHAKE_SECONDS
                } else {
                    30.0 * (1.0 - (t - SHAKE_SECONDS) / 0.8).max(0.0)
                };
                screen = screen.translate(vec2((t * 97.0).sin(), (t * 131.0).cos()) * strength);
                if t >= SHAKE_SECONDS {
                    explode(ui.painter(), screen, t - SHAKE_SECONDS);
                    if t >= SHAKE_SECONDS + BOOM_SECONDS {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    return;
                }
            }
            ui.painter().rect_filled(screen, Rounding::ZERO, SURFACE);
            let right = screen.right() - 24.0;
            let size = if self.expr.chars().count() > 12 { 28.0 } else { 52.0 };
            ui.painter().text(Pos2::new(right, screen.top() + 100.0), Align2::RIGHT_CENTER,
                if self.expr.is_empty() { "0" } else { &self.expr }, FontId::proportional(size), ON_SURFACE);
            ui.painter().text(Pos2::new(right, screen.top() + 145.0), Align2::RIGHT_CENTER,
                &self.result, FontId::proportional(18.0), TERTIARY);

            for (r, row) in KEYS.iter().enumerate() {
                for (c, k) in row.iter().enumerate() {
                    let rect = key_rect(screen, r, c);
                    let res = ui.interact(rect, ui.id().with((r, c)), Sense::click());
                    let (mut bg, fg) = colors(k);
                    // Material state layer and pressed shape change
                    if res.hovered() { bg = bg.lerp_to_gamma(fg, 0.08); }
                    let round = ctx.animate_bool(res.id, res.is_pointer_button_down_on());
                    let radius = egui::lerp(rect.height() / 2.0..=14.0, round);
                    ui.painter().rect_filled(rect, Rounding::same(radius), bg);
                    ui.painter().text(rect.center(), Align2::CENTER_CENTER, k, FontId::proportional(24.0), fg);
                    if res.clicked() && self.boom.is_none() { self.press(k); }
                }
            }
        });
        if was_alive && self.boom.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
            ctx.request_repaint();
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Calculator")
            .with_inner_size([360.0, 560.0])
            .with_resizable(false)
            .with_transparent(true),
        ..Default::default()
    };
    eframe::run_native("boomcalc", options, Box::new(|_| Ok(Box::new(Calc::default()))))
}
