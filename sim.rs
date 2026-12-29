//! Simulation : une grille de cellules, chacune avec un état (0 = vide,
//! 1 = petit point, 2 = gros point). Seules les cellules qui
//! changent sont redessinées.

pub const SMALL: u8 = 1;
pub const BIG: u8 = 2;

// ---- Réglages ----
const DENSITY: f32 = 0.0225; // flocons par cellule
const MOUSE_RADIUS: f32 = 4.5; // rayon de neige au sol effacé, en cellules
const SETTLE: f32 = 0.14; // vitesse de croissance des montagnes
const STORM_EVERY: (f32, f32) = (45.0, 180.0); // secondes entre deux tempêtes
const STORM_LEN: (f32, f32) = (25.0, 50.0);
const START_FILL: f32 = 0.25; // hauteur initiale des montagnes (0 = sol nu)

pub struct Rng(u32);
impl Rng {
    pub fn new(seed: u32) -> Self { Rng(seed | 1) }
    fn u(&mut self) -> u32 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; self.0
    }
    pub fn f(&mut self) -> f32 { (self.u() >> 8) as f32 / 16777216.0 }
    pub fn range(&mut self, r: (f32, f32)) -> f32 { r.0 + self.f() * (r.1 - r.0) }
}

/// Vent et tempêtes, partagés par tous les écrans.
pub struct Weather {
    pub t: f32,
    pub wind: f32,
    pub storm: f32,
    gust: f32, gust_until: f32,
    storm_at: f32, storm_end: f32, storm_dir: f32,
}
impl Weather {
    pub fn new(r: &mut Rng) -> Self {
        Weather { t: 0.0, wind: 0.0, storm: 0.0, gust: 0.0, gust_until: 0.0,
            storm_at: r.range((30.0, 90.0)), storm_end: 0.0, storm_dir: 1.0 }
    }
    pub fn start_storm(&mut self) { self.storm_at = self.t; }
    pub fn step(&mut self, dt: f32, r: &mut Rng) {
        self.t += dt;
        if self.t >= self.storm_at {
            self.storm_end = self.t + r.range(STORM_LEN);
            self.storm_at = self.storm_end + r.range(STORM_EVERY);
            self.storm_dir = if r.f() < 0.5 { -1.0 } else { 1.0 };
            self.gust_until = 0.0;
        }
        let on = self.t < self.storm_end;
        self.storm += ((on as u8 as f32) - self.storm) * (dt / 3.0).min(1.0);
        // Une impulsion commune à tous les écrans, avec une attaque brève
        // puis une accalmie progressive. Le vent faible continue entre les rafales.
        if self.t >= self.gust_until {
            self.gust = if on {
                self.storm_dir * r.range((9.0, 17.0))
            } else if r.f() < 0.45 {
                (if r.f() < 0.5 { -1.0 } else { 1.0 }) * r.range((4.5, 8.5))
            } else {
                r.range((-1.4, 1.4))
            };
            self.gust_until = self.t + if on { r.range((0.7, 2.0)) } else { r.range((0.45, 1.25)) };
        }
        let tau = if on { 0.55 } else { 0.32 };
        self.wind += (self.gust - self.wind) * (1.0 - (-dt / tau).exp());
        if !on && self.gust.abs() > 2.0 && self.gust_until - self.t < 0.25 {
            self.gust = 0.0;
            self.gust_until += r.range((1.6, 5.0));
        }
    }
}

struct Flake { x: f32, y: f32, v: f32, kx: f32, ky: f32, ph: usize, big: bool, cell: usize }
const NONE: usize = usize::MAX;

// Vitesses en cellules par seconde, échantillonnées tous les quatre points.
// La grille n'est recalculée que pendant les rafales de neige ou un sillage.
const MESH: f32 = 4.0;

struct Eddy {
    x: f32, y: f32,
    vx: f32, vy: f32,
    width: f32, age: f32,
}

struct Air {
    stride: usize,
    nodes: Vec<(f32, f32)>,
    trail: Vec<Eddy>,
    active: bool,
}

impl Air {
    fn new(cols: usize, rows: usize) -> Self {
        let stride = cols.div_ceil(4) + 1;
        Self {
            stride, nodes: vec![(0.0, 0.0); stride * (rows.div_ceil(4) + 1)],
            trail: Vec::with_capacity(48), active: false,
        }
    }

    fn trace(&mut self, a: (f32, f32), dx: f32, dy: f32, dt: f32) {
        let len = dx.hypot(dy);
        if len < 0.01 { return; }
        let speed = len / dt.max(0.001);
        let width = (3.0 + speed * 0.018).min(7.5);
        let count = ((len / width).ceil() as usize).clamp(1, 16);
        // Une impulsion par portion de trajet, pondérée par sa longueur.
        let power = (speed * 0.55).min(44.0) / (count as f32 * width * 1.7);
        let overflow = (self.trail.len() + count).saturating_sub(48);
        self.trail.drain(..overflow);
        for i in 0..count {
            let t = (i as f32 + 0.5) / count as f32;
            self.trail.push(Eddy {
                x: a.0 + dx * t, y: a.1 + dy * t, vx: dx * power, vy: dy * power,
                width, age: (1.0 - t) * dt,
            });
        }
    }

    fn update(&mut self, dt: f32, w: &Weather) {
        let storm = w.storm > 0.01;
        self.active = storm || !self.trail.is_empty();
        if !self.active { return; }
        let stride = self.stride;
        if storm {
            // Courants de tailles et de fréquences différentes. Les flocons
            // voisins partagent une tendance, mais traversent les courants.
            for (j, row) in self.nodes.chunks_exact_mut(stride).enumerate() {
                let y = j as f32 * MESH;
                let horizontal = 5.5 * (y * 0.14 - w.t * 1.65).sin();
                for (i, node) in row.iter_mut().enumerate() {
                    let x = i as f32 * MESH;
                    let curl = (x * 0.13 + y * 0.18 - w.t * 2.45).sin();
                    let rise = (x * 0.095 - w.t * 1.35).cos();
                    *node = (w.storm * (horizontal + 4.2 * curl), w.storm * (6.0 * rise - 3.0 * curl));
                }
            }
        } else {
            self.nodes.fill((0.0, 0.0));
        }

        for e in &mut self.trail {
            e.age += dt;
            // Le souffle se développe après le passage puis se dissipe.
            let strength = (1.0 - (-6.0 * e.age).exp()) * (-2.85 * e.age).exp();
            e.x += (0.12 * e.vx * strength + w.wind * 0.45) * dt;
            e.y += 0.12 * e.vy * strength * dt;
            let scale = e.width + e.age * 3.0;
            let (cx, cy) = (e.x / MESH, e.y / MESH);
            let reach = 2.5 * scale / MESH;
            let end = ((cy + reach) as usize + 1).min(self.nodes.len() / stride);
            for j in (cy - reach) as usize..end {
                let y = (j as f32 - cy) * MESH / scale;
                for i in (cx - reach) as usize..((cx + reach) as usize + 1).min(stride) {
                    let x = (i as f32 - cx) * MESH / scale;
                    let d = x*x + y*y;
                    if d >= 6.25 { continue; }
                    // Deux tourbillons contrarotatifs : le cœur suit le geste,
                    // les côtés ramènent l'air en sens inverse.
                    let weight = strength * (1.0 - d * 0.16).powi(3);
                    let node = &mut self.nodes[j * stride + i];
                    node.0 += ((1.0 - 1.12*y*y)*e.vx + 1.12*x*y*e.vy) * weight;
                    node.1 += ((1.0 - 1.12*x*x)*e.vy + 1.12*x*y*e.vx) * weight;
                }
            }
        }
        self.trail.retain(|e| e.age < 1.35);
    }

    fn sample(&self, x: f32, y: f32) -> (f32, f32) {
        if !self.active { return (0.0, 0.0); }
        let (x, y) = (x / MESH, y.max(0.0) / MESH);
        let (i, j) = (x as usize, y as usize);
        let (u, v) = (x - i as f32, y - j as f32);
        let row = |k: usize| {
            let (a,b) = self.nodes[k];
            let (c,d) = self.nodes[k+1];
            (a + (c-a)*u, b + (d-b)*u)
        };
        let (a,b) = row(j*self.stride+i);
        let (c,d) = row((j+1)*self.stride+i);
        ((a + (c-a)*v).clamp(-65.,65.), (b + (d-b)*v).clamp(-65.,65.))
    }
}

pub struct Field {
    pub cols: usize,
    pub rows: usize,
    snow: Vec<bool>,
    want: Vec<u8>,
    pub cur: Vec<u8>,
    queued: Vec<bool>,
    pub changed: Vec<u32>,
    flakes: Vec<Flake>,
    row_wind: Vec<f32>,
    top: Vec<usize>,
    target: Vec<f32>,
    peak: f32,
    unstable: Vec<bool>,
    // Hauteur avant le balayage, pour limiter la reprise aux zones entamées.
    scar: Vec<usize>,
    healing: usize,
    air: Air,
    hold: f32,
    acc: f32,
}

impl Field {
    pub fn new(cols: usize, rows: usize, r: &mut Rng) -> Self {
        let n = cols * rows;
        let mut f = Field {
            cols, rows, snow: vec![false; n], want: vec![0; n], cur: vec![0; n],
            queued: vec![false; n], changed: Vec::with_capacity(n / 6 + 16),
            row_wind: vec![0.0; rows], flakes: Vec::with_capacity(n / 14 + 8), top: vec![0; cols], target: vec![0.0; cols],
            peak: 1.0, unstable: vec![false; cols], scar: vec![0; cols], healing: 0,
            air: Air::new(cols, rows), hold: 0.0, acc: 0.0,
        };
        f.new_mountains(r);
        for c in 0..cols {
            for k in 0..(f.target[c] * START_FILL) as usize { f.snow[(rows - 1 - k) * cols + c] = true; }
            f.refresh(c);
        }
        for _ in 0..f.base_count() {
            let y = r.f() * rows as f32;
            f.spawn(y, r);
        }
        f.commit();
        f
    }

    fn base_count(&self) -> usize { (self.cols as f32 * self.rows as f32 * DENSITY) as usize }

    pub fn has_wake(&self) -> bool { !self.air.trail.is_empty() }

    pub fn clear(&mut self) {
        self.snow.fill(false);
        self.scar.fill(0);
        self.unstable.fill(false);
        self.healing = 0;
        for c in 0..self.cols { self.refresh(c); }
    }

    /// Tire un nouveau relief vers lequel la neige va s'accumuler.
    fn new_mountains(&mut self, r: &mut Rng) {
        self.target.fill(0.0);
        let (w, h) = (self.cols as f32, self.rows as f32);
        let n = (w / 34.0).round().max(2.0) as usize;
        let ph = r.f() * 6.28;
        for i in 0..n {
            let mx = (i as f32 + r.range((0.05, 0.95))) / n as f32 * w;
            let a = h * if r.f() < 0.35 { r.range((0.05, 0.12)) } else { r.range((0.16, 0.36)) };
            let s = a * r.range((0.6, 1.05)) + 3.0;
            for c in 0..self.cols {
                let d = (c as f32 - mx) / s;
                let v = a * (-0.5 * d * d).exp();
                if v > self.target[c] { self.target[c] = v; }
            }
        }
        for c in 0..self.cols {
            let x = c as f32;
            let t = &mut self.target[c];
            *t = (*t + (x * 0.33 + ph).sin() * 0.8 + (x * 0.13 + ph * 2.0).sin() * 1.1 - 0.5).max(0.0);
        }
        self.peak = self.target.iter().cloned().fold(1.0, f32::max);
    }

    fn set(&mut self, i: usize, v: u8) {
        self.want[i] = v;
        if self.cur[i] != v && !self.queued[i] { self.queued[i] = true; self.changed.push(i as u32); }
    }

    /// Recalcule l'aspect d'une colonne : gros points en surface, tassés en profondeur.
    fn refresh(&mut self, c: usize) {
        let (mut depth, mut top) = (0u32, 0);
        for y in 0..self.rows {
            let i = y * self.cols + c;
            if self.snow[i] {
                if top == 0 { top = self.rows - y; }
                let mut h = (i as u32).wrapping_mul(0x9E3779B1);
                h = (h ^ (h >> 15)).wrapping_mul(0x85EBCA6B); h ^= h >> 13;
                // Proportion de gros points mesurée par rangée depuis la crête.
                // Le tirage dépend de la cellule pour éviter le scintillement.
                const SURFACE: [u32; 13] = [99, 96, 80, 55, 37, 31, 22, 15, 15, 14, 9, 6, 8];
                let percent = SURFACE.get(depth as usize).copied().unwrap_or(4);
                self.set(i, if (h & 0xFFFF) * 100 < percent * 65536 { BIG } else { SMALL });
                depth += 1;
            } else {
                depth = 0;
                self.set(i, 0);
            }
        }
        self.top[c] = top;
    }

    fn spawn(&mut self, y: f32, r: &mut Rng) {
        let big = r.f() < 0.2;
        self.flakes.push(Flake {
            x: r.f() * self.cols as f32, y, big, kx: 0.0, ky: 0.0, ph: (r.u() & 63) as usize, cell: NONE,
            v: if big { r.range((5.1, 6.6)) } else { r.range((3.35, 4.95)) },
        });
    }

    fn land(&mut self, mut c: usize, r: &mut Rng) {
        if r.f() > SETTLE * self.target[c] / self.peak { return; }
        // Un dépôt peut rouler de quelques cases vers un creux étroit.
        if self.unstable[c] { return; }
        let mut best = self.top[c];
        let origin = c;
        for d in c.saturating_sub(3)..=(c + 3).min(self.cols - 1) {
            if self.unstable[d] || self.top[d] as f32 >= self.target[d] { continue; }
            let score = self.top[d] + origin.abs_diff(d) / 2;
            if score < best { best = score; c = d; }
        }
        self.deposit(c);
    }

    fn deposit(&mut self, c: usize) {
        let h = self.top[c];
        if (h as f32) < self.target[c] && h + 1 < self.rows {
            self.snow[(self.rows - 1 - h) * self.cols + c] = true;
            self.refresh(c);
        }
    }

    // Après le tassement, les bords du sillon se reforment progressivement.
    // Une colonne intacte ou effacée par la commande du menu reste au repos.
    fn remember_surface(&mut self, c: usize) {
        if self.top[c] == 0 { return; }
        if self.scar[c] == 0 { self.healing += 1; }
        self.scar[c] = self.scar[c].max(self.top[c]);
    }

    fn heal(&mut self, r: &mut Rng) {
        if self.healing == 0 { return; }
        for c in 0..self.cols {
            if self.scar[c] == 0 || self.unstable[c] { continue; }
            let h = self.top[c];
            let limit = self.scar[c].min(self.target[c].ceil() as usize).min(self.rows - 1);
            if h >= limit {
                self.scar[c] = 0;
                self.healing -= 1;
                continue;
            }
            let left = self.top[c.saturating_sub(1)];
            let right = self.top[(c + 1).min(self.cols - 1)];
            let edge = left.max(right) > h;
            if r.f() < if edge { 0.18 } else { 0.035 } { self.deposit(c); }
        }
    }

    /// Passage de la souris de `a` à `b` (en cellules) : les flocons proches sont
    /// entraînés dans son mouvement, la neige au sol est effacée.
    pub fn sweep(&mut self, a: (f32, f32), b: (f32, f32), dt: f32, r: &mut Rng) {
        let rad = MOUSE_RADIUS;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let dist = |x: f32, y: f32| {
            let k = (((x - a.0) * dx + (y - a.1) * dy) / len2).clamp(0.0, 1.0);
            let (ex, ey) = (x - a.0 - k * dx, y - a.1 - k * dy);
            ex * ex + ey * ey
        };
        let lim = |v: f32, m: usize| v.max(0.0).min(m as f32) as usize;
        let (x0, x1) = (lim(a.0.min(b.0) - rad, self.cols), lim(a.0.max(b.0) + rad + 1.0, self.cols));
        let (y0, y1) = (lim(a.1.min(b.1) - rad, self.rows), lim(a.1.max(b.1) + rad + 1.0, self.rows));
        self.air.trace(a, dx, dy, dt);
        let cap = self.base_count() * 3;
        for c in x0..x1 {
            let mut hit = false;
            for y in y0..y1 {
                let i = y * self.cols + c;
                if self.snow[i] && dist(c as f32 + 0.5, y as f32 + 0.5) < rad * rad {
                    self.snow[i] = false;
                    hit = true;
                    // une partie de la neige balayée s'envole
                    if r.f() < 0.25 && self.flakes.len() < cap {
                        self.flakes.push(Flake {
                            x: c as f32 + 0.5, y: y as f32 + 0.5, v: r.range((2.5, 4.5)), big: r.f() < 0.5,
                            kx: r.range((-2.0, 2.0)), ky: r.range((-12.0, -5.0)),
                            ph: (r.u() & 63) as usize, cell: NONE,
                        });
                    }
                }
            }
            if hit {
                self.remember_surface(c);
                self.refresh(c);
                self.unstable[c] = true;
            }
        }
    }

    /// Fait retomber la neige suspendue puis glisser les pentes trop raides.
    fn collapse(&mut self) {
        for c in 0..self.cols {
            if !self.unstable[c] { continue; }
            let mut moved = false;
            for y in (1..self.rows).rev() {
                let i = y * self.cols + c;
                if !self.snow[i] && self.snow[i - self.cols] {
                    self.snow[i] = true; self.snow[i - self.cols] = false; moved = true;
                }
            }
            if moved { self.refresh(c); continue; }
            self.unstable[c] = false;
            // cette colonne et ses voisines peuvent s'ébouler vers le creux
            for s in [c.wrapping_sub(1), c, c + 1] {
                if s >= self.cols || self.top[s] == 0 || (s != c && self.unstable[s]) { continue; }
                let h = self.top[s];
                for d in [s.wrapping_sub(1), s + 1] {
                    if d < self.cols && !self.unstable[d] && self.top[d] + 2 < h {
                        // Le glissement entame aussi le bord extérieur du sillon.
                        self.remember_surface(s);
                        self.snow[(self.rows - h) * self.cols + s] = false;
                        self.snow[(self.rows - 1 - self.top[d]) * self.cols + d] = true;
                        self.refresh(s); self.refresh(d);
                        self.unstable[s] = true; self.unstable[d] = true;
                        break;
                    }
                }
            }
        }
    }

    pub fn step(&mut self, dt: f32, w: &Weather, r: &mut Rng) {
        let (cols, rows) = (self.cols as f32, self.rows as f32);
        // Les fronts arrivent par vagues qui se chevauchent. Chaque point
        // conserve sa vitesse, sa phase et sa trajectoire pendant toute la chute.
        let pulse = 0.5 + 0.3 * (w.t * 0.91).sin() + 0.2 * (w.t * 1.73).cos();
        let quota = (self.base_count() as f32 * (1.0 + w.storm * (6.0 + 2.5 * pulse))) as usize;
        let missing = quota.saturating_sub(self.flakes.len());
        let budget = (self.base_count() as f32 * dt * 2.1).ceil() as usize;
        let active = quota.min(self.flakes.len() + missing.min(budget));
        for k in 0..self.flakes.len() {
            let i = self.flakes[k].cell;
            if i != NONE && !self.snow[i] { self.set(i, 0); }
        }
        self.air.update(dt, w);
        // Mutualiser les oscillations par ligne et par phase.
        for (y, wind) in self.row_wind.iter_mut().enumerate() {
            *wind = w.wind * (0.94 + 0.13 * (y as f32 * 0.11 + w.t * 0.9).sin());
        }
        let sway: [f32; 64] = std::array::from_fn(|i|
            0.65 * (w.t * 1.1 + i as f32 * std::f32::consts::TAU / 64.0).sin());
        let decay = (-dt * 3.4).exp();
        let fall = 1.0 + w.storm * 1.35;
        let mut k = 0;
        while k < self.flakes.len() {
            let f = &mut self.flakes[k];
            let depth = if f.big { 1.08 } else { 0.91 };
            let wind = self.row_wind[(f.y as usize).min(self.rows - 1)];
            let (ax, ay) = self.air.sample(f.x, f.y);
            // Le déphasage fait décrocher les flocons les uns des autres
            // même quand ils traversent exactement la même rafale.
            let layer = w.storm * (f.ph as f32 / 63.0 - 0.5);
            let response = (if f.big { 0.76 } else { 1.0 }) + 0.48 * layer;
            f.x += (wind * (depth + 0.55 * layer) + sway[f.ph] + f.kx + ax * response) * dt;
            f.y += (f.v * (fall - 0.85 * layer) + f.ky + ay * response) * dt;
            f.kx *= decay; f.ky *= decay;
            if f.x < 0.0 || f.x >= cols { f.x = f.x.rem_euclid(cols); }
            let c = (f.x.max(0.0) as usize).min(self.cols - 1);
            if f.y < 0.0 { f.cell = NONE; k += 1; continue; }
            let y = f.y as usize;
            if f.y >= rows || self.snow[y * self.cols + c] {
                self.flakes.swap_remove(k);
                self.land(c, r);
                // Traiter immédiatement le flocon déplacé par swap_remove.
                // Les remplaçants arrivent après la boucle.
                continue;
            }
            f.cell = y * self.cols + c;
            k += 1;
        }
        while self.flakes.len() < active {
            // Le vent apporte aussi de la neige par le côté exposé.
            if w.storm > 0.01 && r.f() < w.storm * 0.32 {
                self.spawn(r.f() * rows, r);
                let f = self.flakes.last_mut().unwrap();
                let offset = r.f() * cols.min(14.0);
                f.x = if w.wind < 0.0 { cols - offset } else { offset };
            } else {
                self.spawn(-r.f() * 3.0, r);
            }
        }
        for k in 0..self.flakes.len() {
            let (i, big) = (self.flakes[k].cell, self.flakes[k].big);
            if i != NONE && !self.snow[i] { self.set(i, if big { BIG } else { SMALL }); }
        }

        self.acc += dt;
        if self.acc >= 0.07 {
            self.acc = 0.0;
            self.collapse();
            self.heal(r);
            self.erode(w, r, dt);
        }
        self.commit();
    }

    /// Quand le relief est complet, un nouveau est choisi : l'excédent s'envole peu à peu.
    fn erode(&mut self, w: &Weather, r: &mut Rng, dt: f32) {
        for _ in 0..4 {
            let c = ((r.f() * self.cols as f32) as usize).min(self.cols - 1);
            if self.unstable[c] || self.top[c] as f32 <= self.target[c] + 1.0 || r.f() > 0.35 { continue; }
            let y = self.rows - self.top[c];
            self.snow[y * self.cols + c] = false;
            self.refresh(c);
            // l'essentiel fond, le reste repart dans le vent
            if r.f() < 0.15 && self.flakes.len() < self.base_count() * 2 {
                self.flakes.push(Flake { x: c as f32 + 0.5, y: y as f32 - 0.5, v: 4.0, big: true,
                    kx: w.wind, ky: -8.0, ph: 0, cell: NONE });
            }
        }
        self.hold += dt;
        if self.hold > 60.0 {
            self.hold = 0.0;
            let (mut have, mut need) = (0.0, 0.0);
            for c in 0..self.cols { need += self.target[c]; have += (self.top[c] as f32).min(self.target[c]); }
            if have > need * 0.93 { self.new_mountains(r); }
        }
    }

    /// Valide l'état voulu ; `changed` ne garde que les cellules à redessiner.
    fn commit(&mut self) {
        let (cur, want, queued) = (&mut self.cur, &self.want, &mut self.queued);
        self.changed.retain(|&i| {
            let i = i as usize;
            queued[i] = false;
            let diff = cur[i] != want[i];
            cur[i] = want[i];
            diff
        });
    }
}

/// Dessine les 3 sprites (un par état) côte à côte ; chaque octet est une opacité (indice de palette).
pub fn sprites(cell: usize) -> Vec<u8> {
    let s = cell as f32 / 12.0;
    let w = cell * 3;
    let mut px = vec![0u8; w * cell];
    for l in 1..3usize {
        let rad = if l == 1 { 1.12 } else { 1.92 } * s;
        for y in 0..cell { for x in 0..cell {
            let mut n = 0;
            for sy in 0..8 { for sx in 0..8 {
                let dx = x as f32 + (sx as f32 + 0.5) / 8.0 - cell as f32 / 2.0;
                let dy = y as f32 + (sy as f32 + 0.5) / 8.0 - cell as f32 / 2.0;
                if dx * dx + dy * dy <= rad * rad { n += 1; }
            }}
            px[y * w + l * cell + x] = (n * 255 / 64) as u8;
        }}
    }
    px
}
/// Dégradé du fond vers la couleur des points.
pub fn palette() -> [u32; 256] {
    std::array::from_fn(|i| [0, 8, 16].iter().map(|&sh| {
        let (b, f) = ((BG >> sh & 255) as i32, (DOT >> sh & 255) as i32);
        ((b + (f - b) * i as i32 / 255) as u32) << sh
    }).sum())
}
pub const BG: u32 = 0x191919;
pub const DOT: u32 = 0x6C6A65;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wake_after_pointer_stops() {
        let mut r = Rng::new(73);
        let w = Weather::new(&mut r);
        let mut air = Air::new(114,94);
        air.trace((18.,40.),44.,0.,0.081);
        air.update(0.081,&w);
        let first = air.sample(40.,40.).0;
        assert!(first > 0.);
        air.update(0.081,&w);
        assert!(air.sample(40.,40.).0 > first);
        assert!(air.sample(40.,52.).0 < 0.);
        assert!(air.sample(25.,44.).1 * air.sample(25.,36.).1 < 0.);
        for _ in 0..20 { air.update(0.081,&w); }
        assert_eq!(air.sample(40.,40.), (0.,0.));
        air.trace((62.,40.),-44.,0.,0.081);
        air.update(0.081,&w);
        assert!(air.sample(40.,40.).0 < 0.);
    }

    #[test]
    fn surface() {
        let mut r = Rng::new(453);
        let mut f = Field::new(160, 90, &mut r);
        f.snow.fill(true);
        for c in 0..f.cols { f.refresh(c); }
        let count = |y:usize| f.want[y*f.cols..(y+1)*f.cols].iter().filter(|&&v| v==BIG).count();
        assert!(count(0)>150 && count(3)>60 && count(9)<45 && count(25)<20);
    }

    #[test]
    fn healing_without_fall() {
        let mut r = Rng::new(451);
        let mut f = Field::new(64, 48, &mut r);
        f.clear();
        f.target.fill(16.0);
        for c in 0..64 { for _ in 0..16 { f.deposit(c); } }
        f.sweep((25.,34.),(39.,34.),0.081,&mut r);
        assert!(f.top[32]<16);
        for _ in 0..250 { f.collapse(); f.heal(&mut r); }
        assert!(f.top.iter().all(|&h|h==16));
        assert_eq!(f.healing,0);
        f.sweep((25.,34.),(39.,34.),0.081,&mut r);
        f.clear();
        for _ in 0..100 { f.collapse(); f.heal(&mut r); }
        assert!(f.top.iter().all(|&h| h==0));
    }

    #[test]
    fn storm_shear() {
        let mut r = Rng::new(413);
        let mut w = Weather::new(&mut r);
        w.wind = 14.0;
        w.storm = 1.0;
        let mut field = Field::new(114,94,&mut r);
        for (i,f) in field.flakes[..2].iter_mut().enumerate() {
            f.x = 30.0;
            f.y = 25.0;
            f.v = 4.0;
            f.big = false;
            f.ph = i * 63;
        }
        for _ in 0..15 {
            w.t += 0.033;
            field.step(0.033, &w, &mut r);
        }
        let (a,b) = (&field.flakes[0], &field.flakes[1]);
        assert!((a.x-b.x).abs() > 1.0);
        assert!((a.y-b.y).abs() > 0.3);
    }

    #[test]
    fn storm_and_render() {
        let mut r = Rng::new(123);
        let mut w = Weather::new(&mut r);
        let mut f = Field::new(114,94,&mut r);
        let mut max_air = 0;
        for i in 0..1400 {
            if i==100 { w.start_storm(); }
            if i%50==0 { f.sweep((20.,5.),(102.,80.),0.081,&mut r); }
            w.step(0.081,&mut r);
            f.step(0.081,&w,&mut r);
            assert_eq!(f.cur,f.want);
            let air=f.cur.iter().zip(&f.snow).filter(|(v,s)| **v!=0 && !**s).count();
            max_air=max_air.max(air);
            assert!(air<=f.flakes.len());
        }
        assert!(max_air > 1200);
    }
}
