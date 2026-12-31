pub mod memory_bench;

use std::ffi::c_char;
use std::sync::atomic::AtomicBool;

const ENGINE_VERSION: &[u8] = b"0.1.0\0";

/// Retorna a versão do motor nativo Rust (ponteiro estático terminado em NUL).
#[no_mangle]
pub extern "C" fn silicon_engine_version() -> *const c_char {
    ENGINE_VERSION.as_ptr() as *const c_char
}

/// Mede a latência de RAM (ns) usando permutação de Sattolo em Rust (sem pausas de GC).
/// `cancel`: ponteiro opcional para um byte atômico de cancelamento (0 = continua, !=0 = para).
///
/// # Safety
/// Se `cancel` não for nulo, deve apontar para um `u8` válido durante toda a execução da chamada.
#[no_mangle]
pub unsafe extern "C" fn silicon_memory_latency_ns(
    bytes: u64,
    steps: u64,
    cancel: *const AtomicBool,
) -> f64 {
    let flag = if cancel.is_null() {
        None
    } else {
        Some(&*cancel)
    };
    memory_bench::measure_latency_ns(bytes as usize, steps as usize, flag)
}

/// Mede a banda de leitura e cópia de RAM (GB/s) em paralelo com `std::thread::scope`.
///
/// # Safety
/// `out_read_gbs` e `out_copy_gbs` devem ser ponteiros válidos para escrita.
/// Se `cancel` não for nulo, deve apontar para um `u8` válido durante toda a execução da chamada.
#[no_mangle]
pub unsafe extern "C" fn silicon_memory_bandwidth(
    bytes: u64,
    reps: u32,
    cancel: *const AtomicBool,
    out_read_gbs: *mut f64,
    out_copy_gbs: *mut f64,
) -> i32 {
    if out_read_gbs.is_null() || out_copy_gbs.is_null() {
        return -1;
    }
    let flag = if cancel.is_null() {
        None
    } else {
        Some(&*cancel)
    };
    let (read, copy) = memory_bench::measure_bandwidth(bytes as usize, reps as usize, flag);
    *out_read_gbs = read;
    *out_copy_gbs = copy;
    0
}
