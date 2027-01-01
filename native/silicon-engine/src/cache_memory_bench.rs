use std::hint::black_box;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

use crate::memory_bench::measure_latency_ns;

/// Tamanhos padrão para a escada de cache e memória (L1 → L2 → L3 → RAM).
pub const DEFAULT_SWEEP_SIZES: [usize; 10] = [
    4 << 10,    // 4 KB
    16 << 10,   // 16 KB
    32 << 10,   // 32 KB
    64 << 10,   // 64 KB
    256 << 10,  // 256 KB
    1 << 20,    // 1 MB
    4 << 20,    // 4 MB
    16 << 20,   // 16 MB
    64 << 20,   // 64 MB
    256 << 20,  // 256 MB
];

/// Ponto medido no sweep de cache e memória (compatível com layout C ABI).
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct SweepPoint {
    pub bytes: u64,
    pub latency_ns: f64,
    pub read_gbs: f64,
    pub write_gbs: f64,
    pub copy_gbs: f64,
}

/// Mede banda single-thread de leitura, escrita pura e cópia em GB/s para um tamanho de buffer.
pub fn measure_single_bandwidth(bytes: usize) -> (f64, f64, f64) {
    let elem = std::mem::size_of::<u64>();
    let n = (bytes / elem).max(64);
    let actual_bytes = (n * elem) as f64;
    let mut src = vec![1u64; n];
    let mut dst = vec![0u64; n];

    // Número de repetições inversamente proporcional ao tamanho para manter cada ponto rápido e preciso.
    let target_total = 256.0 * 1024.0 * 1024.0;
    let reps = ((target_total / actual_bytes) as usize).clamp(3, 4096);

    // Leitura pura (ILP 4x)
    let t0 = Instant::now();
    let mut acc = 0u64;
    for _ in 0..reps {
        let mut iter = src.chunks_exact(4);
        let (mut s0, mut s1, mut s2, mut s3) = (0u64, 0u64, 0u64, 0u64);
        for c in &mut iter {
            s0 = s0.wrapping_add(c[0]);
            s1 = s1.wrapping_add(c[1]);
            s2 = s2.wrapping_add(c[2]);
            s3 = s3.wrapping_add(c[3]);
        }
        acc = acc.wrapping_add(s0 ^ s1 ^ s2 ^ s3);
    }
    black_box(acc);
    let read_s = t0.elapsed().as_secs_f64();
    let read_gbs = if read_s > 0.0 {
        (actual_bytes * reps as f64) / read_s / 1e9
    } else {
        0.0
    };

    // Escrita pura
    let t1 = Instant::now();
    for r in 0..reps {
        let val = (r as u64).wrapping_add(1);
        src.fill(val);
        black_box(src[0]);
    }
    let write_s = t1.elapsed().as_secs_f64();
    let write_gbs = if write_s > 0.0 {
        (actual_bytes * reps as f64) / write_s / 1e9
    } else {
        0.0
    };

    // Cópia (conta leitura + escrita = 2x bytes)
    let t2 = Instant::now();
    for _ in 0..reps {
        dst.copy_from_slice(&src);
        black_box(dst[0]);
    }
    let copy_s = t2.elapsed().as_secs_f64();
    let copy_gbs = if copy_s > 0.0 {
        (2.0 * actual_bytes * reps as f64) / copy_s / 1e9
    } else {
        0.0
    };

    (read_gbs, write_gbs, copy_gbs)
}

/// Executa o sweep padrão L1 → L2 → L3 → RAM.
pub fn run_default_sweep(cancel: Option<&AtomicBool>) -> Vec<SweepPoint> {
    let mut out = Vec::with_capacity(DEFAULT_SWEEP_SIZES.len());
    for &bytes in &DEFAULT_SWEEP_SIZES {
        if let Some(flag) = cancel {
            if flag.load(Ordering::Relaxed) {
                break;
            }
        }
        let steps = if bytes <= (256 << 10) {
            1_000_000
        } else if bytes <= (16 << 20) {
            2_000_000
        } else {
            4_000_000
        };
        let latency_ns = measure_latency_ns(bytes, steps, cancel);
        let (read_gbs, write_gbs, copy_gbs) = measure_single_bandwidth(bytes);
        out.push(SweepPoint {
            bytes: bytes as u64,
            latency_ns,
            read_gbs,
            write_gbs,
            copy_gbs,
        });
    }
    out
}

/// Mede a latência média de ida (one-way, em ns) de ping-pong atômico entre duas threads.
/// Útil para observar custo de coerência entre cores/CCDs/P-E cores.
pub fn measure_inter_core_latency_ns(iterations: usize, cancel: Option<&AtomicBool>) -> f64 {
    let iters = iterations.max(1_000) as u64;
    let ping = Arc::new(AtomicU64::new(0));
    let pong = Arc::new(AtomicU64::new(0));
    let stop = Arc::new(AtomicBool::new(false));

    let ping_t = Arc::clone(&ping);
    let pong_t = Arc::clone(&pong);
    let stop_t = Arc::clone(&stop);

    let worker = thread::spawn(move || {
        let mut expected = 1u64;
        while expected <= iters {
            if stop_t.load(Ordering::Relaxed) {
                break;
            }
            if ping_t.load(Ordering::Acquire) >= expected {
                pong_t.store(expected, Ordering::Release);
                expected += 1;
            } else {
                std::hint::spin_loop();
            }
        }
    });

    let start = Instant::now();
    let mut done = 0u64;
    for i in 1..=iters {
        if (i & 0x3FFF) == 0 {
            if let Some(c) = cancel {
                if c.load(Ordering::Relaxed) {
                    stop.store(true, Ordering::Relaxed);
                    break;
                }
            }
        }
        ping.store(i, Ordering::Release);
        while pong.load(Ordering::Acquire) < i {
            if stop.load(Ordering::Relaxed) {
                break;
            }
            std::hint::spin_loop();
        }
        done = i;
    }
    let elapsed_ns = start.elapsed().as_secs_f64() * 1e9;
    stop.store(true, Ordering::Relaxed);
    let _ = worker.join();

    if done == 0 {
        0.0
    } else {
        // Um round-trip tem 2 transferências de cache line (ida e volta).
        elapsed_ns / (2.0 * done as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_bandwidth_returns_positive_read_write_copy() {
        let (r, w, c) = measure_single_bandwidth(64 << 10);
        assert!(r.is_finite() && r > 0.0);
        assert!(w.is_finite() && w > 0.0);
        assert!(c.is_finite() && c > 0.0);
    }

    #[test]
    fn inter_core_latency_returns_positive_ns() {
        let ns = measure_inter_core_latency_ns(5_000, None);
        assert!(ns.is_finite() && ns > 0.0, "latência inter-core inválida: {ns}");
    }

    #[test]
    fn default_sweep_sizes_are_strictly_ascending() {
        for pair in DEFAULT_SWEEP_SIZES.windows(2) {
            assert!(pair[0] < pair[1]);
        }
    }
}
