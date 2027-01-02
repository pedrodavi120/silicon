<div align="center">
  <img src="docs/assets/silicon-wordmark.png" alt="silicon — diagnóstico, telemetria e benchmarks" width="420" />
  <p>Suíte desktop Windows para diagnóstico de hardware, telemetria em tempo real, benchmarks, stress test e ferramentas maker — mantida pela <a href="https://www.voidstudio.com.br">Void Studio</a>.</p>
  <p>
    <a href="#visao-geral">Visão Geral</a> ·
    <a href="#arquitetura">Arquitetura</a> ·
    <a href="#instalacao-e-execucao-local">Instalação</a> ·
    <a href="docs/LINUX.md">Linux (CLI)</a> ·
    <a href="docs/ROADMAP.md">Roadmap</a> ·
    <a href="docs/CURADORIA-FORKS.md">Curadoria de Forks</a> ·
    <a href="docs/BRAND.md">Identidade Visual</a> ·
    <a href="SECURITY.md">Segurança</a> ·
    <a href="NOVIDADES.md">Novidades</a>
  </p>
  <p>
    <img src="https://img.shields.io/badge/Windows-10%2F11%20(WPF)-111111?style=flat-square" alt="Windows 10/11 WPF" />
    <img src="https://img.shields.io/badge/Linux-CLI%20(Rust)-111111?style=flat-square" alt="Linux CLI Rust" />
    <img src="https://img.shields.io/badge/.NET-8.0-111111?style=flat-square" alt=".NET 8" />
    <img src="https://img.shields.io/badge/Direct3D-11%20%2F%2012%20DXR-111111?style=flat-square" alt="Direct3D 11/12 DXR" />
    <img src="https://img.shields.io/badge/license-MIT-111111?style=flat-square" alt="MIT License" />
  </p>
</div>

---

## Sumário

- [Visão Geral](#visao-geral)
- [Arquitetura](#arquitetura)
- [Módulos Principais](#modulos-principais)
- [Stack Tecnológica](#stack-tecnologica)
- [Instalação e Execução Local](#instalacao-e-execucao-local)
- [Build e Verificação](#build-e-verificacao)
- [Segurança e Privacidade](#seguranca-e-privacidade)
- [Identidade Visual](#identidade-visual)
- [Licença e Atribuições](#licenca-e-atribuicoes)

---

## Visão Geral

O **silicon** reúne em uma única interface monocromática as ferramentas essenciais de engenharia e manutenção de PCs Windows: leitura detalhada de componentes, sensores de baixo nível em tempo real, benchmarks determinísticos de CPU/GPU/Ray Tracing/memória/disco, teste de estabilidade térmica, inicializador e overlay de jogos, além de diagnóstico de portas COM e drivers seriais para bancada maker.

Desenvolvido e mantido pela **Void Studio** ([www.voidstudio.com.br](https://www.voidstudio.com.br)), com base inicial em [GustavoReset/ResetExplode](https://github.com/GustavoReset/ResetExplode) (MIT).

---

## Arquitetura

Os códigos-fonte estão organizados por domínio na raiz do projeto (com `silicon.csproj` e `namespace Silicon;` para compatibilidade com scripts de publicação e histórico Git):

```mermaid
flowchart TD
    UI["UI (WPF: Themes, Windows, Tabs)"] --> Core["Core (Config, Relatórios, VDF, Tweaks)"]
    UI --> Hardware["Hardware (WMI, NVML, DXGI, Sensores, S.M.A.R.T., Rede)"]
    UI --> Benchmarks["Benchmarks (CPU, D3D11, DXR 1.1, Sim, Memória, Disco, Stress, OC)"]
    UI --> Gaming["Gaming (Catálogo, Launcher, Gargalo, ETW / Overlay)"]
    UI --> Tools["Tools (Drivers, Otimização, Inicialização, winget, Maker/USB)"]
    UI --> Integrations["Integrations (Corsair iCUE, OpenRGB, Razer Chroma)"]
    Hardware --> Drivers["Drivers embutidos (CH340, CP210x, FTDI, Arduino)"]
    Tools --> Drivers
```

```text
silicon/
├── Core/           # Configurações (DPAPI), modelos base, relatórios, VDF e ajustes do Windows
├── Hardware/       # Sensores, WMI, GPU (NVML/DXGI), discos/S.M.A.R.T., bateria e rede
├── Benchmarks/     # Path tracer CPU, D3D11, DXR 1.1, simulação, memória, disco, stress e OC
├── Gaming/         # Catálogo, biblioteca, inicializador, gargalo e telemetria ETW/overlay
├── Tools/          # Drivers, otimização, inicialização, winget e utilitários maker/USB
├── Integrations/   # Iluminação RGB (Corsair iCUE, OpenRGB, Razer Chroma)
├── native/
│   ├── silicon-engine/ # Motor nativo em Rust (cdylib C ABI: Windows .dll / Linux .so)
│   └── silicon-cli/    # CLI multiplataforma em Rust (Linux, Windows e macOS)
├── UI/
│   ├── Themes/     # Theme.xaml e ThemeManager.cs (escuro/claro)
│   ├── Windows/    # MainWindow, OverlayWindow e ToastWindow
│   └── Tabs/       # Partials da MainWindow organizados por módulo
├── Assets/         # Ícones e logotipos embutidos como recursos WPF
├── Drivers/        # Drivers seriais oficiais embutidos (CH340, CP210x, FTDI, Arduino)
├── docs/           # Guia de identidade visual (BRAND.md) e assets do README
└── .github/        # Workflows do GitHub Actions (publicar.yml)
```

---

## Módulos Principais

| Módulo | Recursos |
| :--- | :--- |
| **Sistema e Hardware** | Inventário via WMI (SO, BIOS, CPU, RAM por módulo, GPU e unidades com anel de uso), avisos USB em tempo real (`WM_DEVICECHANGE`), placa de vídeo detalhada (NVML, DXGI, D3D12, `GpuSpecDb`) e exportação de relatório em HTML/JSON. |
| **Sensores e Energia** | Temperatura, clock, carga, tensão, ventoinhas e consumo via `LibreHardwareMonitorLib` + PawnIO (atualização a cada 1 s). Saúde de bateria (desgaste, ciclos, potência) e consumo geral. |
| **Discos e Rede** | Saúde S.M.A.R.T. (`MSFT_PhysicalDisk` / `MSFT_StorageReliabilityCounter`), varredura de superfície e teste de rede (latência, jitter, perda, DNS, download/upload e bufferbloat). |
| **Benchmarks e Stress** | Path tracer CPU multi/single-core (`BenchRenderer`), cena Direct3D 11 (`GpuGameBench`), Ray Tracing inline **DXR 1.1** (`GpuRtBench`), simulação de 30 mil unidades (`GameSimBench`), memória/carregamento (`MemoryBench`), disco sem cache (`DiskBench`), stress CPU/RAM/GPU com limite térmico (`GpuBurn`, `StressTester`) e estabilidade de overclock (`OcCheck`). |
| **Jogos e Overlay** | Biblioteca com detecção Steam/Epic/GOG/Ubisoft e perfil por jogo (`Vdf`, `GameLauncher`), FPS estimado para 32 títulos (integração opcional com HowManyFPS API), detector de gargalo e overlay transparente *click-through* (`Ctrl+Shift+O`) com captura ETW sem injeção (`FrameMonitor`). |
| **Ferramentas e Maker** | Limpeza de memória em espera e ajustes seguros do Windows (`Optimizer`, `WindowsTweaks`), gerenciador de inicialização com desfazer (`StartupManager`), instalador em lote via `winget` (`AppInstaller`), inventário/atualização de drivers (`DriverManager`), limpeza de portas COM fantasmas (`UsbCleaner`) e drivers seriais offline embutidos (`MakerDrivers`). |
| **Integrações RGB** | Controle unificado de iluminação para Corsair iCUE (SDK v4), OpenRGB (MSI, Gigabyte, ASUS, RAM e periféricos) e Razer Chroma (API REST). |

Detalhes de histórico e releases estão em [NOVIDADES.md](NOVIDADES.md).

---

## Stack Tecnológica

| Camada | Tecnologias |
| :--- | :--- |
| **Runtime e UI** | C#, .NET 8 (`net8.0-windows`), WPF, `Cascadia Mono` / `Segoe Fluent Icons` |
| **Motor Nativo (Opcional)** | Rust (`native/silicon-engine`, `cdylib` C ABI via P/Invoke: `memory_bench`, `game_sim_bench`, `bench_renderer`, `stress_tester`, fallback automático em C#) |
| **Sensores e Sistema** | `LibreHardwareMonitorLib` 0.9.6, PawnIO, WMI (`System.Management`), NVML |
| **Gráficos e Benchmarks** | `Vortice.Direct3D11`, `Vortice.Direct3D12`, `Vortice.D3DCompiler`, `Vortice.Dxc` |
| **Telemetria de FPS** | `Microsoft.Diagnostics.Tracing.TraceEvent` (ETW) |
| **Segurança Local** | Windows DPAPI (`System.Security.Cryptography.ProtectedData`) |

---

## Instalação e Execução Local

### Pré-requisitos

- **Windows 10 ou 11**
- **.NET 8 SDK** (ou superior compatível)
- **PawnIO** (necessário para temperatura/consumo da CPU):

```powershell
winget install namazso.PawnIO
```

### Executar a partir do código-fonte

```powershell
git clone https://github.com/pedrodavi120/silicon.git
cd silicon
dotnet run
```

O aplicativo solicita privilégio de administrador (`app.manifest`) para acesso a sensores de baixo nível e eventos ETW.

---

## Build e Verificação

| Comando | Descrição |
| :--- | :--- |
| `dotnet test tests/Silicon.Tests -c Release` | Executa os testes xUnit no Windows |
| `dotnet build -nologo` | Compila o projeto e valida recursos XAML/C# |
| `cargo test --release` (em `native/silicon-engine`) | Testa os kernels em Rust (requer MSVC Build Tools ou toolchain GNU) |
| `cargo build --release` (em `native/silicon-engine`) | Gera `silicon_engine.dll` copiada automaticamente pelo `.csproj` |
| `.\publicar.bat` | Gera executável único self-contained (`win-x64`) em `..\silicon-dist\silicon.exe` |
| `.\publicar.bat x86` | Gera versão de 32 bits (`win-x86`) |

O workflow [`.github/workflows/publicar.yml`](.github/workflows/publicar.yml) testa Windows x64 e Linux x86_64 em pull requests para `main`. O job de publicação fica restrito à `main` e às tags `v*`. Em pushes de validação, inclua `[validate]` na mensagem do último commit para executar os testes e gerar artefatos sem publicar release.

### Atualização manual no Windows

Na barra de título, use **Verificar atualizações** para consultar a [publicação mais recente](https://github.com/pedrodavi120/silicon/releases/latest). A consulta usa a versão da tag ou `VERSION.txt` na tag móvel e compara o SHA-256 informado pela API com `SHA256SUMS.txt`. Se houver uma versão mais nova, escolha um novo arquivo para salvar. O silicon verifica o SHA-256 antes de concluir o download. Feche o aplicativo e extraia o ZIP em uma nova pasta.

---

## Linux e CLI Multiplataforma

A interface gráfica desktop (WPF) é exclusiva do Windows. Para **Linux** (e uso em terminal no Windows/macOS), o projeto inclui a CLI nativa em Rust (`native/silicon-cli`), que executa os mesmos kernels de `silicon-engine`:

```bash
cd native/silicon-cli
cargo build --release
./target/release/silicon info
./target/release/silicon bench cache
./target/release/silicon bench workloads
./target/release/silicon bench memory
./target/release/silicon bench cpu --spp 64
./target/release/silicon bench sim --seconds 5
./target/release/silicon stress --seconds 10 --ram-mb 64 --multi-pattern
```

Detalhes completos em [docs/LINUX.md](docs/LINUX.md).

---

## Segurança e Privacidade

- Como o executável roda com privilégios de administrador, utilize apenas builds compilados localmente ou releases oficiais verificáveis por hash SHA-256.
- Chaves de API opcionais (ex.: HowManyFPS) e backups de inicialização/drivers são armazenados localmente em `%AppData%\silicon` com proteção DPAPI — nenhuma credencial é versionada no repositório.
- O aplicativo não desativa Defender, VBS, UAC nem Windows Update nos ajustes de otimização.
- Política completa de reporte em [SECURITY.md](SECURITY.md).

---

## Identidade Visual

O **silicon** segue uma linguagem monocromática minimalista (`#000000` / `#0E0E0E` / `#F5F5F5` no modo escuro e `#FFFFFF` / `#F2F2F2` / `#111111` no modo claro), tipografia tabular em `Cascadia Mono` e iconografia vetorial sem emojis de texto. Especificação completa de marca, paleta e variantes da logo em [docs/BRAND.md](docs/BRAND.md).

---

## Licença e Atribuições

- **Mantenedor:** **Void Studio** — [www.voidstudio.com.br](https://www.voidstudio.com.br) · `contato@voidstudio.com.br`
- **Base inicial:** [GustavoReset/ResetExplode](https://github.com/GustavoReset/ResetExplode) (MIT).
- **Licença deste repositório:** [MIT](LICENSE).
- **Bibliotecas de terceiros:**
  - [LibreHardwareMonitorLib](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) — MPL 2.0 (mantenha o aviso de licença ao redistribuir).
  - [TraceEvent](https://github.com/microsoft/perfview) — MIT (Microsoft).
  - [Vortice.Windows](https://github.com/amerkoleci/Vortice.Windows) — MIT.

---

<div align="center">
  <a href="https://www.voidstudio.com.br">
    <img src="docs/assets/void-studio-badge.png" alt="Void Studio" width="160" />
  </a>
  <p>Desenvolvido e mantido pela <a href="https://www.voidstudio.com.br">Void Studio</a></p>
</div>
