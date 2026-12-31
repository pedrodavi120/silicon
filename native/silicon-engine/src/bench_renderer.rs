use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, AtomicUsize, Ordering};
use std::thread;

pub const WIDTH: usize = 960;
pub const HEIGHT: usize = 540;
pub const BUCKET_SIZE: usize = 32;
pub const SPP: usize = 1024;
const MAX_DEPTH: usize = 6;
const LAMP_POWER: f32 = 9.0;

#[derive(Clone, Copy)]
struct Vec3 {
    x: f32,
    y: f32,
    z: f32,
}

impl Vec3 {
    #[inline]
    const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
    #[inline]
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    #[inline]
    fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    #[inline]
    fn mul(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }
    #[inline]
    fn dot(self, o: Self) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    #[inline]
    fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    #[inline]
    fn len_sq(self) -> f32 {
        self.dot(self)
    }
    #[inline]
    fn norm(self) -> Self {
        self.mul(1.0 / self.len_sq().sqrt())
    }
    #[inline]
    fn reflect(self, n: Self) -> Self {
        self.sub(n.mul(2.0 * self.dot(n)))
    }
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mat {
    Diffuse,
    Metal,
    Glass,
    Light,
}

#[derive(Clone, Copy)]
struct Sphere {
    c: Vec3,
    r: f32,
    m: Mat,
    albedo: f32,
    rough: f32,
}

struct Camera {
    origin: Vec3,
    lower: Vec3,
    horizontal: Vec3,
    vertical: Vec3,
}

impl Camera {
    fn new() -> Self {
        let origin = Vec3::new(0.0, 2.1, -7.2);
        let target = Vec3::new(0.0, 0.75, 0.0);
        let vfov = 38.0 * PI / 180.0;
        let aspect = WIDTH as f32 / HEIGHT as f32;
        let hh = (vfov * 0.5).tan();
        let hw = aspect * hh;
        let w = origin.sub(target).norm();
        let u = Vec3::new(0.0, 1.0, 0.0).cross(w).norm();
        let v = w.cross(u);
        let lower = origin.sub(u.mul(hw)).add(v.mul(hh)).sub(w);
        let horizontal = u.mul(2.0 * hw);
        let vertical = v.mul(-2.0 * hh);
        Self {
            origin,
            lower,
            horizontal,
            vertical,
        }
    }

    #[inline]
    fn ray(&self, s: f32, t: f32) -> (Vec3, Vec3) {
        let d = self
            .lower
            .add(self.horizontal.mul(s))
            .add(self.vertical.mul(t))
            .sub(self.origin)
            .norm();
        (self.origin, d)
    }
}

const LAMP: Sphere = Sphere {
    c: Vec3::new(-4.0, 7.0, -3.0),
    r: 2.2,
    m: Mat::Light,
    albedo: 0.0,
    rough: 0.0,
};

fn build_scene() -> Vec<Sphere> {
    let mut s = vec![
        Sphere { c: Vec3::new(0.0, 1.1, 0.0), r: 1.1, m: Mat::Glass, albedo: 0.98, rough: 0.0 },
        Sphere { c: Vec3::new(-2.5, 0.9, 0.9), r: 0.9, m: Mat::Metal, albedo: 0.92, rough: 0.03 },
        Sphere { c: Vec3::new(2.4, 0.8, 0.7), r: 0.8, m: Mat::Diffuse, albedo: 0.85, rough: 0.0 },
        Sphere { c: Vec3::new(1.0, 0.45, -1.9), r: 0.45, m: Mat::Metal, albedo: 0.85, rough: 0.25 },
        Sphere { c: Vec3::new(-1.1, 0.35, -2.0), r: 0.35, m: Mat::Diffuse, albedo: 0.15, rough: 0.0 },
    ];
    for i in 0..14 {
        let a = i as f32 / 14.0 * TAU;
        let m = match i % 3 {
            0 => Mat::Metal,
            1 => Mat::Diffuse,
            _ => Mat::Glass,
        };
        s.push(Sphere {
            c: Vec3::new(a.cos() * 4.2, 0.28, a.sin() * 4.2 + 1.5),
            r: 0.28,
            m,
            albedo: if i % 2 == 0 { 0.9 } else { 0.3 },
            rough: 0.1,
        });
    }
    s
}

#[derive(Clone, Copy)]
pub struct Bucket {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

pub fn build_buckets() -> Vec<Bucket> {
    let mut list = Vec::new();
    let mut y = 0;
    while y < HEIGHT {
        let mut x = 0;
        while x < WIDTH {
            list.push(Bucket {
                x,
                y,
                w: BUCKET_SIZE.min(WIDTH - x),
                h: BUCKET_SIZE.min(HEIGHT - y),
            });
            x += BUCKET_SIZE;
        }
        y += BUCKET_SIZE;
    }
    list.sort_by(|a, b| {
        let da = (a.x as f64 + a.w as f64 * 0.5 - WIDTH as f64 * 0.5).powi(2)
            + ((a.y as f64 + a.h as f64 * 0.5 - HEIGHT as f64 * 0.5) * 1.6).powi(2);
        let db = (b.x as f64 + b.w as f64 * 0.5 - WIDTH as f64 * 0.5).powi(2)
            + ((b.y as f64 + b.h as f64 * 0.5 - HEIGHT as f64 * 0.5) * 1.6).powi(2);
        da.total_cmp(&db)
    });
    list
}

/// Wrapper Send/Sync para escrever regiões disjuntas do framebuffer BGRA32 e vetor de buckets ativos.
#[derive(Clone, Copy)]
struct PixelPtr(*mut i32);
impl PixelPtr {
    #[inline]
    fn get(self) -> *mut i32 {
        self.0
    }
}
unsafe impl Send for PixelPtr {}
unsafe impl Sync for PixelPtr {}

/// Renderiza uma passada completa do path tracer monocromático (mesma cena e semente do C#).
///
/// # Safety
/// `pixels` deve apontar para um buffer válido de `WIDTH * HEIGHT` inteiros `i32`.
/// `active`, `samples_done`, `buckets_done` e `cancel` (quando não nulos) devem permanecer válidos durante toda a chamada.
#[allow(clippy::too_many_arguments)]
pub unsafe fn render_pass(
    pixels: *mut i32,
    threads: usize,
    spp: usize,
    active: *mut i32,
    active_len: usize,
    samples_done: *const AtomicI64,
    buckets_done: *const AtomicI32,
    cancel: *const AtomicBool,
) -> bool {
    let scene = build_scene();
    let cam = Camera::new();
    let buckets = build_buckets();
    let next = AtomicUsize::new(0);
    let worker_count = threads.max(1);
    let pix = PixelPtr(pixels);
    let act = PixelPtr(active);
    let samples_ref = if samples_done.is_null() { None } else { Some(&*samples_done) };
    let buckets_ref_atomic = if buckets_done.is_null() { None } else { Some(&*buckets_done) };
    let cancel_ref = if cancel.is_null() { None } else { Some(&*cancel) };

    thread::scope(|scope| {
        for ti in 0..worker_count {
            let scene_ref = &scene;
            let cam_ref = &cam;
            let buckets_ref = &buckets;
            let next_ref = &next;
            scope.spawn(move || {
                loop {
                    if let Some(c) = cancel_ref {
                        if c.load(Ordering::Relaxed) {
                            break;
                        }
                    }
                    let b_idx = next_ref.fetch_add(1, Ordering::Relaxed);
                    if b_idx >= buckets_ref.len() {
                        break;
                    }
                    if !act.get().is_null() && ti < active_len {
                        act.get().add(ti).write_volatile(b_idx as i32);
                    }
                    let b = buckets_ref[b_idx];
                    render_bucket(pix.get(), b, spp, scene_ref, cam_ref, samples_ref, cancel_ref);
                    if let Some(bd) = buckets_ref_atomic {
                        bd.fetch_add(1, Ordering::Relaxed);
                    }
                }
                if !act.get().is_null() && ti < active_len {
                    act.get().add(ti).write_volatile(-1);
                }
            });
        }
    });

    match cancel_ref {
        Some(c) => !c.load(Ordering::Relaxed),
        None => true,
    }
}

unsafe fn render_bucket(
    pixels: *mut i32,
    b: Bucket,
    spp: usize,
    scene: &[Sphere],
    cam: &Camera,
    samples_done: Option<&AtomicI64>,
    cancel: Option<&AtomicBool>,
) {
    let inv_spp = 1.0 / spp.max(1) as f32;
    for y in b.y..(b.y + b.h) {
        if let Some(c) = cancel {
            if c.load(Ordering::Relaxed) {
                return;
            }
        }
        let row = y * WIDTH;
        for x in b.x..(b.x + b.w) {
            let mut seed = ((row + x) as u32).wrapping_mul(9781).wrapping_add(0x9E37_79B9);
            let mut sum = 0.0f32;
            for _ in 0..spp {
                let u = (x as f32 + rnd(&mut seed)) / WIDTH as f32;
                let v = (y as f32 + rnd(&mut seed)) / HEIGHT as f32;
                sum += trace(cam.ray(u, v), scene, &mut seed).min(4.0);
            }
            pixels.add(row + x).write(to_pixel(sum * inv_spp));
        }
        if let Some(sd) = samples_done {
            sd.fetch_add((b.w * spp) as i64, Ordering::Relaxed);
        }
    }
}

fn trace((mut o, mut d): (Vec3, Vec3), scene: &[Sphere], seed: &mut u32) -> f32 {
    let mut radiance = 0.0f32;
    let mut throughput = 1.0f32;
    let mut specular_bounce = true;

    for depth in 0..MAX_DEPTH {
        let Some((t, idx, is_lamp)) = intersect(o, d, scene) else {
            radiance += throughput * sky(d);
            break;
        };
        if is_lamp {
            if specular_bounce {
                radiance += throughput * LAMP_POWER;
            }
            break;
        }

        let p = o.add(d.mul(t));
        let (n, mat, albedo, rough) = if idx < 0 {
            let check = (((p.x * 0.9).floor() as i32 + (p.z * 0.9).floor() as i32) & 1) == 0;
            (Vec3::new(0.0, 1.0, 0.0), Mat::Diffuse, if check { 0.62 } else { 0.38 }, 0.0)
        } else {
            let sp = scene[idx as usize];
            (p.sub(sp.c).mul(1.0 / sp.r), sp.m, sp.albedo, sp.rough)
        };

        match mat {
            Mat::Diffuse => {
                radiance += throughput * albedo * direct_light(p, n, scene, seed);
                throughput *= albedo;
                d = cosine_hemisphere(n, seed);
                o = p.add(n.mul(1e-3));
                specular_bounce = false;
            }
            Mat::Metal => {
                let r = d.reflect(n).add(random_in_sphere(seed).mul(rough));
                if r.dot(n) <= 0.0 {
                    return radiance;
                }
                d = r.norm();
                o = p.add(n.mul(1e-3));
                throughput *= albedo;
                specular_bounce = true;
            }
            Mat::Glass => {
                const IOR: f32 = 1.5;
                let outside = d.dot(n) < 0.0;
                let nn = if outside { n } else { n.neg() };
                let eta = if outside { 1.0 / IOR } else { IOR };
                let cos = (-d.dot(nn)).min(1.0);
                let sin2 = eta * eta * (1.0 - cos * cos);
                let r0 = ((1.0 - IOR) / (1.0 + IOR)).powi(2);
                let fresnel = r0 + (1.0 - r0) * (1.0 - cos).powi(5);
                if sin2 > 1.0 || rnd(seed) < fresnel {
                    d = d.reflect(nn);
                    o = p.add(nn.mul(1e-3));
                } else {
                    d = d.mul(eta).add(nn.mul(eta * cos - (1.0 - sin2).sqrt())).norm();
                    o = p.sub(nn.mul(1e-3));
                }
                throughput *= albedo;
                specular_bounce = true;
            }
            Mat::Light => break,
        }

        if depth >= 3 {
            let q = (1.0 - throughput).max(0.05);
            if rnd(seed) < q {
                break;
            }
            throughput /= 1.0 - q;
        }
    }
    radiance
}

fn direct_light(p: Vec3, n: Vec3, scene: &[Sphere], seed: &mut u32) -> f32 {
    let to_c = LAMP.c.sub(p);
    let dist2 = to_c.len_sq();
    let cos_max = (1.0 - LAMP.r * LAMP.r / dist2).max(0.0).sqrt();
    let w = to_c.mul(1.0 / dist2.sqrt());

    let r1 = rnd(seed);
    let r2 = rnd(seed);
    let cos_t = 1.0 - r1 * (1.0 - cos_max);
    let sin_t = (1.0 - cos_t * cos_t).sqrt();
    let phi = TAU * r2;
    let (a, b) = basis(w);
    let dir = a.mul(phi.cos() * sin_t).add(b.mul(phi.sin() * sin_t)).add(w.mul(cos_t)).norm();

    let cos_n = dir.dot(n);
    if cos_n <= 0.0 {
        return 0.0;
    }
    match intersect(p.add(n.mul(1e-3)), dir, scene) {
        Some((_, _, true)) => LAMP_POWER * cos_n * 2.0 * (1.0 - cos_max),
        _ => 0.0,
    }
}

fn intersect(o: Vec3, d: Vec3, scene: &[Sphere]) -> Option<(f32, i32, bool)> {
    let mut t_min = f32::MAX;
    let mut idx = -2i32;
    let mut is_lamp = false;

    if d.y < -1e-6 {
        let t = -o.y / d.y;
        if t > 1e-4 && t < 60.0 {
            t_min = t;
            idx = -1;
        }
    }
    for (i, sp) in scene.iter().enumerate() {
        if let Some(t) = hit_sphere(sp, o, d, t_min) {
            t_min = t;
            idx = i as i32;
        }
    }
    if let Some(tl) = hit_sphere(&LAMP, o, d, t_min) {
        t_min = tl;
        is_lamp = true;
    }
    if idx != -2 || is_lamp {
        Some((t_min, idx, is_lamp))
    } else {
        None
    }
}

#[inline]
fn hit_sphere(s: &Sphere, o: Vec3, d: Vec3, t_max: f32) -> Option<f32> {
    let oc = o.sub(s.c);
    let b = oc.dot(d);
    let c = oc.len_sq() - s.r * s.r;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let sq = disc.sqrt();
    let mut t = -b - sq;
    if t < 1e-4 {
        t = -b + sq;
    }
    if t > 1e-4 && t < t_max {
        Some(t)
    } else {
        None
    }
}

#[inline]
fn sky(d: Vec3) -> f32 {
    0.06 + 0.22 * d.y.max(0.0)
}

#[inline]
fn rnd(s: &mut u32) -> f32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    (*s >> 8) as f32 * (1.0 / 16_777_216.0)
}

fn random_in_sphere(s: &mut u32) -> Vec3 {
    loop {
        let v = Vec3::new(rnd(s) * 2.0 - 1.0, rnd(s) * 2.0 - 1.0, rnd(s) * 2.0 - 1.0);
        if v.len_sq() < 1.0 {
            return v;
        }
    }
}

fn cosine_hemisphere(n: Vec3, s: &mut u32) -> Vec3 {
    let r1 = rnd(s);
    let r2 = rnd(s);
    let r = r1.sqrt();
    let phi = TAU * r2;
    let (a, b) = basis(n);
    a.mul(r * phi.cos())
        .add(b.mul(r * phi.sin()))
        .add(n.mul((1.0 - r1).sqrt()))
        .norm()
}

fn basis(n: Vec3) -> (Vec3, Vec3) {
    let up = if n.x.abs() > 0.9 {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let a = up.cross(n).norm();
    let b = n.cross(a);
    (a, b)
}

#[inline]
fn to_pixel(mut v: f32) -> i32 {
    v *= 1.1;
    v = v * (2.51 * v + 0.03) / (v * (2.43 * v + 0.59) + 0.14);
    let g = (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0 + 0.5) as i32;
    (0xFF00_0000u32 as i32) | (g << 16) | (g << 8) | g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buckets_cover_entire_frame() {
        let buckets = build_buckets();
        let area: usize = buckets.iter().map(|b| b.w * b.h).sum();
        assert_eq!(area, WIDTH * HEIGHT);
    }

    #[test]
    fn render_pass_produces_valid_bgra_pixels() {
        let mut buf = vec![0i32; WIDTH * HEIGHT];
        let samples = AtomicI64::new(0);
        let done = AtomicI32::new(0);
        let completed = unsafe {
            render_pass(buf.as_mut_ptr(), 2, 1, std::ptr::null_mut(), 0, &samples, &done, std::ptr::null())
        };
        assert!(completed);
        assert_eq!(samples.load(Ordering::Relaxed), (WIDTH * HEIGHT) as i64);
        assert_eq!(done.load(Ordering::Relaxed), build_buckets().len() as i32);
        assert!(buf.iter().all(|&p| (p as u32 & 0xFF00_0000) == 0xFF00_0000));
    }
}
