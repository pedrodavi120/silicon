# Curadoria Técnica de Forks & Issues (Referência) — silicon

Análise crítica baseada em inspeção real de arquivos, diffs e presença de testes nos forks mais ativos de [GustavoReset/ResetExplode](https://github.com/GustavoReset/ResetExplode) (100 forks consultados em `2026-12-31`).

> Documento mantido pela **Void Studio** ([www.voidstudio.com.br](https://www.voidstudio.com.br)) exclusivamente para **consulta e decisão arquitetural**. Nenhum código externo deve ser copiado sem revisão de segurança linha a linha e testes.

---

## 1. Issue #1 (Upstream): `Erro ao instalar o driver PawnIO`

- **Problema real:** usuário abre o app sem o driver PawnIO, clica em *Corrigir* e recebe `'winget' não é reconhecido como um comando interno ou externo`.
- **Status atual no `silicon` (`v0.19.0`):** **parcialmente resolvido.**
  - `UI/Windows/MainWindow.xaml.cs` (`BtnFixCpuSensors_Click`, linha 219) já verifica a existência de `%LocalAppData%\Microsoft\WindowsApps\winget.exe` antes de executar.
  - **Bug sutil restante (linha 235):** o comando ainda chama `cmd.exe /k winget install ...` (via `PATH`) em vez do caminho completo já validado. Em sessões elevadas como Administrador, `WindowsApps` pode não estar no `PATH`.
  - **Melhoria pendente (Issue #2 upstream):** adicionar fallback de download direto do instalador oficial do PawnIO (ou orientação/instalação do `winget`).

---

## 2. Atualização pelo próprio programa (`Check for Updates`)

| Abordagem | Avaliação | Recomendação |
| :--- | :--- | :--- |
| **GitHub Releases API + verificação SHA-256** | Zero dependência externa; consulta `releases/latest`, compara versão, baixa `silicon-Setup-*.exe` e `SHA256SUMS.txt` e valida o hash antes de executar. | **Adotar (melhor ROI e segurança)** |
| **Velopack** | Auto-update completo para `.NET 8` com delta updates e reinício automático. | Avaliar se quiser substituir o Inno Setup. |
| **`winget-pkgs`** | Permite `winget upgrade silicon`. | Complementar após estabilização de releases. |

---

## 3. Análise Técnica dos Forks Windows Mais Relevantes

### 3.1 `GabrielBarbosaSalvador/reset-explode` (ahead=10, pushed 2026-10-31)
- **O que há de bom (alto valor real):**
  - `AutoStart.cs` (76 linhas) + `MainWindow.Tray.cs` (137 linhas): inicialização automática com Windows e minimização limpa para bandeja (*system tray*).
  - `MainWindow.xaml.cs` (+65/-4): janela maximizada respeitando `WorkArea` do monitor sem esconder a barra de título.
  - `BlackBox.cs` (141 linhas) + `EventDiagnostics.cs` (793 linhas) + `MainWindow.Events.cs` (324 linhas): diagnóstico de eventos do Windows e registro tipo *caixa-preta* (muito além do que o título dos commits sugeria).
  - `publicar.bat` (+51/-2): fecha o executável elevado corretamente antes de sobrescrever.
- **Ponto de atenção / O que NÃO copiar:**
  - `assinatura/` (`criar-certificado.ps1`, `instalar-certificado.bat`, `assinar.ps1`): **certificado autoassinado local**. Não remove o alerta do SmartScreen para usuários externos, e instruir usuários a instalar certificados raiz é prática insegura.
  - Sem suíte de testes automatizados no diff.

### 3.2 `Lovelex/ResetExplode` (ahead=1, pushed 2026-11-02)
- **O que há de bom (baixo risco, implementação cirúrgica):**
  - `FanControlRow.cs` (122 linhas), `SensorMonitor.cs` (+19), `MainWindow.xaml.cs` (+22) e `MainWindow.xaml` (+65/-1).
  - Controle de ventoinhas direto na aba *Sensores* (Automático BIOS/driver ou Manual `0–100%`).
  - **Risco:** escrita em PWM/ventoinha exige salvaguardas claras (botão imediato *Restaurar Automático* e retorno seguro ao fechar o app).

### 3.3 `borracha1/ResetExplode` (ahead=5, pushed 2026-10-25)
- **O que há de bom (melhor rigor de engenharia entre os forks analisados):**
  - `LightProfiles.cs` (75 linhas) + `docs/perfis-iluminacao.md` (83 linhas): especificação explícita antes do código.
  - **Único fork Windows analisado com testes automatizados:** `LightProfilesTests.cs` (165 linhas) e `OpenRgbBackendTests.cs` (148 linhas).
  - Persistência de perfis RGB e retenção de cores ao fechar o OpenRGB.

### 3.4 `jhonbrito182/ResetExplode-Plus` (ahead=5, pushed 2026-10-27)
- **O que há de bom:**
  - Módulos isolados: `CustomCleaner.cs` (102 linhas), `InstalledProgramCatalog.cs` (57 linhas), `MainWindow.CustomCleanup.cs` (111 linhas) e `MainWindow.Uninstaller.cs` (129 linhas).
- **Ponto de atenção / Risco:**
  - Sem testes automatizados.
  - **Risco alto:** limpeza/desinstalação rodando como Administrador exige revisão rigorosa de *allowlist* e validação de caminhos (evitar deleção acidental ou *path traversal*).

---

## 4. Outros Forks & Issues Notáveis (Radar)

| Origem | Destaque |
| :--- | :--- |
| `GustavoReset/ResetExplode` **Issue #16** | Mostrar **ordem de preferência dos cores da CPU** (CPPC/ITMT) — casa diretamente com o nosso **CPU Core Cycling**. |
| `mathauscm/ResetExplodeLinux` | GUI Linux nativa em Rust, pacotes `AppImage`, `.deb` e `.rpm` e CI por distro. |
| `AudreyBruno/ABExplode` | Port da GUI inteira para **Avalonia** (Windows + Linux), clock do núcleo ativo e varredura de bad sectors. |
| `DLMIDIA/ResetExplode_MAC` (`ReStats`) | Port macOS/Apple Silicon em Swift (DDC/CI multi-monitor, temperatura de SoC). |
| `bascowave/TI-GA` | Foco em suporte técnico com agente remoto, scripts assinados e reconexão pós-queda de Wi-Fi. |
| `GustavoLeonel12/ResetExplode` | Páginas adicionais **Limpeza** e **Técnico**. |

---

## 5. Priorização Recomendada para Próximas Fases

1. **P0 — Correção PawnIO / `winget`:** usar caminho completo de `winget.exe` no `BtnFixCpuSensors_Click` + fallback de download oficial do PawnIO.
2. **P0 — `Check for Updates` nativo:** GitHub Releases API + verificação obrigatória de `SHA256SUMS.txt`.
3. **P1 — Desktop UX (`WorkArea` + System Tray):** corrigir maximização para não ocultar header e adicionar minimização para bandeja.
4. **P1 — Preferred Cores (Issue #16) + Perfis RGB (`borracha1`) + Controle de Ventoinhas (`Lovelex`):** sempre com testes unitários e salvaguarda de restauração.
5. **P2 — Diagnóstico `EventDiagnostics` / `BlackBox`:** avaliar após revisão de privacidade e volume de logs.
