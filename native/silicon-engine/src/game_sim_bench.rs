use std::thread;
use std::time::Instant;

pub const ENTITIES: usize = 30_000;
pub const WORLD: f32 = 1000.0;
const GRID_N: usize = 64;
const CELL: f32 = WORLD / GRID_N as f32;
const RADIUS: f32 = CELL;
const RADIUS2: f32 = RADIUS * RADIUS;
const DT: f32 = 1.0 / 60.0;

/// Estado SoA em buffer duplo para a simulação de 30 mil unidades em dois times.
pub struct GameSimState {
    pub x: Vec<f32>,
    pub y: Vec<f32>,
    vx: Vec<f32>,
    vy: Vec<f32>,
    nx: Vec<f32>,
    ny: Vec<f32>,
    nvx: Vec<f32>,
    nvy: Vec<f32>,
    hp: Vec<f32>,
    dmg: Vec<f32>,
    pub team: Vec<u8>,
    cell_start: Vec<usize>,
    fill: Vec<usize>,
    sorted: Vec<usize>,
    cell_of: Vec<usize>,
    draw_order: Vec<(f32, usize)>,
    rng: u32,
    frames: i32,
}

impl Default for GameSimState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameSimState {
    pub fn new() -> Self {
        let mut s = Self {
            x: vec![0.0; ENTITIES],
            y: vec![0.0; ENTITIES],
            vx: vec![0.0; ENTITIES],
            vy: vec![0.0; ENTITIES],
            nx: vec![0.0; ENTITIES],
            ny: vec![0.0; ENTITIES],
            nvx: vec![0.0; ENTITIES],
            nvy: vec![0.0; ENTITIES],
            hp: vec![100.0; ENTITIES],
            dmg: vec![0.0; ENTITIES],
            team: vec![0; ENTITIES],
            cell_start: vec![0; GRID_N * GRID_N + 1],
            fill: vec![0; GRID_N * GRID_N + 1],
            sorted: vec![0; ENTITIES],
            cell_of: vec![0; ENTITIES],
            draw_order: Vec::with_capacity(ENTITIES),
            rng: 12345,
            frames: 0,
        };
        s.reset();
        s
    }

    pub fn reset(&mut self) {
        self.rng = 12345;
        self.frames = 0;
        for i in 0..ENTITIES {
            let t = (i & 1) as u8;
            self.team[i] = t;
            let r1 = self.rnd();
            let r2 = self.rnd();
            let r3 = self.rnd();
            let r4 = self.rnd();
            self.x[i] = (if t == 0 { 0.05 } else { 0.55 }) * WORLD + r1 * WORLD * 0.4;
            self.y[i] = r2 * WORLD;
            self.vx[i] = (if t == 0 { 1.0 } else { -1.0 }) * (20.0 + r3 * 10.0);
            self.vy[i] = (r4 - 0.5) * 10.0;
            self.hp[i] = 100.0;
            self.dmg[i] = 0.0;
        }
    }

    pub fn step(&mut self, threads: usize) -> (f64, f64) {
        let t0 = Instant::now();
        self.build_grid();
        let t1 = Instant::now();

        let workers = threads.max(1);
        let chunk_count = (workers * 4).min(ENTITIES);
        let per = ENTITIES.div_ceil(chunk_count);

        let x = &self.x;
        let y = &self.y;
        let vx = &self.vx;
        let vy = &self.vy;
        let hp = &self.hp;
        let team = &self.team;
        let cell_start = &self.cell_start;
        let sorted = &self.sorted;
        let cell_of = &self.cell_of;

        let nx_chunks = self.nx.chunks_mut(per);
        let ny_chunks = self.ny.chunks_mut(per);
        let nvx_chunks = self.nvx.chunks_mut(per);
        let nvy_chunks = self.nvy.chunks_mut(per);
        let dmg_chunks = self.dmg.chunks_mut(per);

        thread::scope(|scope| {
            for (chunk_idx, ((((nx_c, ny_c), nvx_c), nvy_c), dmg_c)) in
                nx_chunks.zip(ny_chunks).zip(nvx_chunks).zip(nvy_chunks).zip(dmg_chunks).enumerate()
            {
                let start_i = chunk_idx * per;
                scope.spawn(move || {
                    for local in 0..nx_c.len() {
                        let i = start_i + local;
                        let xi = x[i];
                        let yi = y[i];
                        let mut vxi = vx[i];
                        let mut vyi = vy[i];
                        let ti = team[i];

                        let mut sep_x = 0.0f32;
                        let mut sep_y = 0.0f32;
                        let mut ali_x = 0.0f32;
                        let mut ali_y = 0.0f32;
                        let mut coh_x = 0.0f32;
                        let mut coh_y = 0.0f32;
                        let mut dmg = 0.0f32;
                        let mut best_d2 = RADIUS2;
                        let mut enemy_x = 0.0f32;
                        let mut enemy_y = 0.0f32;
                        let mut allies = 0i32;
                        let mut enemy = false;

                        let c = cell_of[i];
                        let cx = c % GRID_N;
                        let cy = c / GRID_N;
                        let gy0 = cy.saturating_sub(1);
                        let gy1 = (cy + 1).min(GRID_N - 1);
                        let gx0 = cx.saturating_sub(1);
                        let gx1 = (cx + 1).min(GRID_N - 1);

                        for gy in gy0..=gy1 {
                            for gx in gx0..=gx1 {
                                let cell = gy * GRID_N + gx;
                                for &j in &sorted[cell_start[cell]..cell_start[cell + 1]] {
                                    if j == i {
                                        continue;
                                    }
                                    let dx = x[j] - xi;
                                    let dy = y[j] - yi;
                                    let d2 = dx * dx + dy * dy;
                                    if !(1e-6..=RADIUS2).contains(&d2) {
                                        continue;
                                    }
                                    let d = d2.sqrt();
                                    let inv = 1.0 / d;
                                    if d2 < 9.0 {
                                        sep_x -= dx * inv;
                                        sep_y -= dy * inv;
                                    }
                                    if team[j] == ti {
                                        ali_x += vx[j];
                                        ali_y += vy[j];
                                        coh_x += dx;
                                        coh_y += dy;
                                        allies += 1;
                                    } else {
                                        if d2 < 16.0 {
                                            dmg += 4.0 * DT * (1.0 - d * 0.25);
                                        }
                                        if d2 < best_d2 {
                                            best_d2 = d2;
                                            enemy_x = dx;
                                            enemy_y = dy;
                                            enemy = true;
                                        }
                                    }
                                }
                            }
                        }

                        let mut ax = sep_x * 60.0;
                        let mut ay = sep_y * 60.0;
                        if allies > 0 {
                            let inv_a = 1.0 / allies as f32;
                            ax += (ali_x * inv_a - vxi) * 0.5 + coh_x * inv_a * 0.3;
                            ay += (ali_y * inv_a - vyi) * 0.5 + coh_y * inv_a * 0.3;
                        }
                        if enemy {
                            let inv = 1.0 / best_d2.sqrt();
                            let dir = if hp[i] < 30.0 { -1.0 } else { 1.0 };
                            ax += dir * enemy_x * inv * 80.0;
                            ay += dir * enemy_y * inv * 80.0;
                        } else {
                            ax += (if ti == 0 { 1.0 } else { -1.0 }) * 25.0;
                        }

                        vxi += ax * DT;
                        vyi += ay * DT;
                        let sp = (vxi * vxi + vyi * vyi).sqrt();
                        if sp > 60.0 {
                            let s = 60.0 / sp;
                            vxi *= s;
                            vyi *= s;
                        }
                        let mut nxi = xi + vxi * DT;
                        let mut nyi = yi + vyi * DT;
                        if !(0.0..=WORLD).contains(&nxi) {
                            vxi = -vxi;
                            nxi = nxi.clamp(0.0, WORLD);
                        }
                        if !(0.0..=WORLD).contains(&nyi) {
                            vyi = -vyi;
                            nyi = nyi.clamp(0.0, WORLD);
                        }

                        nx_c[local] = nxi;
                        ny_c[local] = nyi;
                        nvx_c[local] = vxi;
                        nvy_c[local] = vyi;
                        dmg_c[local] = dmg;
                    }
                });
            }
        });

        let t2 = Instant::now();
        std::mem::swap(&mut self.x, &mut self.nx);
        std::mem::swap(&mut self.y, &mut self.ny);
        std::mem::swap(&mut self.vx, &mut self.nvx);
        std::mem::swap(&mut self.vy, &mut self.nvy);
        self.game_logic();
        self.prepare_draw();
        self.frames = self.frames.wrapping_add(1);
        let t3 = Instant::now();

        let main_ms = ((t1 - t0) + (t3 - t2)).as_secs_f64() * 1000.0;
        let par_ms = (t2 - t1).as_secs_f64() * 1000.0;
        (main_ms, par_ms)
    }

    fn build_grid(&mut self) {
        self.cell_start.fill(0);
        for i in 0..ENTITIES {
            let cx = ((self.x[i] / CELL) as i32).clamp(0, (GRID_N - 1) as i32) as usize;
            let cy = ((self.y[i] / CELL) as i32).clamp(0, (GRID_N - 1) as i32) as usize;
            let c = cy * GRID_N + cx;
            self.cell_of[i] = c;
            self.cell_start[c + 1] += 1;
        }
        for c in 0..(GRID_N * GRID_N) {
            self.cell_start[c + 1] += self.cell_start[c];
        }
        self.fill.copy_from_slice(&self.cell_start);
        for i in 0..ENTITIES {
            let c = self.cell_of[i];
            let slot = self.fill[c];
            self.sorted[slot] = i;
            self.fill[c] = slot + 1;
        }
    }

    fn game_logic(&mut self) {
        for i in 0..ENTITIES {
            let next_hp = (self.hp[i] - self.dmg[i] + 0.5 * DT).min(100.0);
            self.hp[i] = next_hp;
            let t = self.team[i];
            let scored = if t == 0 {
                self.x[i] > WORLD * 0.97
            } else {
                self.x[i] < WORLD * 0.03
            };
            if next_hp > 0.0 && !scored {
                continue;
            }
            self.hp[i] = 100.0;
            self.x[i] = (if t == 0 { 0.02 } else { 0.98 }) * WORLD;
            self.y[i] = self.rnd() * WORLD;
            self.vx[i] = (if t == 0 { 1.0 } else { -1.0 }) * 25.0;
            self.vy[i] = 0.0;
        }
    }

    fn prepare_draw(&mut self) {
        let cam_x = WORLD * 0.5 + (self.frames as f32 * 0.01).sin() * 200.0;
        let cam_y = -200.0f32;
        self.draw_order.clear();
        for i in 0..ENTITIES {
            let dx = self.x[i] - cam_x;
            let dy = self.y[i] - cam_y;
            if dy <= 0.0 || dx.abs() > dy * 1.2 {
                continue;
            }
            self.draw_order.push((-dy, i));
        }
        self.draw_order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    }

    #[inline]
    fn rnd(&mut self) -> f32 {
        let mut s = self.rng;
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        self.rng = s;
        (s >> 8) as f32 * (1.0 / 16_777_216.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_advances_simulation_within_world_bounds() {
        let mut sim = GameSimState::new();
        let (main_ms, par_ms) = sim.step(2);
        assert!(main_ms >= 0.0 && par_ms >= 0.0);
        assert!(sim.x.iter().all(|&v| (0.0..=WORLD).contains(&v)));
        assert!(sim.y.iter().all(|&v| (0.0..=WORLD).contains(&v)));
        assert!(sim.draw_order.len() <= ENTITIES);
    }
}
