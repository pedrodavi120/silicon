use std::hint::black_box;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Instant;

/// Gerador determinístico xorshift64 para a permutação de Sattolo (sem dependências externas).
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn next_usize(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        (self.next_u64() as usize) % bound
    }
}

/// Mede latência média de acesso à RAM (ns) usando pointer chasing em um único ciclo
/// (permutação de Sattolo) com stride de 64 bytes (uma linha de cache por nó).
pub fn measure_latency_ns(bytes: usize, steps: usize, cancel: Option<&AtomicBool>) -> f64 {
    let min_bytes = 64 * 16;
    let total_bytes = bytes.max(min_bytes);
    let n = total_bytes / std::mem::size_of::<usize>();
    let lines = (n / 8).max(2);

    let mut next = vec![0usize; lines * 8];
    let mut order: Vec<usize> = (0..lines).collect();
    let mut rng = Rng(42);

    for i in (1..lines).rev() {
        let j = rng.next_usize(i);
        order.swap(i, j);
    }
    for i in 0..lines {
        next[order[i] * 8] = order[(i + 1) % lines] * 8;
    }

    // Aquecimento de TLB e páginas físicas.
    let warmup = 200_000.min(lines * 4);
    let mut p = 0usize;
    for _ in 0..warmup {
        p = next[p];
    }

    let target_steps = steps.max(1);
    let start = Instant::now();
    let mut done = 0usize;
    for i in 0..target_steps {
        p = next[p];
        done = i + 1;
        if (i & 0xFFFFF) == 0 {
            if let Some(flag) = cancel {
                if flag.load(Ordering::Relaxed) {
                    break;
                }
            }
        }
    }
    let elapsed_ns = start.elapsed().as_secs_f64() * 1e9;
    black_box(p);
    elapsed_ns / (done.max(1) as f64)
}

/// Mede banda de leitura (soma) e de cópia multi-thread em GB/s (melhor de `reps` repetições).
pub fn measure_bandwidth(
    bytes: usize,
    reps: usize,
    cancel: Option<&AtomicBool>,
) -> (f64, f64) {
    let threads = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .max(1);

    let elem_size = std::mem::size_of::<u64>();
    let raw_n = (bytes / elem_size).max(threads * 4);
    // Garante múltiplo exato de threads para particionamento sem sobras.
    let per = (raw_n / threads).max(4);
    let n = per * threads;
    let total_bytes = (n * elem_size) as f64;

    let mut src = vec![0u64; n];
    let mut dst = vec![0u64; n];

    // Inicializa em paralelo para garantir *first-touch* distribuído entre páginas.
    thread::scope(|scope| {
        for (t, chunk) in src.chunks_mut(per).enumerate() {
            scope.spawn(move || {
                let v = (t as u64) + 1;
                chunk.fill(v);
            });
        }
    });

    let mut best_read = 0.0f64;
    let mut best_copy = 0.0f64;

    for _ in 0..reps.max(1) {
        if let Some(flag) = cancel {
            if flag.load(Ordering::Relaxed) {
                break;
            }
        }

        // Leitura multi-thread com 4 acumuladores independentes (ILP).
        let start = Instant::now();
        let checksum: u64 = thread::scope(|scope| {
            let handles: Vec<_> = src
                .chunks(per)
                .map(|chunk| {
                    scope.spawn(move || {
                        let (mut s0, mut s1, mut s2, mut s3) = (0u64, 0u64, 0u64, 0u64);
                        let mut iter = chunk.chunks_exact(4);
                        for c in &mut iter {
                            s0 = s0.wrapping_add(c[0]);
                            s1 = s1.wrapping_add(c[1]);
                            s2 = s2.wrapping_add(c[2]);
                            s3 = s3.wrapping_add(c[3]);
                        }
                        let rem: u64 = iter.remainder().iter().copied().sum();
                        s0.wrapping_add(s1)
                            .wrapping_add(s2)
                            .wrapping_add(s3)
                            .wrapping_add(rem)
                    })
                })
                .collect();
            handles.into_iter().fold(0u64, |acc, h| {
                acc.wrapping_add(h.join().unwrap_or(0))
            })
        });
        black_box(checksum);
        let read_s = start.elapsed().as_secs_f64();
        if read_s > 0.0 {
            best_read = best_read.max(total_bytes / read_s / 1e9);
        }

        // Cópia multi-thread (conta leitura + escrita: 2x bytes).
        let start = Instant::now();
        thread::scope(|scope| {
            for (s, d) in src.chunks(per).zip(dst.chunks_mut(per)) {
                scope.spawn(move || {
                    d.copy_from_slice(s);
                });
            }
        });
        black_box(dst[0]);
        let copy_s = start.elapsed().as_secs_f64();
        if copy_s > 0.0 {
            best_copy = best_copy.max(2.0 * total_bytes / copy_s / 1e9);
        }
    }

    (best_read, best_copy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latency_returns_positive_finite_ns() {
        let ns = measure_latency_ns(1 << 20, 50_000, None);
        assert!(ns.is_finite() && ns > 0.0, "latência inválida: {ns}");
    }

    #[test]
    fn latency_respects_cancel_flag() {
        let flag = AtomicBool::new(true);
        let ns = measure_latency_ns(1 << 20, 5_000_000, Some(&flag));
        assert!(ns.is_finite() && ns >= 0.0);
    }

    #[test]
    fn bandwidth_returns_positive_read_and_copy() {
        let (read, copy) = measure_bandwidth(16 << 20, 2, None);
        assert!(read.is_finite() && read > 0.0, "read inválido: {read}");
        assert!(copy.is_finite() && copy > 0.0, "copy inválido: {copy}");
    }
}
