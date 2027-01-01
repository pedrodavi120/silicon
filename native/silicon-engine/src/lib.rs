pub mod bench_renderer;
pub mod cache_memory_bench;
pub mod game_sim_bench;
pub mod memory_bench;
pub mod stats;
pub mod stress_tester;
pub mod workloads_bench;

use std::ffi::c_char;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64};

use cache_memory_bench::SweepPoint;
use game_sim_bench::GameSimState;
use stress_tester::RamVerifyReport;
use workloads_bench::WorkloadsResult;

const ENGINE_VERSION: &[u8] = b"0.6.0\0";

/// Retorna a versão do motor nativo Rust (ponteiro estático terminado em NUL).
#[no_mangle]
pub extern "C" fn silicon_engine_version() -> *const c_char {
    ENGINE_VERSION.as_ptr() as *const c_char
}

/// Mede a latência de RAM (ns) usando permutação de Sattolo em Rust (sem pausas de GC).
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

/// Cria uma instância do simulador de 30 mil unidades (layout SoA em Rust).
#[no_mangle]
pub extern "C" fn silicon_gamesim_create() -> *mut GameSimState {
    Box::into_raw(Box::new(GameSimState::new()))
}

/// Destrói uma instância criada por `silicon_gamesim_create`.
///
/// # Safety
/// `state` deve ser nulo ou um ponteiro válido ainda não liberado retornado por `silicon_gamesim_create`.
#[no_mangle]
pub unsafe extern "C" fn silicon_gamesim_destroy(state: *mut GameSimState) {
    if !state.is_null() {
        drop(Box::from_raw(state));
    }
}

/// Reinicia o estado da simulação com a semente determinística padrão.
///
/// # Safety
/// `state` deve ser um ponteiro válido retornado por `silicon_gamesim_create`.
#[no_mangle]
pub unsafe extern "C" fn silicon_gamesim_reset(state: *mut GameSimState) {
    if !state.is_null() {
        (*state).reset();
    }
}

/// Avança um frame da simulação e copia `x`, `y` e `team` para os buffers da UI (quando não nulos).
///
/// # Safety
/// `state` deve ser válido; os buffers de saída não nulos devem comportar `game_sim_bench::ENTITIES` elementos.
#[no_mangle]
pub unsafe extern "C" fn silicon_gamesim_step(
    state: *mut GameSimState,
    threads: u32,
    out_main_ms: *mut f64,
    out_par_ms: *mut f64,
    out_x: *mut f32,
    out_y: *mut f32,
    out_team: *mut u8,
) -> i32 {
    if state.is_null() {
        return -1;
    }
    let sim = &mut *state;
    let (main_ms, par_ms) = sim.step(threads as usize);
    if !out_main_ms.is_null() {
        *out_main_ms = main_ms;
    }
    if !out_par_ms.is_null() {
        *out_par_ms = par_ms;
    }
    if !out_x.is_null() {
        std::ptr::copy_nonoverlapping(sim.x.as_ptr(), out_x, game_sim_bench::ENTITIES);
    }
    if !out_y.is_null() {
        std::ptr::copy_nonoverlapping(sim.y.as_ptr(), out_y, game_sim_bench::ENTITIES);
    }
    if !out_team.is_null() {
        std::ptr::copy_nonoverlapping(sim.team.as_ptr(), out_team, game_sim_bench::ENTITIES);
    }
    0
}

/// Renderiza uma passada completa do path tracer monocromático (960×540, buckets 32×32).
/// Retorna `1` se concluído ou `0` se cancelado / parâmetros inválidos.
///
/// # Safety
/// Todos os ponteiros não nulos devem permanecer válidos e alinhados durante a chamada.
#[no_mangle]
pub unsafe extern "C" fn silicon_bench_render_pass(
    pixels: *mut i32,
    threads: u32,
    spp: u32,
    active: *mut i32,
    active_len: u32,
    samples_done: *const AtomicI64,
    buckets_done: *const AtomicI32,
    cancel: *const AtomicBool,
) -> i32 {
    if pixels.is_null() {
        return 0;
    }
    let ok = bench_renderer::render_pass(
        pixels,
        threads as usize,
        spp as usize,
        active,
        active_len as usize,
        samples_done,
        buckets_done,
        cancel,
    );
    if ok { 1 } else { 0 }
}

/// Executa o loop nativo de carga sintética de CPU (FMA/sqrt/sin + inteiros) até `cancel != 0`.
///
/// # Safety
/// Se `cancel` não for nulo, deve apontar para um `u8` válido durante toda a chamada.
#[no_mangle]
pub unsafe extern "C" fn silicon_stress_cpu(seed: u64, cancel: *const AtomicBool) {
    let flag = if cancel.is_null() { None } else { Some(&*cancel) };
    stress_tester::run_cpu_stress(seed, flag);
}

/// Preenche e verifica um bloco de RAM em Rust, retornando o número de erros encontrados.
///
/// # Safety
/// `buf` deve apontar para um bloco válido e gravável de `len` inteiros `u64`.
#[no_mangle]
pub unsafe extern "C" fn silicon_stress_ram_pass(buf: *mut u64, len: usize, pattern: u64) -> u64 {
    if buf.is_null() || len == 0 {
        return 0;
    }
    let slice = std::slice::from_raw_parts_mut(buf, len);
    stress_tester::ram_fill_and_verify(slice, pattern)
}

/// Executa o sweep padrão L1 -> L2 -> L3 -> RAM e grava até `max_points` pontos em `out_points`.
/// Retorna o número de pontos efetivamente preenchidos.
///
/// # Safety
/// `out_points` deve comportar ao menos `max_points` structs `SweepPoint`.
/// Se `cancel` não for nulo, deve apontar para um `u8` válido durante toda a chamada.
#[no_mangle]
pub unsafe extern "C" fn silicon_cache_sweep_default(
    out_points: *mut SweepPoint,
    max_points: u32,
    cancel: *const AtomicBool,
) -> u32 {
    if out_points.is_null() || max_points == 0 {
        return 0;
    }
    let flag = if cancel.is_null() { None } else { Some(&*cancel) };
    let points = cache_memory_bench::run_default_sweep(flag);
    let count = points.len().min(max_points as usize);
    std::ptr::copy_nonoverlapping(points.as_ptr(), out_points, count);
    count as u32
}

/// Mede a latência one-way (ns) de ping-pong atômico entre duas threads.
///
/// # Safety
/// Se `cancel` não for nulo, deve apontar para um `u8` válido durante toda a chamada.
#[no_mangle]
pub unsafe extern "C" fn silicon_inter_core_latency_ns(
    iterations: u64,
    cancel: *const AtomicBool,
) -> f64 {
    let flag = if cancel.is_null() { None } else { Some(&*cancel) };
    cache_memory_bench::measure_inter_core_latency_ns(iterations as usize, flag)
}

/// Executa CPU Core Cycling (no Windows usa `SetThreadAffinityMask` por núcleo lógico).
///
/// # Safety
/// Se `cancel` não for nulo, deve apontar para um `u8` válido durante toda a chamada.
#[no_mangle]
pub unsafe extern "C" fn silicon_stress_cpu_core_cycle(
    logical_cores: u32,
    dwell_ms: u64,
    cancel: *const AtomicBool,
) {
    let flag = if cancel.is_null() { None } else { Some(&*cancel) };
    stress_tester::run_core_cycle_stress(logical_cores as usize, dwell_ms, flag);
}

/// Executa múltiplos padrões determinísticos de RAM (MemTest86 / TestMem5) e preenche `out_report`.
///
/// # Safety
/// `buf` deve apontar para um bloco válido de `len` inteiros `u64` e `out_report` para um `RamVerifyReport` válido.
#[no_mangle]
pub unsafe extern "C" fn silicon_stress_ram_multi_pattern(
    buf: *mut u64,
    len: usize,
    out_report: *mut RamVerifyReport,
) -> i32 {
    if buf.is_null() || out_report.is_null() || len == 0 {
        return -1;
    }
    let slice = std::slice::from_raw_parts_mut(buf, len);
    *out_report = stress_tester::ram_multi_pattern_verify(slice);
    0
}

/// Executa a suíte de cargas reais estilo Geekbench (SHA-256, compressão, GEMM FP32, parsing).
///
/// # Safety
/// `out_result` deve ser um ponteiro válido para escrita de um `WorkloadsResult`.
#[no_mangle]
pub unsafe extern "C" fn silicon_run_workloads(out_result: *mut WorkloadsResult) -> i32 {
    if out_result.is_null() {
        return -1;
    }
    *out_result = workloads_bench::run_workloads();
    0
}
