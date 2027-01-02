use std::env;
use std::ffi::CStr;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicI64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use silicon_engine::bench_renderer;
use silicon_engine::game_sim_bench::{self, GameSimState};
use silicon_engine::memory_bench;
use silicon_engine::stress_tester;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_LATENCY_MB: usize = 64;
const DEFAULT_BANDWIDTH_MB: usize = 256;
const DEFAULT_LATENCY_STEPS: usize = 20_000_000;
const DEFAULT_BANDWIDTH_REPS: usize = 3;
const DEFAULT_CPU_SPP: usize = 16;
const DEFAULT_SIM_SECONDS: u64 = 5;
const DEFAULT_STRESS_SECONDS: u64 = 10;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Version,
    Info,
    BenchCache,
    BenchWorkloads,
    BenchMemory {
        bytes_mb: Option<usize>,
    },
    BenchCpu {
        spp: usize,
        threads: Option<usize>,
    },
    BenchSim {
        seconds: u64,
        threads: Option<usize>,
    },
    Stress {
        seconds: u64,
        threads: Option<usize>,
        ram_mb: usize,
        multi_pattern: bool,
    },
    Help,
}

fn default_threads() -> usize {
    thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .max(1)
}

fn engine_version() -> &'static str {
    let ptr = silicon_engine::silicon_engine_version();
    if ptr.is_null() {
        return "unknown";
    }
    // SAFETY: silicon_engine_version returns a static NUL-terminated ASCII string.
    unsafe { CStr::from_ptr(ptr) }.to_str().unwrap_or("unknown")
}

fn parse_positive_usize(flag: &str, value: Option<&str>) -> Result<usize, String> {
    let raw = value.ok_or_else(|| format!("Missing value for {flag}"))?;
    let parsed: usize = raw
        .parse()
        .map_err(|_| format!("Invalid integer for {flag}: {raw}"))?;
    if parsed == 0 {
        return Err(format!("{flag} must be greater than 0"));
    }
    Ok(parsed)
}

fn parse_non_negative_usize(flag: &str, value: Option<&str>) -> Result<usize, String> {
    let raw = value.ok_or_else(|| format!("Missing value for {flag}"))?;
    raw.parse()
        .map_err(|_| format!("Invalid integer for {flag}: {raw}"))
}

fn parse_positive_u64(flag: &str, value: Option<&str>) -> Result<u64, String> {
    let raw = value.ok_or_else(|| format!("Missing value for {flag}"))?;
    let parsed: u64 = raw
        .parse()
        .map_err(|_| format!("Invalid integer for {flag}: {raw}"))?;
    if parsed == 0 {
        return Err(format!("{flag} must be greater than 0"));
    }
    Ok(parsed)
}

fn parse_args(args: &[String]) -> Result<Command, String> {
    if args.is_empty() {
        return Ok(Command::Help);
    }

    match args[0].as_str() {
        "version" | "--version" | "-V" => Ok(Command::Version),
        "info" => {
            if args.len() > 1 {
                return Err(format!("Unexpected argument for info: {}", args[1]));
            }
            Ok(Command::Info)
        }
        "help" | "--help" | "-h" => Ok(Command::Help),
        "bench" => {
            if args.len() < 2 {
                return Err(
                    "Missing bench subcommand (expected: memory, cpu, sim, cache, or workloads)"
                        .to_string(),
                );
            }
            let sub = args[1].as_str();
            let rest = &args[2..];
            match sub {
                "cache" if rest.is_empty() => Ok(Command::BenchCache),
                "workloads" if rest.is_empty() => Ok(Command::BenchWorkloads),
                "cache" | "workloads" => Err(format!("Unexpected argument for bench {sub}: {}", rest[0])),
                "memory" => {
                    let mut bytes_mb = None;
                    let mut i = 0;
                    while i < rest.len() {
                        match rest[i].as_str() {
                            "--bytes-mb" => {
                                bytes_mb = Some(parse_positive_usize(
                                    "--bytes-mb",
                                    rest.get(i + 1).map(String::as_str),
                                )?);
                                i += 2;
                            }
                            other => {
                                return Err(format!("Unknown flag for bench memory: {other}"));
                            }
                        }
                    }
                    Ok(Command::BenchMemory { bytes_mb })
                }
                "cpu" => {
                    let mut spp = DEFAULT_CPU_SPP;
                    let mut threads = None;
                    let mut i = 0;
                    while i < rest.len() {
                        match rest[i].as_str() {
                            "--spp" => {
                                spp = parse_positive_usize(
                                    "--spp",
                                    rest.get(i + 1).map(String::as_str),
                                )?;
                                i += 2;
                            }
                            "--threads" => {
                                threads = Some(parse_positive_usize(
                                    "--threads",
                                    rest.get(i + 1).map(String::as_str),
                                )?);
                                i += 2;
                            }
                            other => return Err(format!("Unknown flag for bench cpu: {other}")),
                        }
                    }
                    Ok(Command::BenchCpu { spp, threads })
                }
                "sim" => {
                    let mut seconds = DEFAULT_SIM_SECONDS;
                    let mut threads = None;
                    let mut i = 0;
                    while i < rest.len() {
                        match rest[i].as_str() {
                            "--seconds" => {
                                seconds = parse_positive_u64(
                                    "--seconds",
                                    rest.get(i + 1).map(String::as_str),
                                )?;
                                i += 2;
                            }
                            "--threads" => {
                                threads = Some(parse_positive_usize(
                                    "--threads",
                                    rest.get(i + 1).map(String::as_str),
                                )?);
                                i += 2;
                            }
                            other => return Err(format!("Unknown flag for bench sim: {other}")),
                        }
                    }
                    Ok(Command::BenchSim { seconds, threads })
                }
                other => Err(format!(
                    "Unknown bench subcommand: {other} (expected: memory, cpu, sim, cache, or workloads)"
                )),
            }
        }
        "stress" => {
            let mut seconds = DEFAULT_STRESS_SECONDS;
            let mut threads = None;
            let mut multi_pattern = false;
            let mut ram_mb = 0usize;
            let mut i = 0;
            while i < args[1..].len() {
                let flag = args[1 + i].as_str();
                let next = args.get(2 + i).map(String::as_str);
                match flag {
                    "--seconds" => {
                        seconds = parse_positive_u64("--seconds", next)?;
                        i += 2;
                    }
                    "--threads" => {
                        threads = Some(parse_positive_usize("--threads", next)?);
                        i += 2;
                    }
                    "--multi-pattern" => {
                        multi_pattern = true;
                        i += 1;
                    }
                    "--ram-mb" => {
                        ram_mb = parse_non_negative_usize("--ram-mb", next)?;
                        i += 2;
                    }
                    other => return Err(format!("Unknown flag for stress: {other}")),
                }
            }
            if multi_pattern && ram_mb == 0 {
                return Err("--multi-pattern requires a positive --ram-mb".into());
            }
            Ok(Command::Stress {
                multi_pattern,
                seconds,
                threads,
                ram_mb,
            })
        }
        other => Err(format!("Unknown command: {other}")),
    }
}

fn print_help() {
    println!("silicon v{APP_VERSION} — Void Studio (www.voidstudio.com.br)");
    println!();
    println!("USAGE:");
    println!("  silicon <command> [options]");
    println!();
    println!("COMMANDS:");
    println!("  version                                    Show CLI, OS/arch, and engine version");
    println!("  info                                       Show basic host hardware information");
    println!(
        "  bench cache                                Measure cache and RAM from 4 KiB to 256 MiB"
    );
    println!("  bench workloads                            Summarize three CPU runs after warmup");
    println!("  bench memory [--bytes-mb N]                Run RAM latency & bandwidth benchmarks");
    println!("  bench cpu [--spp N] [--threads N]          Run headless path-tracer CPU benchmark");
    println!(
        "  bench sim [--seconds N] [--threads N]      Run 30k-entity SoA simulation benchmark"
    );
    println!("  stress [--seconds N] [--threads N] [--ram-mb N [--multi-pattern]]");
    println!(
        "                                             Run CPU stress test and optional RAM check"
    );
    println!("  help, --help, -h                           Show this help message");
}

fn cmd_version() {
    println!("silicon v{APP_VERSION} — Void Studio (www.voidstudio.com.br)");
    println!("os/arch: {}/{}", env::consts::OS, env::consts::ARCH);
    println!("engine:  silicon-engine v{}", engine_version());
}

#[allow(dead_code)]
fn parse_cpuinfo_model(content: &str) -> Option<String> {
    for line in content.lines() {
        let mut parts = line.splitn(2, ':');
        let key = parts.next()?.trim();
        let val = parts.next().map(str::trim).unwrap_or("");
        if key == "model name" && !val.is_empty() {
            return Some(val.to_string());
        }
    }
    None
}

#[allow(dead_code)]
fn parse_meminfo_kb(content: &str) -> (Option<u64>, Option<u64>) {
    let mut total_kb = None;
    let mut avail_kb = None;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse::<u64>().ok());
        }
    }
    (total_kb, avail_kb)
}

#[allow(dead_code)]
fn parse_uptime_secs(content: &str) -> Option<f64> {
    content
        .split_whitespace()
        .next()
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
}

#[allow(dead_code)]
fn parse_hwmon_temp_c(content: &str) -> Option<f64> {
    content
        .trim()
        .parse::<f64>()
        .ok()
        .map(|milli| milli / 1000.0)
        .filter(|c| c.is_finite() && *c > -50.0 && *c < 200.0)
}

#[cfg(target_os = "linux")]
fn print_linux_hwmon_temps() {
    let Ok(entries) = std::fs::read_dir("/sys/class/hwmon") else {
        return;
    };
    for entry in entries.flatten() {
        let dir = entry.path();
        let chip = std::fs::read_to_string(dir.join("name"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "hwmon".to_string());
        let Ok(files) = std::fs::read_dir(&dir) else {
            continue;
        };
        for file in files.flatten() {
            let fname = file.file_name().to_string_lossy().to_string();
            if !(fname.starts_with("temp") && fname.ends_with("_input")) {
                continue;
            }
            if let Ok(raw) = std::fs::read_to_string(file.path()) {
                if let Some(c) = parse_hwmon_temp_c(&raw) {
                    let label_name = fname.replace("_input", "_label");
                    let label = std::fs::read_to_string(dir.join(label_name))
                        .map(|s| s.trim().to_string())
                        .unwrap_or_else(|_| fname.clone());
                    println!("temp [{chip}/{label}]: {c:.1} C");
                }
            }
        }
    }
}

fn cmd_info() {
    println!("os:           {}", env::consts::OS);
    println!("arch:         {}", env::consts::ARCH);
    println!("logical_cpus: {}", default_threads());

    #[cfg(target_os = "linux")]
    {
        if let Ok(cpuinfo) = std::fs::read_to_string("/proc/cpuinfo") {
            if let Some(model) = parse_cpuinfo_model(&cpuinfo) {
                println!("cpu_model:    {model}");
            }
        }
        if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
            let (total_kb, avail_kb) = parse_meminfo_kb(&meminfo);
            if let Some(kb) = total_kb {
                println!("mem_total_mb: {:.1}", kb as f64 / 1024.0);
            }
            if let Some(kb) = avail_kb {
                println!("mem_avail_mb: {:.1}", kb as f64 / 1024.0);
            }
        }
        if let Ok(uptime) = std::fs::read_to_string("/proc/uptime") {
            if let Some(secs) = parse_uptime_secs(&uptime) {
                println!("uptime_secs:  {secs:.1}");
            }
        }
        print_linux_hwmon_temps();
    }
}

fn cmd_bench_cache() {
    println!("bytes latency_ns read_gb_per_s write_gb_per_s copy_gb_per_s");
    for p in silicon_engine::cache_memory_bench::run_default_sweep(None) {
        println!(
            "{} {:.2} {:.2} {:.2} {:.2}",
            p.bytes, p.latency_ns, p.read_gbs, p.write_gbs, p.copy_gbs
        );
    }
}

fn cmd_bench_workloads() -> ExitCode {
    use silicon_engine::workloads_bench::run_workloads;
    std::hint::black_box(run_workloads());
    let runs = [run_workloads(), run_workloads(), run_workloads()];
    println!("metric median min max cv_percent status");
    for (metric, samples) in [
        ("sha256_mb_per_s", runs.map(|r| r.sha256_mbs)),
        ("compression_mb_per_s", runs.map(|r| r.compression_mbs)),
        ("gemm_gflops", runs.map(|r| r.gemm_gflops)),
        ("parse_records_per_s", runs.map(|r| r.parse_records_per_s)),
    ] {
        let Some(s) = silicon_engine::stats::summarize(&samples)
            .filter(|s| s.count == samples.len() && s.min > 0.0)
        else {
            eprintln!("Invalid measurement for {metric}");
            return ExitCode::FAILURE;
        };
        let status = if s.stable { "stable" } else { "unstable" };
        println!(
            "{metric} {:.2} {:.2} {:.2} {:.2} {status}",
            s.median, s.min, s.max, s.cv_percent
        );
    }
    ExitCode::SUCCESS
}

fn cmd_bench_memory(bytes_mb: Option<usize>) {
    let lat_mb = bytes_mb.unwrap_or(DEFAULT_LATENCY_MB);
    let bw_mb = bytes_mb.unwrap_or(DEFAULT_BANDWIDTH_MB);
    let lat_bytes = lat_mb.saturating_mul(1024 * 1024);
    let bw_bytes = bw_mb.saturating_mul(1024 * 1024);

    println!(
        "Running memory benchmark (latency: {lat_mb} MB / {DEFAULT_LATENCY_STEPS} steps, bandwidth: {bw_mb} MB / {DEFAULT_BANDWIDTH_REPS} reps)..."
    );

    let latency_ns = memory_bench::measure_latency_ns(lat_bytes, DEFAULT_LATENCY_STEPS, None);
    let (read_gbs, copy_gbs) =
        memory_bench::measure_bandwidth(bw_bytes, DEFAULT_BANDWIDTH_REPS, None);

    println!("latency_ns:     {latency_ns:.2}");
    println!("read_gb_per_s:  {read_gbs:.2}");
    println!("copy_gb_per_s:  {copy_gbs:.2}");
}

fn cmd_bench_cpu(spp: usize, threads: Option<usize>) -> ExitCode {
    let worker_count = threads.unwrap_or_else(default_threads);
    let pixel_count = bench_renderer::WIDTH * bench_renderer::HEIGHT;
    let mut pixels = vec![0i32; pixel_count];
    let mut active = vec![-1i32; worker_count];
    let samples_done = AtomicI64::new(0);
    let buckets_done = AtomicI32::new(0);
    let cancel = AtomicBool::new(false);

    println!(
        "Running CPU path-tracer benchmark ({}x{}, spp={spp}, threads={worker_count})...",
        bench_renderer::WIDTH,
        bench_renderer::HEIGHT
    );

    let start = Instant::now();
    // SAFETY: pixels, active, samples_done, buckets_done, and cancel live for the entire call
    // and match the lengths passed to render_pass.
    let ok = unsafe {
        bench_renderer::render_pass(
            pixels.as_mut_ptr(),
            worker_count,
            spp,
            active.as_mut_ptr(),
            active.len(),
            &samples_done,
            &buckets_done,
            &cancel,
        )
    };
    let elapsed_s = start.elapsed().as_secs_f64();

    if !ok {
        eprintln!("CPU benchmark did not complete cleanly.");
        return ExitCode::FAILURE;
    }

    let total_samples = samples_done.load(Ordering::Relaxed);
    let effective_samples = if total_samples > 0 {
        total_samples as f64
    } else {
        (pixel_count as f64) * (spp as f64)
    };
    let samples_per_sec = if elapsed_s > 0.0 {
        effective_samples / elapsed_s
    } else {
        0.0
    };
    let score = samples_per_sec / 1000.0;

    println!("elapsed_s:       {elapsed_s:.3}");
    println!("total_samples:   {effective_samples:.0}");
    println!("samples_per_sec: {samples_per_sec:.0}");
    println!("SILICON BENCH:   {score:.1}");
    ExitCode::SUCCESS
}

fn cmd_bench_sim(seconds: u64, threads: Option<usize>) {
    let worker_count = threads.unwrap_or_else(default_threads);
    println!(
        "Running simulation benchmark (entities={}, duration={seconds}s, threads={worker_count})...",
        game_sim_bench::ENTITIES
    );

    let mut sim = GameSimState::new();
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let start = Instant::now();
    let mut frames = 0u64;
    let mut sum_main_ms = 0.0f64;
    let mut sum_par_ms = 0.0f64;

    while Instant::now() < deadline {
        let (main_ms, par_ms) = sim.step(worker_count);
        sum_main_ms += main_ms;
        sum_par_ms += par_ms;
        frames += 1;
    }

    let elapsed_s = start.elapsed().as_secs_f64();
    let avg_fps = if elapsed_s > 0.0 {
        frames as f64 / elapsed_s
    } else {
        0.0
    };
    let avg_main_ms = if frames > 0 {
        sum_main_ms / frames as f64
    } else {
        0.0
    };
    let avg_par_ms = if frames > 0 {
        sum_par_ms / frames as f64
    } else {
        0.0
    };

    println!("frames:        {frames}");
    println!("elapsed_s:     {elapsed_s:.3}");
    println!("avg_fps:       {avg_fps:.2}");
    println!("avg_main_ms:   {avg_main_ms:.3}");
    println!("avg_par_ms:    {avg_par_ms:.3}");
}

fn cmd_stress(
    seconds: u64,
    threads: Option<usize>,
    ram_mb: usize,
    multi_pattern: bool,
) -> ExitCode {
    let worker_count = threads.unwrap_or_else(default_threads);
    println!(
        "Running stress test (cpu_threads={worker_count}, duration={seconds}s, ram_mb={ram_mb})..."
    );

    let cancel = Arc::new(AtomicBool::new(false));
    let start = Instant::now();
    let mut handles = Vec::with_capacity(worker_count);

    for t in 0..worker_count {
        let flag = Arc::clone(&cancel);
        handles.push(thread::spawn(move || {
            stress_tester::run_cpu_stress(t as u64, Some(&flag));
        }));
    }

    thread::sleep(Duration::from_secs(seconds));
    cancel.store(true, Ordering::Relaxed);

    for handle in handles {
        if handle.join().is_err() {
            return ExitCode::FAILURE;
        }
    }
    let cpu_elapsed_s = start.elapsed().as_secs_f64();
    println!("cpu_stress_s:  {cpu_elapsed_s:.3}");
    println!("cpu_status:    done");

    if ram_mb > 0 {
        let bytes = ram_mb.saturating_mul(1024 * 1024);
        let len = bytes / std::mem::size_of::<u64>();
        let ram_start = Instant::now();
        let mut buf = vec![0u64; len];
        let errors = if multi_pattern {
            stress_tester::ram_multi_pattern_verify(&mut buf).total_errors
        } else {
            stress_tester::ram_fill_and_verify(&mut buf, 0x9E37_79B9_7F4A_7C15)
        };
        let ram_elapsed_s = ram_start.elapsed().as_secs_f64();
        println!("ram_tested_mb: {ram_mb}");
        println!("ram_elapsed_s: {ram_elapsed_s:.3}");
        println!("ram_errors:    {errors}");
        if errors > 0 {
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = match parse_args(&args) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("error: {err}");
            eprintln!("Run `silicon --help` for usage.");
            return ExitCode::from(2);
        }
    };

    match cmd {
        Command::Version => cmd_version(),
        Command::Info => cmd_info(),
        Command::BenchCache => cmd_bench_cache(),
        Command::BenchWorkloads => return cmd_bench_workloads(),
        Command::BenchMemory { bytes_mb } => cmd_bench_memory(bytes_mb),
        Command::BenchCpu { spp, threads } => return cmd_bench_cpu(spp, threads),
        Command::BenchSim { seconds, threads } => cmd_bench_sim(seconds, threads),
        Command::Stress {
            seconds,
            threads,
            ram_mb,
            multi_pattern,
        } => return cmd_stress(seconds, threads, ram_mb, multi_pattern),
        Command::Help => print_help(),
    }

    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(items: &[&str]) -> Vec<String> {
        items.iter().map(|v| v.to_string()).collect()
    }

    #[test]
    fn parses_version_and_help() {
        assert_eq!(parse_args(&s(&[])).unwrap(), Command::Help);
        assert_eq!(parse_args(&s(&["help"])).unwrap(), Command::Help);
        assert_eq!(parse_args(&s(&["--help"])).unwrap(), Command::Help);
        assert_eq!(parse_args(&s(&["-h"])).unwrap(), Command::Help);
        assert_eq!(parse_args(&s(&["version"])).unwrap(), Command::Version);
        assert_eq!(parse_args(&s(&["info"])).unwrap(), Command::Info);
    }

    #[test]
    fn parses_bench_memory() {
        assert_eq!(
            parse_args(&s(&["bench", "memory"])).unwrap(),
            Command::BenchMemory { bytes_mb: None }
        );
        assert_eq!(
            parse_args(&s(&["bench", "memory", "--bytes-mb", "128"])).unwrap(),
            Command::BenchMemory {
                bytes_mb: Some(128)
            }
        );
        assert!(parse_args(&s(&["bench", "memory", "--bytes-mb", "0"])).is_err());
        assert!(parse_args(&s(&["bench", "memory", "--bytes-mb"])).is_err());
    }

    #[test]
    fn parses_bench_cpu_and_sim() {
        assert_eq!(
            parse_args(&s(&["bench", "cpu"])).unwrap(),
            Command::BenchCpu {
                spp: DEFAULT_CPU_SPP,
                threads: None
            }
        );
        assert_eq!(
            parse_args(&s(&["bench", "cpu", "--spp", "32", "--threads", "4"])).unwrap(),
            Command::BenchCpu {
                spp: 32,
                threads: Some(4)
            }
        );
        assert_eq!(
            parse_args(&s(&["bench", "sim", "--seconds", "2", "--threads", "8"])).unwrap(),
            Command::BenchSim {
                seconds: 2,
                threads: Some(8)
            }
        );
    }

    #[test]
    fn parses_extended_benchmarks() {
        assert_eq!(parse_args(&s(&["bench", "cache"])), Ok(Command::BenchCache));
        assert_eq!(
            parse_args(&s(&["bench", "workloads"])),
            Ok(Command::BenchWorkloads)
        );
        for command in ["cache", "workloads"] {
            assert!(parse_args(&s(&["bench", command, "extra"])).is_err());
        }
        assert!(parse_args(&s(&["stress", "--multi-pattern"])).is_err());
        assert!(parse_args(&s(&["stress", "--ram-mb", "0", "--multi-pattern"])).is_err());
        assert!(matches!(
            parse_args(&s(&["stress", "--multi-pattern", "--ram-mb", "1"])),
            Ok(Command::Stress {
                multi_pattern: true,
                ram_mb: 1,
                ..
            })
        ));
    }

    #[test]
    fn parses_stress() {
        assert_eq!(
            parse_args(&s(&["stress"])).unwrap(),
            Command::Stress {
                seconds: DEFAULT_STRESS_SECONDS,
                threads: None,
                ram_mb: 0,
                multi_pattern: false
            }
        );
        assert_eq!(
            parse_args(&s(&[
                "stress",
                "--seconds",
                "3",
                "--threads",
                "2",
                "--ram-mb",
                "64"
            ]))
            .unwrap(),
            Command::Stress {
                seconds: 3,
                threads: Some(2),
                ram_mb: 64,
                multi_pattern: false
            }
        );
        assert!(parse_args(&s(&["stress", "--ram-mb", "abc"])).is_err());
    }

    #[test]
    fn rejects_unknown_commands_and_flags() {
        assert!(parse_args(&s(&["bogus"])).is_err());
        assert!(parse_args(&s(&["bench"])).is_err());
        assert!(parse_args(&s(&["bench", "gpu"])).is_err());
        assert!(parse_args(&s(&["info", "extra"])).is_err());
    }

    #[test]
    fn parses_linux_proc_helpers() {
        let cpuinfo = "processor\t: 0\nvendor_id\t: GenuineIntel\nmodel name\t: Intel(R) Core(TM) i7-13700K\n";
        assert_eq!(
            parse_cpuinfo_model(cpuinfo).as_deref(),
            Some("Intel(R) Core(TM) i7-13700K")
        );
        assert_eq!(parse_cpuinfo_model("processor\t: 0\n"), None);

        let meminfo = "MemTotal:       32864000 kB\nMemFree:        12345678 kB\nMemAvailable:   24123456 kB\n";
        assert_eq!(
            parse_meminfo_kb(meminfo),
            (Some(32_864_000), Some(24_123_456))
        );

        assert_eq!(parse_uptime_secs("12345.67 98765.43\n"), Some(12345.67));
        assert_eq!(parse_uptime_secs(""), None);
        assert_eq!(parse_uptime_secs("-1.0 0.0"), None);
        assert_eq!(parse_hwmon_temp_c("54250\n"), Some(54.25));
        assert_eq!(parse_hwmon_temp_c("invalid"), None);
        assert_eq!(parse_hwmon_temp_c("250000"), None);
    }
}
