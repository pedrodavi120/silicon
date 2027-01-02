# Curadoria Técnica de Forks & Issues (Referência) — silicon

Análise crítica baseada em inspeção real de arquivos, diffs e presença de testes nos forks mais ativos de [GustavoReset/ResetExplode](https://github.com/GustavoReset/ResetExplode) (100 forks consultados em `2026-12-31`).

> Documento mantido pela **Void Studio** ([www.voidstudio.com.br](https://www.voidstudio.com.br)) exclusivamente para **consulta e decisão arquitetural**. Nenhum código externo deve ser copiado sem revisão de segurança linha a linha e testes.

---

## 1. Base verificada e instalação do PawnIO

A [base original `d5df989`](https://github.com/GustavoReset/ResetExplode/commit/d5df989fac07141c17aaa3262bddab2ac196cd29) é ancestral do silicon em `43cf53a` (confirmado com `git merge-base`). A revisão abaixo reconferiu os commits à frente e a lista de arquivos dos quatro forks Windows pela API de comparação do GitHub. As datas e contagens de linhas são da curadoria anterior. Os forks não foram compilados nem executados nesta revisão.

O [código original](https://github.com/GustavoReset/ResetExplode/blob/d5df989fac07141c17aaa3262bddab2ac196cd29/MainWindow.xaml.cs) verificava um caminho absoluto e depois chamava `winget` pelo `PATH` via `cmd.exe`. Isso explica a [falha relatada](https://github.com/GustavoReset/ResetExplode/issues/1) em sessões sem o alias no ambiente.

No [fluxo atual](../UI/Windows/MainWindow.xaml.cs), o usuário confirma a instalação, o aplicativo inicia diretamente o executável verificado e aguarda o resultado. Se faltar o WinGet ou a instalação falhar, a interface oferece orientação para instalação manual. Validar no Windows com e sem WinGet e com cancelamento da instalação.

## 2. Atualização manual

O [workflow de publicação](../.github/workflows/publicar.yml) usa a tag móvel `latest`. Comparar apenas o nome da tag não detecta novas versões. O fluxo escolhido consulta `VERSION.txt`, baixa o portátil `silicon.zip` por solicitação e confere a entrada correspondente em `SHA256SUMS.txt` antes de salvar, sem executar o arquivo. O manifesto publicado junto do ZIP permite detectar corrupção, mas não comprova autoria caso a conta de publicação seja comprometida.

## 3. Comparação dos forks Windows

### 3.1 [GabrielBarbosaSalvador/reset-explode @ dbd2251](https://github.com/GabrielBarbosaSalvador/reset-explode/compare/d5df989fac07141c17aaa3262bddab2ac196cd29...dbd2251ab30efb9d03b2db64b6e1e1eef498541d) (ahead=10, pushed 2026-10-31)
- **O que há de bom (alto valor real):**
  - `AutoStart.cs` (76 linhas) + `MainWindow.Tray.cs` (137 linhas): inicialização automática com Windows e minimização limpa para bandeja (*system tray*).
  - `MainWindow.xaml.cs` (+65/-4): janela maximizada respeitando `WorkArea` do monitor sem esconder a barra de título.
  - `BlackBox.cs` (141 linhas) + `EventDiagnostics.cs` (793 linhas) + `MainWindow.Events.cs` (324 linhas): diagnóstico de eventos do Windows e registro tipo *caixa-preta* (muito além do que o título dos commits sugeria).
  - `publicar.bat` (+51/-2): fecha o executável elevado corretamente antes de sobrescrever.
- **Ponto de atenção / O que NÃO copiar:**
  - `assinatura/` (`criar-certificado.ps1`, `instalar-certificado.bat`, `assinar.ps1`): **certificado autoassinado local**. Não remove o alerta do SmartScreen para usuários externos, e instruir usuários a instalar certificados raiz é prática insegura.
  - Sem suíte de testes automatizados no diff.

### 3.2 [Lovelex/ResetExplode @ ba53aa6](https://github.com/Lovelex/ResetExplode/compare/d5df989fac07141c17aaa3262bddab2ac196cd29...ba53aa635b24db55dfd0b01746836a381c600823) (ahead=1, pushed 2026-11-02)
- **O que há de bom (baixo risco, implementação cirúrgica):**
  - `FanControlRow.cs` (122 linhas), `SensorMonitor.cs` (+19), `MainWindow.xaml.cs` (+22) e `MainWindow.xaml` (+65/-1).
  - Controle de ventoinhas direto na aba *Sensores* (Automático BIOS/driver ou Manual `0–100%`).
  - **Risco:** escrita em PWM/ventoinha exige salvaguardas claras (botão imediato *Restaurar Automático* e retorno seguro ao fechar o app).

### 3.3 [borracha1/ResetExplode @ 3ba4be5](https://github.com/borracha1/ResetExplode/compare/d5df989fac07141c17aaa3262bddab2ac196cd29...3ba4be5a932552fb8199a3e5575ad939fdf10724) (ahead=5, pushed 2026-10-25)
- **O que há de bom (melhor rigor de engenharia entre os forks analisados):**
  - `LightProfiles.cs` (75 linhas) + `docs/perfis-iluminacao.md` (83 linhas): especificação explícita antes do código.
  - **Único fork Windows analisado com testes automatizados:** `LightProfilesTests.cs` (165 linhas) e `OpenRgbBackendTests.cs` (148 linhas).
  - Persistência de perfis RGB e retenção de cores ao fechar o OpenRGB.

### 3.4 [jhonbrito182/ResetExplode-Plus @ 98ca127](https://github.com/jhonbrito182/ResetExplode-Plus/compare/d5df989fac07141c17aaa3262bddab2ac196cd29...98ca1273b1b6be2f998c12d96d5057cf397caca1) (ahead=5, pushed 2026-10-27)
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

## 5. Próximas decisões

1. **Janela e bandeja.** Tanto a base original quanto o silicon já possuem `MaximizeHook` para a área útil por monitor. Reproduzir qualquer falha com DPI misto antes de substituir esse código. Para a bandeja, testar se a opção Sair encerra a coleta e libera o ícone.
2. **Perfis RGB.** Priorizar o exemplo do borracha1. O [backend existente](../Integrations/LightBackends.cs) já negocia a conexão OpenRGB. Testar perfis inválidos, dispositivos desconectados e restauração após reinício antes de habilitar persistência.
3. **Ventoinhas.** Manter a leitura até validar a restauração do modo automático após erro e encerramento em hardware real. Não oferecer controle manual em controladores sem recuperação confiável.
4. **Diagnóstico e limpeza.** Definir retenção e consentimento antes de registrar eventos. Manter a limpeza personalizada fora do fluxo elevado até testar limites de diretório e pontos de junção.
