use std::hint::black_box;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Relatório de verificação de RAM compatível com C ABI.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RamVerifyReport {
    pub total_errors: u64,
    pub first_error_index: u64,
    pub expected: u64,
    pub actual: u64,
    pub pattern_id: u32,
}

/// Padrões determinísticos de teste de memória (estilo MemTest86 / TestMem5).
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RamPattern {
    XorLinear = 0,
    WalkingOnes = 1,
    WalkingZeros = 2,
    Checkerboard = 3,
    MovingInversions = 4,
}

pub const ALL_RAM_PATTERNS: [RamPattern; 5] = [
    RamPattern::XorLinear,
    RamPattern::WalkingOnes,
    RamPattern::WalkingZeros,
    RamPattern::Checkerboard,
    RamPattern::MovingInversions,
];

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
        run_cpu_burst(&mut buf, &mut x);
    }
    black_box((buf[0], x));
}

#[inline]
fn run_cpu_burst(buf: &mut [f64; 4096], x: &mut u64) {
    for _ in 0..64 {
        for (i, slot) in buf.iter_mut().enumerate() {
            let mut v = *slot;
            v = v.mul_add(1.000_000_1, 0.5);
            v = (v * v + 1.0).sqrt() + v.sin() * 1e-3;
            *slot = if v > 1e12 { (i + 1) as f64 } else { v };

            *x ^= *x << 13;
            *x ^= *x >> 7;
            *x ^= *x << 17;
        }
    }
    if *x == 0 {
        buf[0] = 0.0;
    }
}

#[cfg(windows)]
extern "system" {
    fn GetCurrentThread() -> isize;
    fn SetThreadAffinityMask(thread: isize, mask: usize) -> usize;
}

/// Aplica afinidade de thread para um núcleo lógico específico.
/// No Windows usa `SetThreadAffinityMask` (`kernel32`); no Linux, pendente de `sched_setaffinity`.
#[cfg(windows)]
fn pin_current_thread(core_index: usize) -> bool {
    if core_index >= (std::mem::size_of::<usize>() * 8) {
        return false;
    }
    let mask = 1usize << core_index;
    unsafe { SetThreadAffinityMask(GetCurrentThread(), mask) != 0 }
}

#[cfg(not(windows))]
fn pin_current_thread(_core_index: usize) -> bool {
    false
}

/// Executa CPU Core Cycling: percorre os núcleos lógicos aplicando carga de CPU por `dwell_ms` ms em cada um.
/// Útil para validar estabilidade de undervolt / PBO / Curve Optimizer núcleo por núcleo no Windows.
pub fn run_core_cycle_stress(logical_cores: usize, dwell_ms: u64, cancel: Option<&AtomicBool>) {
    let cores = logical_cores.max(1).min(std::mem::size_of::<usize>() * 8);
    let dwell = Duration::from_millis(dwell_ms.max(10));
    let mut buf = [0.0f64; 4096];
    let mut core = 0usize;

    loop {
        if let Some(c) = cancel {
            if c.load(Ordering::Relaxed) {
                break;
            }
        }
        let _pinned = pin_current_thread(core);
        for (i, slot) in buf.iter_mut().enumerate() {
            *slot = (i as f64) + (core as f64) + 1.0;
        }
        let mut x = (core as u64).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let deadline = Instant::now() + dwell;
        while Instant::now() < deadline {
            if let Some(c) = cancel {
                if c.load(Ordering::Relaxed) {
                    return;
                }
            }
            run_cpu_burst(&mut buf, &mut x);
        }
        black_box((buf[0], x));
        core = (core + 1) % cores;
    }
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

#[inline]
fn pattern_word(pat: RamPattern, idx: usize) -> u64 {
    match pat {
        RamPattern::XorLinear => 0x9E37_79B9_7F4A_7C15u64 ^ (idx as u64),
        RamPattern::WalkingOnes => 1u64 << (idx & 63),
        RamPattern::WalkingZeros => !(1u64 << (idx & 63)),
        RamPattern::Checkerboard => {
            if (idx & 1) == 0 {
                0x5555_5555_5555_5555u64
            } else {
                0xAAAA_AAAA_AAAA_AAAAu64
            }
        }
        RamPattern::MovingInversions => {
            if (idx & 1) == 0 {
                0x0000_FFFF_0000_FFFFu64
            } else {
                0xFFFF_0000_FFFF_0000u64
            }
        }
    }
}

/// Executa uma passada completa de múltiplos padrões de RAM (estilo MemTest86 / TestMem5)
/// e retorna o primeiro erro detalhado (índice, esperado vs. lido, padrão) caso exista.
pub fn ram_multi_pattern_verify(buf: &mut [u64]) -> RamVerifyReport {
    let mut report = RamVerifyReport::default();
    if buf.is_empty() {
        return report;
    }

    for pat in ALL_RAM_PATTERNS {
        for (i, slot) in buf.iter_mut().enumerate() {
            *slot = pattern_word(pat, i);
        }
        for (i, &actual) in buf.iter().enumerate() {
            let expected = pattern_word(pat, i);
            if actual != expected {
                if report.total_errors == 0 {
                    report.first_error_index = i as u64;
                    report.expected = expected;
                    report.actual = actual;
                    report.pattern_id = pat as u32;
                }
                report.total_errors += 1;
            }
        }
        // Para MovingInversions, verifica também a inversão complementar bit-a-bit.
        if pat == RamPattern::MovingInversions {
            for (i, slot) in buf.iter_mut().enumerate() {
                *slot = !pattern_word(pat, i);
            }
            for (i, &actual) in buf.iter().enumerate() {
                let expected = !pattern_word(pat, i);
                if actual != expected {
                    if report.total_errors == 0 {
                        report.first_error_index = i as u64;
                        report.expected = expected;
                        report.actual = actual;
                        report.pattern_id = pat as u32;
                    }
                    report.total_errors += 1;
                }
            }
        }
    }
    report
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
    fn core_cycle_stress_stops_when_cancelled() {
        let cancel = AtomicBool::new(true);
        run_core_cycle_stress(4, 10, Some(&cancel));
    }

    #[test]
    fn ram_fill_and_verify_reports_zero_errors_on_healthy_slice() {
        let mut buf = vec![0u64; 16_384];
        let errors = ram_fill_and_verify(&mut buf, 0x9E37_79B9_7F4A_7C15);
        assert_eq!(errors, 0);
    }

    #[test]
    fn ram_multi_pattern_reports_zero_errors_on_healthy_slice() {
        let mut buf = vec![0u64; 8_192];
        let report = ram_multi_pattern_verify(&mut buf);
        assert_eq!(report.total_errors, 0);
    }
}
