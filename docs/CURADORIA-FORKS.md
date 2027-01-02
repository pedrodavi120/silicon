# Curadoria Técnica de Forks & Issues (Referência) — silicon

Análise crítica baseada em inspeção real de arquivos, diffs e presença de testes nos forks mais ativos de [GustavoReset/ResetExplode](https://github.com/GustavoReset/ResetExplode) (100 forks consultados em `2026-12-31`).

> Documento mantido pela **Void Studio** ([www.voidstudio.com.br](https://www.voidstudio.com.br)) exclusivamente para **consulta e decisão arquitetural**. Nenhum código externo deve ser copiado sem revisão de segurança linha a linha e testes.

---

## 1. Base verificada e instalação do PawnIO

A [base original `d5df989`](https://github.com/GustavoReset/ResetExplode/commit/d5df989fac07141c17aaa3262bddab2ac196cd29) é ancestral do silicon em `43cf53a` (confirmado com `git merge-base`). A revisão abaixo reconferiu os commits à frente e a lista de arquivos dos quatro forks Windows pela API de comparação do GitHub. As datas e contagens de linhas são da curadoria anterior. Os forks não foram compilados nem executados nesta revisão.

O [código original](https://github.com/GustavoReset/ResetExplode/blob/d5df989fac07141c17aaa3262bddab2ac196cd29/MainWindow.xaml.cs) verificava um caminho absoluto e depois chamava `winget` pelo `PATH` via `cmd.exe`. Isso explica a [falha relatada](https://github.com/GustavoReset/ResetExplode/issues/1) em sessões sem o alias no ambiente.

No [fluxo atual](../UI/Windows/MainWindow.xaml.cs), o usuário confirma a instalação, o aplicativo inicia diretamente o executável verificado e aguarda o resultado. Se faltar o WinGet ou a instalação falhar, a interface oferece orientação para instalação manual. Validar no Windows com e sem WinGet e com cancelamento da instalação.

## 2. Atualização manual

O [workflow de publicação](../.github/workflows/publicar.yml) usa a tag móvel `latest`. Comparar apenas o nome da tag não detecta novas versões. O fluxo consulta a API de releases e lê a versão da tag ou de `VERSION.txt` para a tag móvel, baixa o portátil `silicon.zip` por solicitação e confere o SHA-256 da API, do manifesto `SHA256SUMS.txt` e dos bytes baixados antes de salvar, sem executar o arquivo. A consulta fixa os identificadores dos arquivos daquela publicação. Se uma nova publicação substituir os arquivos, o cliente falha sem gravar outro ZIP. O cliente valida cada redirecionamento HTTPS para os servidores de arquivos do GitHub e limita a cadeia a quatro saltos. O manifesto publicado junto do ZIP permite detectar corrupção, mas não comprova autoria caso a conta de publicação seja comprometida.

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

## 5. Decisões na versão 0.20.0

- **Janela e bandeja.** Mantido o ajuste de área útil por monitor do original. O botão de bandeja preserva a coleta e reduz a frequência de consultas ao armazenamento para uma a cada 15 segundos. A restauração retoma a frequência normal. O menu Sair usa o fechamento da janela. O teste STA verifica restauração e descarte.
- **Iluminação.** Cinco perfis locais guardam efeito, cor, intensidade e velocidade. O carregamento é manual. Dispositivos e controle exclusivo não são gravados. Os testes abrangem persistência, substituição e dados inválidos. O encerramento tenta liberar todos os dispositivos mesmo após uma falha e avisa quando a restauração pode estar incompleta. Os testes usam controladores simulados. A resposta de controladores físicos continua dependente do equipamento.
- **Ventoinhas.** RPM e controle percentual ficam em leitura. Nenhum controlador físico foi validado para recuperar a curva automática após falha. Por isso a versão não altera PWM.
- **Diagnóstico.** Consulta local e sob demanda dos eventos 41 e 6008 dos últimos sete dias, limitada a 20 registros, sem gravação de histórico próprio. Os horários são de registro. Não há inferência de causa ou contagem duplicada de falhas.
- **Otimização.** A limpeza de armazenamento e a remoção de programas são encaminhadas às telas nativas do Windows. O processo elevado não recebe caminhos de exclusão personalizados.
- **CPU.** A aba de stress mostra as classes de agendamento e eficiência reportadas por grupo e núcleo. Valores reservados ou uniformes não discriminam os melhores núcleos. A consulta segue a [estrutura de CPU Sets do Windows](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-system_cpu_set_information).

## 6. Segunda revisão de forks

Consulta à [lista de forks](https://api.github.com/repos/GustavoReset/ResetExplode/forks?per_page=100), comparação das branches principais pela API do GitHub com a base `d5df989` e leitura seletiva dos arquivos abaixo. Os links fixam a revisão examinada. As recomendações descrevem o que aproveitar no silicon. Nenhum binário externo foi executado.

| Fork e evidência | Implementação observada | Aplicação ao silicon |
| :--- | :--- | :--- |
| GabOliSilva · [Visual QA](https://github.com/GabOliSilva/ResetExplode/blob/cd26c92a2ca3b04ac9f18652e3bb9e572e409623/.github/workflows/visual-qa.yml) | Captura páginas em modo headless, guarda imagens e compara com uma referência aprovada em modo de aviso. | Primeiro testar a abertura da janela com dados sintéticos. Evitar capturar nome da máquina e números de série. Comparações visuais precisam de DPI, fontes e tema fixos. |
| GabOliSilva · [AppUpdateService](https://github.com/GabOliSilva/ResetExplode/blob/cd26c92a2ca3b04ac9f18652e3bb9e572e409623/AppUpdateService.cs) | Trata a inexistência de release, confere cada redirecionamento, digest da API e manifesto, além da versão e arquitetura do executável. | Diferenciar uma release indisponível de uma falha de integridade. Para o ZIP portátil, conferir o manifesto no CI e no cliente. Dois hashes do mesmo publicador ainda dependem da confiança nessa conta. |
| eduardobrivas · [SensorSchedule](https://github.com/eduardobrivas/ResetExplode/blob/82f7e01e1a4a1a8d64079ed0a98b89cc762c172c/SensorSchedule.cs) | Separa intervalos de CPU/GPU, sensores lentos e discos. Reduz leituras em segundo plano quando não há consumidores ativos. | Medir custo e frequência de leituras S.M.A.R.T. na bandeja. Preservar a cadência de stress, overlay, iluminação e exportação quando ativos. |
| GTanakaa · [CrashDiagnostics](https://github.com/GTanakaa/MelhoraAi---Fork-ResetExplode/blob/728ecc517b03603f0ef633efde27a1ca3c2dff41/CrashDiagnostics.cs) | Correlaciona Kernel-Power 41 com o horário UTC do evento 6008 e consulta a disponibilidade de dumps. | Preferir consulta local sob demanda com intervalo limitado. Separar horário da queda e do próximo boot e evitar atribuir causa a partir do evento 41 isolado. |
| KaoreSactra · [Authenticode](https://github.com/KaoreSactra/IrisExplode/blob/f07cb54bb334fd3d89e5c84ee16b29fab151d76a/Authenticode.cs) | Isola a chamada a WinVerifyTrust. | O [instalador do SDK](../Integrations/CorsairSdkInstaller.cs) já disponibiliza essa rotina ao [gerenciador de drivers](../Tools/DriverManager.cs). Reutilizar a implementação existente e validar o publicador esperado. |
| mathauscm · [Release Linux](https://github.com/mathauscm/ResetExplodeLinux/blob/e858d19f6ffc3c47c7e90337271f07ed8b716e36/.github/workflows/release.yml) | Valida versão e instaladores Tauri e executa `sha256sum -c` antes de publicar. | Validar os hashes dos arquivos efetivamente empacotados e executar a CLI extraída. A CLI atual dispensa a pilha gráfica Tauri. |

A [issue original #16](https://github.com/GustavoReset/ResetExplode/issues/16) continua aberta na consulta e pede a preferência do Windows pelos núcleos. Nos arquivos examinados não foi identificada uma fonte confiável para ordenar todos os núcleos. Exibir apenas informações efetivamente reportadas pelo sistema, distinguindo a classe de eficiência, a preferência de agendamento e o desempenho medido pelo benchmark.
