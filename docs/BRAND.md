# Identidade Visual — silicon

Guia de marca e sistema visual do **silicon**, um produto mantido pela **Void Studio** ([www.voidstudio.com.br](https://www.voidstudio.com.br)), consolidado a partir dos tokens monocromáticos de `UI/Themes/Theme.xaml` e `UI/Themes/ThemeManager.cs`.

## 1. Conceito

O **silicon** adota estética **monocromática, técnica e minimalista**, inspirada em instrumentos de precisão e dashboards de telemetria modernos (sem neon, sem gradientes saturados e sem emojis em UI).

- **Símbolo:** emblema geométrico abstrato representando um *die*/wafer de silício com cortes ortogonais de precisão que sugerem um "S" sutil sem recorrer a texto literal.
- **Uso do símbolo:** sempre com respiro mínimo equivalente a 25% da largura total ao redor da marca.

## 2. Variantes da Logo

| Arquivo | Uso | Fundo |
| :--- | :--- | :--- |
| `docs/assets/logo-readme.png` | Símbolo quadrado em documentação | Badge branco `#FFFFFF` com cantos arredondados |
| `docs/assets/silicon-wordmark.png` | Wordmark horizontal no cabeçalho do `README.md` | Transparente, letras brancas |
| `Assets/logo.png` | Interface interna (modo escuro) | Transparente / Obsidian `#09090B` |
| `Assets/logo-dark.png` | Interface interna (modo claro) | Transparente / Claro `#FFFFFF` |
| `Assets/logo-badge.png` | Badge/emblema quadrado da aplicação | Sólido monocromático |
| `Assets/app.ico` | Ícone do executável e barra de tarefas Windows | Múltiplas resoluções |
| `Assets/void-studio-logo.png` | Wordmark institucional da Void Studio na interface | Superfície escura `#09090B` (wordmark branco/violeta) |
| `docs/assets/void-studio-logo.png` | Wordmark da Void Studio em documentação e README | Superfície escura `#09090B` (wordmark branco/violeta) |
| `docs/assets/void-studio-badge.png` | Badge institucional da Void Studio | Superfície escura `#09090B` (wordmark branco/violeta) |

> **Regra de aplicação da marca Void Studio:** o wordmark branco/violeta da **Void Studio** deve ser exibido sempre sobre superfícies escuras `#09090B` para preservar contraste e legibilidade.

## 3. Paleta de Cores

Espelhada diretamente nos tokens `DynamicResource` de `UI/Themes/Theme.xaml` e `ThemeManager.cs`:

| Token | Modo Escuro (Padrão) | Modo Claro | Papel |
| :--- | :--- | :--- | :--- |
| `Bg` | `#000000` | `#FFFFFF` | Fundo raiz da janela |
| `Panel` | `#080808` | `#F2F2F2` | Menu lateral e painéis |
| `Card` | `#0E0E0E` | `#FFFFFF` | Superfície de cartões |
| `Hover` | `#181818` | `#E4E4E4` | Estado de interação |
| `Line` | `#1F1F1F` | `#CFCFCF` | Bordas sutis (1px) |
| `LineStrong` | `#3A3A3A` | `#8A8A8A` | Bordas de destaque |
| `Fg` | `#F5F5F5` | `#111111` | Texto e ação primária |
| `Muted` | `#8C8C8C` | `#3F3F3F` | Rótulos e texto secundário |
| `Faint` | `#4A4A4A` | `#5C5C5C` | Texto terciário / divisores |
| `Ink` | `#000000` | `#FFFFFF` | Contraste sobre botão primário |

> **Regra de overlay:** `OverlayWindow` e `ToastWindow` permanecem sempre em modo escuro, pois são renderizados sobre jogos e área de trabalho.

## 4. Tipografia

| Uso | Família | Peso / Escala |
| :--- | :--- | :--- |
| Interface e títulos | Segoe UI / sistema Windows | `H1` 26px SemiBold · `Sub` 13px · `Label` 10.5px SemiBold |
| Telemetria e métricas | `Cascadia Mono`, `Consolas` | `Big` 22px (alinhamento tabular para sensores, FPS e clocks) |
| Ícones | `Segoe Fluent Icons`, `Segoe MDL2 Assets` | Vetoriais padronizados (proibido uso de emojis de texto) |

## 5. Forma & Elevação

- **Cartões (`CardBorder`):** `CornerRadius="16"`, borda `1px` (`Line`), `Padding="20"`, sem sombra pesada.
- **Botões:** `CornerRadius="10"`, transição de opacidade (`0.85` hover / `0.7` pressionado / `0.3` desabilitado).
- **Diretriz:** zero emojis Unicode em botões, badges, títulos de interface ou documentação pública.
