# silicon no Linux

Guia técnico conciso sobre o suporte nativo do **silicon** no Linux.

> Produto desenvolvido e mantido pela **Void Studio** ([www.voidstudio.com.br](https://www.voidstudio.com.br)).

## Por que a interface gráfica (GUI) é exclusiva para Windows

A interface desktop do **silicon** é construída em **WPF (`net8.0-windows`)**, que depende diretamente do stack gráfico e de sistema operacional do Windows:

- **Renderização e janela:** WPF, Win32, Direct3D 12 / DXR 1.1 e APIs de overlay sobre jogos em tela cheia/sem borda.
- **Telemetria e hardware:** WMI, sensores de placa-mãe/CPU/GPU via drivers kernel Windows, `winget`, Registro do Windows, gerenciamento de portas COM/drivers seriais (CH340, CP210x, FTDI) e utilitários específicos do sistema.

Por essa razão, não existe um binário GUI nativo para Linux (e não se recomenda depender de Wine para acesso a hardware ou benchmarks de baixo nível).

## O que roda nativamente no Linux hoje

Os componentes de computação em Rust são multiplataforma e compilam nativamente no Linux sem dependências do Windows:

| Componente | Caminho | Saída no Linux | Função |
| :--- | :--- | :--- | :--- |
| Motor nativo (Rust) | `native/silicon-engine` | `target/release/libsilicon_engine.so` | Kernels de baixo nível para benchmarks de memória, CPU/render, simulação e estresse. |
| CLI multiplataforma (Rust) | `native/silicon-cli` | `target/release/silicon` | Linha de comando para diagnóstico básico, benchmarks e stress test fora do Windows. |

## Pré-requisitos

- Toolchain Rust estável (`rustup` / `cargo` 1.75+ recomendado).
- Ferramentas básicas de build C/linker (`build-essential` em distribuições Debian/Ubuntu, ou equivalente).

## Compilar e testar o motor nativo (`native/silicon-engine`)

```bash
cd native/silicon-engine

# Executar testes unitários em modo release
cargo test --release

# Compilar a biblioteca compartilhada (libsilicon_engine.so)
cargo build --release
```

O artefato gerado fica em:

```text
native/silicon-engine/target/release/libsilicon_engine.so
```

## Compilar, testar e executar o CLI (`native/silicon-cli`)

```bash
cd native/silicon-cli

# Executar testes em modo release
cargo test --release

# Compilar o binário otimizado
cargo build --release
```

### Comandos disponíveis

```bash
# Informações básicas do sistema e ambiente
./target/release/silicon info

# Benchmarks individuais
./target/release/silicon bench memory
./target/release/silicon bench cpu
./target/release/silicon bench sim

# Teste de estresse
./target/release/silicon stress
```

- **Sensores térmicos via `hwmon`:** `silicon info` lê temperaturas reais expostas pelo kernel em `/sys/class/hwmon/hwmon*/temp*_input` (além de `/proc/cpuinfo`, `/proc/meminfo` e `/proc/uptime`).
- **CI/CD oficial (`ubuntu-latest`):** `.github/workflows/publicar.yml` inclui o job `build-linux`, que executa `cargo test --release --locked` em Linux real, compila `silicon` + `libsilicon_engine.so` e publica `silicon-linux-x86_64.tar.gz` + `SHA256SUMS-linux.txt` na release (requer a aba **Actions** habilitada no fork).

## Paridade futura com o motor Rust (`v0.4.0` / `v0.5.0`)

Novos módulos adicionados com foco inicial no Windows que já compilam de forma segura no Linux (aguardando apenas integração futura na CLI/GUI Linux):

| Módulo | Status no Linux | O que falta para paridade total |
| :--- | :--- | :--- |
| `stats.rs` (`StatsSummary`, mediana, CV%) | Pronto (100% portável) | Expor resumo estatístico nas saídas da `silicon-cli`. |
| `cache_memory_bench.rs` (sweep `4 KB → 256 MB`, `Write` puro, inter-core) | Pronto (100% portável) | Adicionar subcomando `silicon bench cache` na CLI. |
| `stress_tester.rs` (RAM multi-padrão MemTest86/TestMem5) | Pronto (100% portável) | Adicionar flag `--multi-pattern` em `silicon stress`. |
| `stress_tester.rs` (CPU Core Cycling) | Fallback sem afinidade | Implementar `pin_current_thread` com `sched_setaffinity` (via `libc`) no alvo `#[cfg(target_os = "linux")]`. |
| `workloads_bench.rs` (`v0.6.0`: SHA-256, compressão, GEMM FP32, parsing) | Pronto (100% portável) | Adicionar subcomando `silicon bench workloads` na CLI. |

## Limitações atuais no Linux

- Sem interface gráfica WPF, overlay de jogos, controle de iluminação/drivers ou gerenciamento de inicialização/apps do Windows.
- O benchmark de Ray Tracing (Direct3D 12 / DXR 1.1) permanece exclusivo para Windows.
- Sensores térmicos/elétricos específicos de placa-mãe e GPU dependem das integrações nativas do desktop Windows.

## Créditos

**silicon** é um projeto da **Void Studio** — [www.voidstudio.com.br](https://www.voidstudio.com.br).
