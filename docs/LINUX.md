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

- Toolchain Rust estável (`rustup` / `cargo` 1.83+ recomendado).
- Ferramentas básicas de build C/linker (`build-essential` em distribuições Debian/Ubuntu, ou equivalente).

## Compilar e testar o motor nativo (`native/silicon-engine`)

```bash
cd native/silicon-engine

# Executar testes unitários em modo release
cargo test --release --locked

# Compilar a biblioteca compartilhada (libsilicon_engine.so)
cargo build --release --locked
```

O artefato gerado fica em:

```text
native/silicon-engine/target/release/libsilicon_engine.so
```

## Compilar, testar e executar o CLI (`native/silicon-cli`)

```bash
cd native/silicon-cli

# Executar testes em modo release
cargo test --release --locked

# Compilar o binário otimizado
cargo build --release --locked
```

### Comandos disponíveis

```bash
# Informações básicas do sistema e ambiente
./target/release/silicon info

# Benchmarks individuais
./target/release/silicon bench memory
./target/release/silicon bench cpu
./target/release/silicon bench sim
./target/release/silicon bench cache
./target/release/silicon bench workloads

# Teste de estresse
./target/release/silicon stress
./target/release/silicon stress --seconds 5 --ram-mb 64 --multi-pattern
```

- **Sensores térmicos via `hwmon`:** `silicon info` lê temperaturas reais expostas pelo kernel em `/sys/class/hwmon/hwmon*/temp*_input` (além de `/proc/cpuinfo`, `/proc/meminfo` e `/proc/uptime`).
- **CI/CD oficial (`ubuntu-latest`):** `.github/workflows/publicar.yml` inclui o job `build-linux`, que executa `cargo test --release --locked --locked` em Linux real, compila `silicon` + `libsilicon_engine.so` e publica `silicon-linux-x86_64.tar.gz` + `SHA256SUMS-linux.txt` na release (requer a aba **Actions** habilitada no fork).

## Como interpretar os resultados

- `bench cache` mede latência em ns e leitura, escrita e cópia em GB/s para dez tamanhos entre 4 KiB e 256 MiB. Reserve memória livre para os buffers de origem e destino.
- `bench workloads` descarta uma rodada de aquecimento e mostra mediana, mínimo, máximo e coeficiente de variação de três rodadas por carga. O motor classifica como `unstable` resultados com CV ≥ 3%.
- `stress` executa a verificação de memória depois da fase de CPU. A opção `--multi-pattern` exige `--ram-mb` maior que zero. Escolha um tamanho que caiba na memória disponível. Erros de memória retornam código 1 e argumentos inválidos retornam 2.

## Limitações atuais no Linux

- Sem interface gráfica WPF, overlay de jogos, controle de iluminação/drivers ou gerenciamento de inicialização/apps do Windows.
- O benchmark de Ray Tracing (Direct3D 12 / DXR 1.1) permanece exclusivo para Windows.
- Sensores térmicos/elétricos específicos de placa-mãe e GPU dependem das integrações nativas do desktop Windows.

## Créditos

**silicon** é um projeto da **Void Studio** — [www.voidstudio.com.br](https://www.voidstudio.com.br).
