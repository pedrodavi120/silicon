# Roadmap Técnico & Curadoria de Benchmarks — silicon

Análise crítica comparativa do **silicon** (`v0.18.0`) frente às suítes de referência da indústria (**Geekbench 6**, **AIDA64 Extreme**, **HWiNFO64**, **Cinebench 2024**, **OCCT / Prime95** e **CrystalDiskMark**).

> Documento mantido pela **Void Studio** ([www.voidstudio.com.br](https://www.voidstudio.com.br)) para orientar a evolução técnica sem inflar o projeto com métricas de vaidade.

---

## 1. O que já está sólido (sem necessidade de reescrever)

| Domínio | Implementação atual | Equivalência de mercado |
| :--- | :--- | :--- |
| CPU Rendering | `BenchRenderer` (Rust `silicon-engine`, path tracer determinístico, multi/single-core) | Cinebench (conceito) |
| CPU Simulação | `GameSimBench` (Rust SoA, 30k entidades, grade espacial) | Simulação multi-thread |
| Memória (básico) | `MemoryBench` (Rust, Sattolo pointer chasing + Read/Copy + carregamento sem cache) | AIDA64 (parcial) |
| Disco (básico) | `DiskBench` (Seq 1 MB + 4K QD1/QD32, `FILE_FLAG_NO_BUFFERING`) | CrystalDiskMark (parcial) |
| GPU & Ray Tracing | `GpuGameBench` (D3D11) + `GpuRtBench` (D3D12 DXR 1.1, mediana + CV) | Unigine / RT sintético |
| Stress & OC | `GpuBurn`, `StressTester` (Rust FMA/RAM), `OcCheck` (WHEA/reset driver) | FurMark / OCCT (básico) |
| Telemetria | `SensorMonitor` (LibreHardwareMonitorLib + PawnIO + NVML + DXGI), `FrameMonitor` (ETW), `DiskHealth` (S.M.A.R.T.), `NetworkTest` (bufferbloat) | HWiNFO64 / PresentMon (parcial) |
| Linux CLI | `native/silicon-cli` (Rust, `/proc` + `/sys/class/hwmon` + 4 kernels) | Benchmarks headless |

---

## 2. Gaps Críticos (Prioridade P0 — Alto Impacto)

### 2.1 Suíte de cargas reais estilo Geekbench 6 (Rust, `silicon-engine`)
Hoje a avaliação de CPU cobre apenas *path tracing* e simulação física. Isso deixa de fora cargas reais que diferenciam arquiteturas modernas (IPC, branch prediction, instruções AES/SHA/AVX/NEON):

- **Compressão / Descompressão:** LZ4 e Zstd em buffer determinístico (MB/s).
- **Criptografia:** AES-256-GCM, SHA-256 e ChaCha20-Poly1305 (MB/s).
- **Parsing / Texto:** JSON estruturado e regex sobre corpus fixo (ops/s).
- **Visão / DSP:** convolução 2D e FFT 1D/2D em FP32.
- **IA / Álgebra Linear:** GEMM FP32/INT8 (kernel otimizado) para refletir workloads locais modernos.

### 2.2 Escada de Cache & Memória estilo AIDA64 Extreme (Rust)
`MemoryBench` mede apenas um ponto grande de RAM. O que realmente diagnostica gargalo de memória:

- **Sweep de latência e banda:** `4 KB → 16 KB → 32 KB → 64 KB → 256 KB → 1 MB → 4 MB → 16 MB → 64 MB → 256 MB → 512 MB` (expondo exatamente onde L1d, L2, L3 e RAM começam).
- **Escrita pura separada:** reportar `Read`, `Write`, `Copy` e `Latency` independentemente (hoje falta `Write`).
- **Latência inter-core (core-to-core):** matriz de ping-pong atômico entre núcleos lógicos para revelar custo de CCD/chiplet (AMD Ryzen) e transição P-core/E-core (Intel).

### 2.3 Rigor Estatístico & Reprodutibilidade
Só `GpuRtBench` aplica aquecimento + múltiplas passadas + mediana + CV (coeficiente de variação). Aplicar o mesmo padrão a **todos** os benchmarks:

- **Warmup descartado** antes de medir.
- **Mínimo de 3 passadas** reportando **mediana, mínimo, máximo e CV (%)**; sinalizar resultado como "Instável" quando `CV > 3%`.
- **Logging de telemetria em CSV/JSON** (série temporal com timestamp UTC, estilo HWiNFO64) para correlação pós-teste de throttling e quedas de clock.
- **Baseline versionada** (`docs/baselines/`) para comparação honesta entre versões do próprio `silicon` (sem misturar notas de versões com cenas/algoritmos alterados).

---

## 3. Gaps Importantes (Prioridade P1 — Diagnóstico Profundo)

### 3.1 Stress de RAM e CPU nível OCCT / Prime95 (Rust)
O `stress_tester.rs` atual usa apenas um padrão linear `pattern ^ i` na RAM e um loop FMA/sin fixo na CPU:

- **RAM multi-padrão (estilo MemTest86 / TestMem5):** walking 1s/0s, checkerboard (`0x5555...` / `0xAAAA...`), moving inversions e PRNG determinístico, registrando **endereço lógico e padrão esperado vs. lido** em caso de erro.
- **CPU Core Cycling:** alternar carga alta núcleo por núcleo (essencial para validar undervolt/Curve Optimizer/PBO em Ryzen e Intel).
- **Detecção de erro silencioso:** contar **WHEA delta** (eventos ocorridos *durante* o teste, não apenas históricos) e abortar/alertar automaticamente.

### 3.2 Telemetria Profunda estilo HWiNFO64
- **Topologia real de CPU:** identificar P-cores vs. E-cores, SMT/HT, nós NUMA e CCDs/CCXs.
- **Motivos de limitação de CPU em tempo real:** expor PROCHOT, PPT/TDC/EDC (AMD) e PL1/PL2/thermal (Intel) quando disponíveis no driver/hardware.
- **PCIe sob carga vs. idle:** alertar queda silenciosa de link (ex.: GPU em `x8` ou `Gen3` em vez de `x16 Gen4/Gen5`).
- **Sensor logging em segundo plano** com exportação CSV limpa e taxa configurável (250 ms / 500 ms / 1 s).

### 3.3 Paridade e Validação Linux
- **Hardware real Linux (bare-metal):** validar `hwmon` em placas Intel (`coretemp`), AMD (`k10temp`/`zenpower`) e NVMe (`nvme`), pois Docker/WSL2 não expõe sensores físicos.
- **NVML / DRM no Linux:** leitura opcional de temperatura, VRAM e uso de GPU NVIDIA/AMD na CLI (`silicon info`).
- **Artefato Linux oficial contínuo:** quando a aba Actions for habilitada, manter `silicon-linux-x86_64.tar.gz` anexado em toda release automática.

---

## 4. Evoluções Secundárias (Prioridade P2 — Armazenamento & Plataforma)

- **Sustained Write / curva de cache SLC (`DiskBench`):** gravar continuamente reportando MB/s por segundo para expor SSDs DRAM-less/QLC que despencam após esgotar o cache SLC.
- **Latência de I/O em percentis (`p50`, `p95`, `p99`, `p99.9`):** muito mais informativo que apenas MB/s médio.
- **Suíte de testes C# ampliada:** adicionar cobertura para `BottleneckAnalyzer`, `GameCatalog`, `DiskHealth` (parser) e `AppSettings`.
- **Assinatura digital (Code Signing):** necessária apenas para distribuição ampla sem alerta do Windows SmartScreen (certificado OV/EV ou programa open source elegível).
- **GUI nativa multiplataforma (projeto separado):** avaliar Avalonia, Slint ou Tauri sobre o `silicon-engine` caso haja demanda real por interface gráfica no Linux.

---

## 5. O que NÃO fazer (Anti-Padrões / Bloat)

- **Não criar "score único mágico" misturando CPU + GPU + RAM + Disco:** esconde gargalos reais e induz decisões erradas de upgrade.
- **Não adicionar micro-benchmarks sintéticos redundantes** só para inflar contagem de testes ou competir em marketing com suítes fechadas (ex.: 3DMark).
- **Não usar dados sintéticos ou placeholders em telas de sensores:** se não há leitura de hardware, exibir explicitamente `Sem Sinal` / `Não suportado`.
- **Não quebrar compatibilidade do `silicon-engine`:** novos kernels em Rust devem continuar sem dependências pesadas sempre que possível, com testes unitários (`cargo test --release`) obrigatórios.

---

## 6. Ordem Recomendada de Execução

1. **Rigor estatístico** (warmup + 3 passadas + mediana + CV) nos benchmarks existentes + **logging CSV/JSON** de sensores.
2. **Cache & Memory Sweep** (L1/L2/L3/RAM + escrita pura + latência inter-core) no `silicon-engine` e na CLI Linux.
3. **RAM multi-padrão + Core Cycling + WHEA delta** no stress test.
4. **Suíte estilo Geekbench 6** (compressão, crypto, parsing, FFT, GEMM) em Rust com exposição no desktop e na CLI.
5. **Curva SLC + percentis de latência** no `DiskBench`.
6. **Topologia/throttling detalhado** e validação bare-metal Linux (`hwmon` + GPU).
