use std::hint::black_box;
use std::sync::atomic::{AtomicBool, Ordering};

/// Executa um ciclo de carga de CPU (FMA/sqrt/sin + inteiros) sobre um buffer que cabe em L1/L2.
/// Retorna imediatamente quando `cancel` for sinalizado.
pub fn run_cpu_stress(seed: u64, cancel: Option<&AtomicBool>) {
    let mut buf = [0.0f64; 4096];
    for (i, slot) in buf.iter_mut().enumerate() {
        *slot = (i as f64) + (seed as f64) + 1.0;
    }
    let mut x = seed.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);

    loop {
        if let Some(c) = cancel {
            if c.load(Ordering::Relaxed) {
                break;
            }
        }
        for _ in 0..64 {
            for (i, slot) in buf.iter_mut().enumerate() {
                let mut v = *slot;
                v = v.mul_add(1.000_000_1, 0.5);
                v = (v * v + 1.0).sqrt() + v.sin() * 1e-3;
                *slot = if v > 1e12 { (i + 1) as f64 } else { v };

                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
            }
        }
        if x == 0 {
            buf[0] = 0.0;
        }
    }
    black_box((buf[0], x));
}

/// Preenche e verifica um bloco de RAM com padrão determinístico XOR, retornando o número de erros detectados.
pub fn ram_fill_and_verify(buf: &mut [u64], pattern: u64) -> u64 {
    for (i, slot) in buf.iter_mut().enumerate() {
        *slot = pattern ^ (i as u64);
    }
    let mut errors = 0u64;
    for (i, &val) in buf.iter().enumerate() {
        if val != (pattern ^ (i as u64)) {
            errors += 1;
        }
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_stress_stops_when_cancelled() {
        let cancel = AtomicBool::new(true);
        run_cpu_stress(7, Some(&cancel));
    }

    #[test]
    fn ram_fill_and_verify_reports_zero_errors_on_healthy_slice() {
        let mut buf = vec![0u64; 16_384];
        let errors = ram_fill_and_verify(&mut buf, 0x9E37_79B9_7F4A_7C15);
        assert_eq!(errors, 0);
    }
}
