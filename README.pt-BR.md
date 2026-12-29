<p align="center">
  <a href="README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <strong>Português (Brasil)</strong> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <img src="crates/app/assets/app_icon.png" alt="Ícone do RustExplorer" width="132">
</p>

<h1 align="center">RustExplorer</h1>

<p align="center">
  <strong>Seus arquivos, na velocidade nativa.</strong><br>
  Um gerenciador de arquivos para desktop no Windows, escrito em Rust com GPUI.<br>
  Rápido, leve e cheio de ferramentas que o Explorador de Arquivos do Windows não tem.
</p>

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer/releases/latest"><img alt="Último release" src="https://img.shields.io/github/v/release/marcozsh/rustexplorer?label=release&color=e63946"></a>
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-0078D4">
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-orange">
  <img alt="GPUI 0.2" src="https://img.shields.io/badge/UI-GPUI%200.2-blue">
  <img alt="Licença MIT" src="https://img.shields.io/badge/license-MIT-green">
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#capturas-de-tela">Capturas de tela</a> ·
  <a href="#recursos">Recursos</a> ·
  <a href="#comparação">Comparação</a> ·
  <a href="#atalhos-de-teclado">Atalhos</a> ·
  <a href="#compilando-a-partir-do-código-fonte">Compilar</a>
</p>

---

## Por que RustExplorer?

RustExplorer é uma alternativa rápida e nativa ao Explorador de Arquivos do Windows para quem quer mais controle sobre seus arquivos sem instalar plugins, criar contas ou esperar uma janela pesada abrir.

- **Realmente leve** — apenas as linhas visíveis são renderizadas, nenhum índice recursivo é criado na inicialização e os caches permanecem limitados. Em um teste com uma Área de Trabalho grande, ficou estável em torno de **~27 MB de RAM**, contra **~146 MB** do Explorador de Arquivos do Windows no mesmo teste. Imagens que saem da tela também liberam seus recursos de GPU.
- **Painel duplo nativo** — dois painéis independentes (`Ctrl+D`) com navegação e seleção próprias. Copie, mova e arraste arquivos entre pastas sem abrir uma segunda janela.
- **Compress integrado** — ZIP é integrado; 7Z, RAR, TAR e TAR.GZ ficam disponíveis quando a ferramenta correspondente está instalada. Um popup modal mostra o progresso e ferramentas externas rodam sem janelas de console.
- **Celulares e USB** — detecta celulares e armazenamento MTP ao conectar e os navega dentro do app: visualizar, copiar, mover, renomear, excluir, criar pastas e arrastar e soltar entre PC e celular.
- **Quick Look com Espaço** — painel de visualização redimensionável para imagens, pôsteres de vídeos, PDFs paginados, texto, detalhes de pastas e metadados.
- **Miniaturas de vídeo** — carrega um quadro de pôster para vídeos pelo Windows Shell e sobrepõe o ícone do reprodutor associado no canto, com moldura de filme estilo Explorador na grade e a mesma visualização no Quick Look.
- **Navegação e organização** — abas, histórico, barra de endereço editável, busca difusa com filtros `ext:`, `size:` e `type:`, busca de conteúdo, tags coloridas, renomeação em massa, nomes únicos ao copiar, desfazer/refazer básico e barras de rolagem verticais arrastáveis nas listas de arquivos.
- **Arrastar e soltar completo** — dentro do app, entre painéis, sobre favoritos da barra lateral ou segmentos anteriores do caminho na barra de endereço, de e para outros aplicativos com OLE nativo e entre PC e celular.
- **Interface GPU nativa** — janela sem moldura no GPUI com fontes e ícones do Windows 11, temas **Light / Dark / System**, visualizações Details e Large icons, zoom com `Ctrl+roda`, um efeito de janela **Liquid Glass** opcional para **Windows** (desfoque acrílico, cores em movimento, painéis de vidro translúcidos, predefinições de cores, cores RGB personalizadas e intensidade) e uma aba Settings para tema, efeito da janela e pasta inicial.
- **Portátil ou instalado** — execute o único `.exe` sem instalar nada ou use o instalador opcional por usuário com atalhos, integração com o Explorador e desinstalador limpo.
- **Código aberto (MIT)** — escrito em Rust, fácil de inspecionar, auditar e estender.

- **Seis idiomas de interface** — inglês, espanhol, francês, alemão, português (Brasil) e russo. Segue o idioma de exibição do Windows por padrão e pode ser alterado em **Settings**.

## Capturas de tela

<p align="center">
  <img src="docs/screenshots/details-preview.png" alt="RustExplorer na visualização de detalhes com o painel de visualização mostrando sunrise.jpg" width="100%">
</p>
<p align="center"><sub><strong>Visualização Details + Quick Look</strong> — imagens, PDFs, texto e metadados sem abrir outro app.</sub></p>

<p align="center">
  <img src="docs/screenshots/grid-view.png" alt="RustExplorer na visualização de ícones grandes com miniaturas de imagens" width="100%">
</p>
<p align="center"><sub><strong>Large icons</strong> — navegue por pastas com miniaturas e cartões limpos.</sub></p>

<p align="center">
  <img src="docs/screenshots/dual-pane.png" alt="RustExplorer com painel duplo: fotos na grade à esquerda e arquivos de design à direita" width="100%">
</p>
<p align="center"><sub><strong>Painel duplo</strong> — duas pastas independentes lado a lado.</sub></p>

<p align="center">
  <img src="docs/screenshots/compress-menu.png" alt="Menu de contexto do RustExplorer com submenu Compress mostrando ZIP, 7Z, RAR, TAR e TAR.GZ" width="100%">
</p>
<p align="center"><sub><strong>Compress integrado</strong> — ZIP, 7Z, RAR, TAR e TAR.GZ com progresso.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-dark.png" alt="RustExplorer com o efeito Liquid Glass (somente Windows) no tema escuro: painéis translúcidos sobre um fundo de cores em movimento" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Escuro (somente Windows)</strong> — fundo acrílico, cores em movimento e painéis de vidro translúcidos.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-light.png" alt="RustExplorer com o efeito Liquid Glass (somente Windows) no tema claro" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Claro (somente Windows)</strong> — o mesmo efeito de vidro configurável no tema claro.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors.png" alt="Painel de personalização de cores do Liquid Glass no tema escuro com predefinições, amostras de cor e controles RGB" width="100%">
</p>
<p align="center"><sub><strong>Cores do Liquid Glass</strong> — predefinições, cores RGB personalizadas e intensidade aplicadas na hora.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors-light.png" alt="Painel de personalização de cores do Liquid Glass no tema claro" width="100%">
</p>
<p align="center"><sub><strong>Cores do Liquid Glass — Claro</strong> — os mesmos controles de personalização no tema claro.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings.png" alt="Configurações do RustExplorer mostrando a seção Efeito da janela com os cartões Padrão e Liquid Glass (somente Windows) no tema escuro" width="100%">
</p>
<p align="center"><sub><strong>Configurações do efeito de janela</strong> — alterne entre Padrão e Liquid Glass (somente Windows).</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings-light.png" alt="Configurações do RustExplorer mostrando a seção Efeito da janela no tema claro" width="100%">
</p>
<p align="center"><sub><strong>Configurações do efeito de janela — Claro</strong> — configurações adaptadas ao tema claro.</sub></p>

## Recursos

### Leve por design
Apenas as linhas visíveis são renderizadas. O RustExplorer lê as pastas diretamente do disco, monitora as pastas visíveis para mudanças externas, mantém caches de ícones e miniaturas limitados e libera recursos de GPU de imagens que saem da tela. Ao minimizar, o working set do processo é reduzido ainda mais.

### Painel duplo
Abra um segundo painel com `Ctrl+D`. Cada lado tem suas próprias abas, histórico, breadcrumb, busca, ordenação e seleção. Copie, mova ou arraste entre painéis sem abrir outra janela.

### Compressão e arquivos
- **Compress** no menu de contexto com ZIP, 7Z, RAR, TAR ou TAR.GZ conforme as ferramentas instaladas.
- Popup modal de progresso: porcentagem real para ZIP e 7Z, animação indeterminada para RAR/TAR/TAR.GZ.
- Ferramentas externas rodam ocultas, sem janelas de console.
- Navegue por arquivos `.zip` como pastas virtuais, extraia tudo ou apenas a seleção e abra arquivos de dentro de um ZIP. Caminhos inseguros são rejeitados.
- **Lixeira** como aba na barra lateral: navegue pelos itens excluídos de todas as unidades, restaure-os ao local original, exclua permanentemente, esvazie a lixeira com confirmação e envie para a lixeira os arquivos excluídos no RustExplorer. Exclusões grandes rodam em segundo plano com um popup modal de progresso: porcentagem real na exclusão permanente e barra animada ao mover para a lixeira.
- **Verificação de atualizações** — consulta o GitHub Releases no máximo uma vez a cada 24 horas (persistido entre execuções) e manualmente em **Settings**; a barra lateral mostra **Atualização disponível** quando há uma versão mais recente. Detecta se a cópia é portátil ou instalada, baixa o arquivo correspondente (`rustexplorer.exe` ou `RustExplorer-Setup.exe`), executa o instalador em cópias instaladas ou substitui e reinicia o executável portátil.

### Celulares, unidades USB e shell
Unidades conectadas aparecem automaticamente com barras de capacidade. Celulares MTP aparecem como dispositivos portáteis e podem ser navegados, pesquisados, visualizados e modificados dentro do RustExplorer: criar pastas, renomear, excluir, copiar/recortar/colar e arrastar e soltar nos dois sentidos entre PC e celular.

### Quick Look e visualização
Pressione `Espaço` ou `Ctrl+P` para mostrar ou ocultar o painel de visualização. Ele suporta imagens, pôsteres de vídeos (com o ícone do reprodutor), PDFs paginados, texto, diretórios, informações binárias e erros, atualiza com a seleção e pode ser redimensionado arrastando a borda.

### Navegação, busca e organização
- Abas com abertura/fechamento por clique do meio, histórico voltar/avançar/acima e barra de endereço com migalhas clicáveis: clique em qualquer segmento anterior para navegar; clique no segmento atual, na área vazia ou pressione `Ctrl+L`/`Alt+D` para editar o caminho completo como input.
- Busca na pasta atual com correspondência difusa e filtros: `ext:rs,ts`, `size:>1mb`, `size:<500kb`, `type:file`, `type:dir`.
- Busca de conteúdo, renomeação em massa, tags coloridas e nomes únicos `nome - Copy.ext` ao copiar na mesma pasta.
- Ordenação por nome, tipo, data de modificação ou tamanho, crescente ou decrescente; a coluna e a direção escolhidas são lembradas em `settings.json`, com **data de modificação (decrescente)** por padrão.
- Favoritos e unidades na barra lateral: fixe pastas pelo menu de contexto, arraste para reordenar ou fixar nas bordas, e solte arquivos sobre um favorito para movê-los ou copiá-los para lá.

### Integração com o Explorador
- **Open in RustExplorer** nos menus de contexto de pastas e do fundo de pastas.
- Manipulador padrão de pastas opcional no instalador; os valores anteriores do Registro são restaurados ao desinstalar.
- Arrastar e soltar OLE nativo de e para o Explorador, navegadores (incluindo `<input type="file">`), editores e outros apps.
- Abra arquivos com o app padrão do sistema ou **Open with…**; caixa de diálogo nativa de Propriedades com `Alt+Enter`.

## Comparação

| Recurso | RustExplorer | Explorador de Arquivos do Windows |
| --- | --- | --- |
| Uso de memória (Área de Trabalho, medição própria) | **~27 MB estáveis** | ~146 MB no mesmo teste |
| Painel duplo nativo | Sim (`Ctrl+D`) | Não integrado (requer duas janelas) |
| Compressão integrada | ZIP, 7Z, RAR, TAR, TAR.GZ com progresso | Principalmente ZIP; RAR requer WinRAR |
| Suporte a celulares MTP | Navegação, escrita e arrastar e soltar dentro do app | Integração básica do sistema |
| Tags coloridas visuais | Sim, persistentes | Não nativo para arquivos |
| Renomeação em massa e busca de conteúdo | Integrados | Requer extensão ou PowerShell |
| Visualização com Espaço + PDF paginado | Integrada | Painel de visualização mais limitado |
| ZIP navegável com extração seletiva | Sim | Sim |
| Interface GPU e temas | Sim (Light / Dark / System) | Sim (depende da versão) |
| Código aberto e extensível | MIT | Proprietário |

## Download

O RustExplorer roda no **Windows 11 (x64)**. Sem contas, sem telemetria e sem serviços em segundo plano.

### Instalador (recomendado)

[**Baixar RustExplorer-Setup.exe**](https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe) · ~5,0 MB

- Instalação por usuário em `%LOCALAPPDATA%\Programs\RustExplorer` — não requer administrador.
- Atalho no Menu Iniciar e atalho opcional na área de trabalho.
- Menu de contexto opcional **Open in RustExplorer** para pastas.
- Manipulador padrão de pastas opcional; os valores anteriores do Registro são restaurados ao desinstalar.
- Desinstalador limpo que mantém seus dados em `%LOCALAPPDATA%\RustExplorer`.
- Executar o instalador novamente atualiza o app e mantém suas configurações.

### Portátil

[**Baixar rustexplorer.exe**](https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe) · ~10,7 MB

- Um único executável: baixe e execute.
- Sem instalação, direitos de administrador ou alterações no Registro.
- Ideal para pendrives, testes ou manter uma cópia junto da versão instalada.

As duas builds vinculam o runtime do Visual C++ estaticamente, então funcionam em um Windows 11 limpo sem instalar o Visual C++ Redistributable.

### Ou direto pelo PowerShell

Portátil:

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe -OutFile rustexplorer.exe
```

Instalador:

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe -OutFile RustExplorer-Setup.exe
```

Os checksums SHA-256 são publicados como `SHA256SUMS.txt` na página de [Releases](https://github.com/marcozsh/rustexplorer/releases).

> [!WARNING]
> **Aviso do Windows SmartScreen / antivírus:** por enquanto o RustExplorer é distribuído sem certificado comercial de assinatura de código Authenticode. O Windows SmartScreen ou alguns antivírus podem mostrar um aviso ou detectar um falso positivo. O RustExplorer é código aberto (MIT) — você pode inspecionar e compilar por conta própria — e verificar os downloads com o `SHA256SUMS.txt` publicado no release. Se o Windows mostrar *"O Windows protegeu seu PC"*, escolha **Mais informações → Executar assim mesmo**. Se o antivírus bloquear o arquivo, adicione uma exceção somente após verificar o checksum e a origem.

## Uso

Execute o app normalmente ou passe uma pasta, arquivo ou `.zip` como primeiro argumento:

```powershell
rustexplorer.exe "C:\caminho\para\pasta"
rustexplorer.exe "C:\caminho\para\arquivo.zip"
rustexplorer.exe "C:\caminho\para\arquivo.txt"   # abre a pasta pai
```

- Sem argumentos, o RustExplorer abre a pasta inicial configurada (se existir) ou o diretório atual.
- A aba **Settings** (no final da barra lateral) permite alternar entre os temas Light, Dark e System e definir a pasta inicial.
- As configurações ficam em `%LOCALAPPDATA%\RustExplorer\settings.json`.

### Dados e persistência

O RustExplorer guarda seus dados em `%LOCALAPPDATA%\RustExplorer` (independente do diretório atual e de onde o `.exe` está):

- `settings.json` — modo de visualização, tema e pasta inicial.
- `pinned.json` — favoritos da barra lateral e entradas de unidades.
- `tags.json` — tags coloridas persistentes.
- `thumbnails\` — cache em disco de miniaturas.
- Arquivos antigos de cache de índice (`index.cache`, `index.root`) não são mais criados e são removidos automaticamente. Arquivos antigos no CWD (`.rustexplorer_*.json`, `.finder_*.json`) são migrados quando necessário.

## Atalhos de teclado

| Atalho | Ação |
| --- | --- |
| **Navegação** | |
| `Ctrl+L` / `Alt+D` | Editar a barra de endereço (seleciona todo o caminho); clicar em migalhas anteriores navega |
| Clicar / arrastar na barra de endereço | Posicionar o cursor / selecionar um trecho |
| `Shift+clique`, `Shift+setas`, `Shift+Home/End` | Estender a seleção |
| `Ctrl+←` / `Ctrl+→` | Pular por palavras em campos de texto |
| `Alt+←` / `Alt+→` | Voltar / avançar |
| `Alt+↑` / `Backspace` | Ir para a pasta pai |
| `Enter` | Abrir pasta ou arquivo selecionado |
| Duplo clique | Abrir pasta / arquivo com o app padrão |
| Clique do meio em pasta ou favorito | Abrir em uma nova aba |
| Clique do meio em aba | Fechar essa aba |
| **Abas e painéis** | |
| `Ctrl+T` / `Ctrl+W` | Nova aba / fechar aba |
| `Ctrl+D` | Ativar/desativar painel duplo |
| `Ctrl+1` / `Ctrl+2` | Visualização Details / Large icons |
| `Ctrl+P` | Mostrar ou ocultar o painel de visualização |
| `Espaço` | Visualização Quick Look |
| `Ctrl + roda do mouse` | Zoom de ícones e miniaturas; alterna a visualização nos limites |
| **Área de transferência e edição** | |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copiar / recortar / colar arquivos ou texto em campos |
| `Ctrl+A` | Selecionar todos os arquivos do painel ativo / todo o texto de um campo |
| `F2` | Renomear o item selecionado |
| `Delete` | Excluir os itens selecionados |
| `Shift+clique` | Adicionar/remover um item da seleção |
| `Ctrl+Z` / `Ctrl+Y` | Desfazer / refazer (básico) |
| `Esc` | Limpar busca, fechar menu/diálogo ou cancelar arraste |
| **Campos de texto** | |
| Digitar para buscar | Focar a busca e filtrar a pasta atual |
| `Home` / `End` / setas | Mover o cursor; `Shift` estende a seleção |
| `Ctrl+Backspace` / `Ctrl+Delete` | Apagar a palavra anterior / seguinte |
| `Ctrl+A/C/X/V` | Selecionar tudo / copiar / recortar / colar no campo ativo |

## Compilando a partir do código-fonte

Requisitos:

- Rust estável (testado com Rust 1.91.1).
- Windows 11 e MSVC Build Tools / Windows SDK.

```powershell
# Executar em modo debug
cargo run

# Compilar e executar otimizado
cargo run --release

# Compilar o binário release
cargo build --release -p rustexplorer

# Executar testes
cargo test --workspace
```

O binário release é gerado em `target\release\rustexplorer.exe`. O arquivo `.cargo/config.toml` do repositório ativa `+crt-static` para `x86_64-pc-windows-msvc`, então builds release não precisam de `VCRUNTIME140.dll`.

### Compilando o instalador

O instalador opcional é construído com **Inno Setup 6** usando `installer/RustExplorer.iss` e `installer/build-installer.ps1`.

```powershell
# Compilar release + instalador -> target\installer\RustExplorer-Setup.exe e SHA256SUMS.txt
.\installer\build-installer.ps1

# Empacotar um binário release já compilado
.\installer\build-installer.ps1 -SkipBuild -Version 1.7.0

# Assinar o executável e o instalador (opcional)
.\installer\build-installer.ps1 -CertificatePath .\cert.pfx -CertificatePassword "***"
```

`-SignTool` pode ser informado explicitamente; caso contrário, `signtool.exe` é procurado no PATH ou no Windows SDK. O script também aceita as variáveis de ambiente `RUSTEXPLORER_SIGNTOOL`, `RUSTEXPLORER_CERT_PATH` e `RUSTEXPLORER_CERT_PASSWORD`.

O workflow do GitHub Actions `.github/workflows/build-installer.yml` compila o portátil e o instalador em `workflow_dispatch` (com input opcional `release_tag` para anexar os assets a um release existente) e em `release: published`. Ele baixa o Inno Setup 6.7.3 diretamente do GitHub e verifica seu SHA-256, depois anexa `RustExplorer-Setup.exe`, `SHA256SUMS.txt` e `rustexplorer.exe` ao release. Segredos opcionais de assinatura: `SIGNING_PFX_BASE64` e `SIGNING_PFX_PASSWORD`.

## Estrutura do projeto

```text
RustExplorer/
├── crates/
│   ├── app/       # App desktop GPUI (binário rustexplorer.exe)
│   ├── core/      # Operações de arquivos, busca, preview, tags, undo
│   └── common/    # Tipos compartilhados FileEntry e EntryKind
├── docs/
│   └── screenshots/
├── installer/     # Script Inno Setup e build/assinatura
├── .cargo/
│   └── config.toml  # Flags de CRT estático para Windows MSVC
├── .github/
│   └── workflows/   # Workflow de instalador/release
├── Cargo.toml
├── README.md      # English (principal)
├── README.es.md   # Español
├── README.fr.md   # Français
├── README.de.md   # Deutsch
├── README.pt-BR.md # Português (Brasil)
└── README.ru.md   # Русский
```

- A interface é uma única view GPUI (`FinderView`) dividida em renderers em `app/ui/` e lógica em `app/actions/`.
- As listagens de pastas são lidas diretamente do disco; um watcher leve atualiza as pastas visíveis quando há mudanças externas.
- Operações de arquivos, previews, renderização de PDF, miniaturas, compressão, exclusão (incluindo movimentos para a lixeira e exclusões permanentes) e detecção de dispositivos rodam fora da thread de UI quando necessário.

## Limitações conhecidas

- O painel direito do painel duplo aceita apenas pastas do sistema de arquivos local (não locais ZIP ou MTP/shell).
- A busca filtra a pasta atual; a interface não usa o antigo `FileIndex` global.
- Desfazer/refazer é básico (excluir/renomear arquivos), não um histórico completo de transações.
- Arrastar para fora nativo funciona com apps externos, mas o fantasma de arraste personalizado não aparece em todos os destinos externos.
- Pastas MTP/shell dependem de atualização manual para mudanças externas; copiar pastas entre dois locais MTP usa cache+upload para arquivos e não é suportado para pastas.

## Licença

MIT © RustExplorer contributors.

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer">GitHub</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/releases">Releases</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/issues">Issues</a> ·
  <a href="https://github.com/marcozsh/rustexplorer#readme">Documentação</a>
</p>
