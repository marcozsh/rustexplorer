<p align="center">
  <a href="README.md">English</a> · <strong>Español</strong> · <a href="README.fr.md">Français</a> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <img src="crates/app/assets/app_icon.png" alt="Icono de RustExplorer" width="132">
</p>

<h1 align="center">RustExplorer</h1>

<p align="center">
  <strong>Tus archivos, a velocidad nativa.</strong><br>
  Un explorador de archivos de escritorio para Windows, escrito en Rust con GPUI.<br>
  Rápido, ligero y con las herramientas que el Explorador de Windows no trae.
</p>

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer/releases/latest"><img alt="Última release" src="https://img.shields.io/github/v/release/marcozsh/rustexplorer?label=release&color=e63946"></a>
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-0078D4">
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-orange">
  <img alt="GPUI 0.2" src="https://img.shields.io/badge/UI-GPUI%200.2-blue">
  <img alt="Licencia MIT" src="https://img.shields.io/badge/license-MIT-green">
</p>

<p align="center">
  <a href="#descarga">Descarga</a> ·
  <a href="#capturas">Capturas</a> ·
  <a href="#características">Características</a> ·
  <a href="#comparativa">Comparativa</a> ·
  <a href="#atajos-de-teclado">Atajos</a> ·
  <a href="#compilar-desde-el-código-fuente">Compilar</a>
</p>

---

## ¿Por qué RustExplorer?

RustExplorer es una alternativa rápida y nativa al Explorador de Windows para quien quiere más control sobre sus archivos sin instalar plugins, crear cuentas ni esperar a que se abra una ventana pesada.

- **Ligero de verdad**: solo se renderizan las filas visibles, no se construye ningún índice recursivo al arrancar y las cachés están acotadas. En una prueba con un Escritorio grande se mantuvo estable en torno a **~27 MB de RAM**, frente a **~146 MB** del Explorador de Windows en la misma prueba. Las imágenes que salen de pantalla también liberan sus recursos GPU.
- **Doble panel nativo**: dos paneles independientes (`Ctrl+D`) con navegación y selección propias. Copia, mueve y arrastra archivos entre carpetas sin abrir una segunda ventana.
- **Compress integrado**: ZIP está integrado; 7Z, RAR, TAR y TAR.GZ están disponibles cuando la herramienta correspondiente está instalada. Un popup modal con barra de progreso muestra el avance y las herramientas externas se ejecutan sin abrir ventanas de consola.
- **Teléfonos y USB**: detecta teléfonos y almacenamientos MTP al conectarlos y los navega dentro de la app: vista previa, copiar, mover, renombrar, eliminar, crear carpetas y arrastrar y soltar entre PC y teléfono.
- **Quick Look con Space**: panel de vista previa redimensionable para imágenes, carátulas de video, PDF paginados, texto, detalles de carpetas y metadatos de archivos.
- **Miniaturas de video**: carga una imagen de portada para videos mediante Windows Shell y superpone el icono de la app asociada en la esquina, con marco de película estilo Explorer en la cuadrícula y la misma vista previa en Quick Look.
- **Navegación y organización**: pestañas, historial, barra de direcciones editable, búsqueda difusa con filtros `ext:`, `size:` y `type:`, búsqueda de contenido, etiquetas de color, renombrado masivo, nombres únicos al copiar, deshacer/rehacer básico y barras de desplazamiento verticales arrastrables en las listas de archivos.
- **Drag & drop completo**: dentro de la app, entre paneles, a favoritos de la barra lateral o segmentos anteriores de la ruta en la barra de direcciones, hacia y desde otras aplicaciones mediante drag & drop OLE nativo, y entre PC y teléfono.
- **Interfaz GPU nativa**: ventana sin marco sobre GPUI con fuentes e iconos de Windows 11, temas **Light / Dark / System**, vistas Details y Large icons, zoom con `Ctrl+rueda`, un efecto de ventana **Liquid Glass** opcional para **Windows** (desenfoque acrílico, color en movimiento, paneles de vidrio translúcidos, preajustes de color, colores RGB personalizados e intensidad) y una pestaña Settings para el tema, el efecto de ventana y la carpeta de inicio.
- **Portable o instalado**: ejecuta el único `.exe` sin instalar nada, o usa el instalador opcional por usuario con accesos directos, integración con el Explorador y desinstalador limpio.
- **Código abierto (MIT)**: escrito en Rust, fácil de inspeccionar, auditar y extender.

- **Seis idiomas de interfaz** — inglés, español, francés, alemán, portugués (Brasil) y ruso. Sigue el idioma de Windows por defecto y se puede cambiar en **Settings**.

## Capturas

<p align="center">
  <img src="docs/screenshots/details-preview.png" alt="RustExplorer en vista de detalles con el panel de vista previa mostrando sunrise.jpg" width="100%">
</p>
<p align="center"><sub><strong>Vista Details + Quick Look</strong>: imágenes, PDF, texto y metadatos sin abrir otra app.</sub></p>

<p align="center">
  <img src="docs/screenshots/grid-view.png" alt="RustExplorer en vista de iconos grandes con miniaturas de imágenes" width="100%">
</p>
<p align="center"><sub><strong>Large icons</strong>: explora carpetas con miniaturas y tarjetas limpias.</sub></p>

<p align="center">
  <img src="docs/screenshots/dual-pane.png" alt="RustExplorer con doble panel: fotos en la cuadrícula a la izquierda y archivos de diseño a la derecha" width="100%">
</p>
<p align="center"><sub><strong>Doble panel</strong>: dos carpetas independientes una al lado de la otra.</sub></p>

<p align="center">
  <img src="docs/screenshots/compress-menu.png" alt="Menú contextual de RustExplorer con el submenú Compress mostrando ZIP, 7Z, RAR, TAR y TAR.GZ" width="100%">
</p>
<p align="center"><sub><strong>Compress integrado</strong>: ZIP, 7Z, RAR, TAR y TAR.GZ con progreso.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-dark.png" alt="RustExplorer con el efecto Liquid Glass (solo Windows) en tema oscuro: paneles translúcidos sobre un fondo de colores fluidos" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Oscuro (solo Windows)</strong> — fondo acrílico, colores fluidos y paneles de vidrio translúcidos.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-light.png" alt="RustExplorer con el efecto Liquid Glass (solo Windows) en tema claro" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Claro (solo Windows)</strong> — el mismo efecto de vidrio configurable en tema claro.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors.png" alt="Panel de personalización de colores de Liquid Glass en tema oscuro con preajustes, ranuras de color y sliders RGB" width="100%">
</p>
<p align="center"><sub><strong>Colores de Liquid Glass</strong> — preajustes, colores RGB personalizados e intensidad aplicados al instante.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors-light.png" alt="Panel de personalización de colores de Liquid Glass en tema claro" width="100%">
</p>
<p align="center"><sub><strong>Colores de Liquid Glass — Claro</strong> — los mismos controles de personalización en tema claro.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings.png" alt="Configuración de RustExplorer mostrando la sección Efecto de ventana con las tarjetas Estándar y Liquid Glass (solo Windows) en tema oscuro" width="100%">
</p>
<p align="center"><sub><strong>Ajustes de efecto de ventana</strong> — alterna entre Estándar y Liquid Glass (solo Windows).</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings-light.png" alt="Configuración de RustExplorer mostrando la sección Efecto de ventana en tema claro" width="100%">
</p>
<p align="center"><sub><strong>Ajustes de efecto de ventana — Claro</strong> — ajustes adaptados al tema claro.</sub></p>

## Características

### Ligero por diseño
Solo se renderizan las filas visibles. RustExplorer lee las carpetas directamente del disco, vigila las carpetas visibles para detectar cambios externos, mantiene acotadas las cachés de iconos y miniaturas y libera los recursos GPU de las imágenes que salen de la pantalla. Al minimizar, el working set del proceso se recorta aún más.

### Doble panel
Abre un segundo panel con `Ctrl+D`. Cada lado tiene sus propias pestañas, historial, breadcrumb, búsqueda, orden y selección. Copia, mueve o arrastra entre paneles sin abrir otra ventana.

### Compresión y archivos
- **Compress** desde el menú contextual con ZIP, 7Z, RAR, TAR o TAR.GZ según las herramientas instaladas.
- Popup modal de progreso: porcentaje real para ZIP y 7Z, animación indeterminada para RAR/TAR/TAR.GZ.
- Las herramientas externas se ejecutan ocultas, sin ventanas de consola.
- Navega archivos `.zip` como carpetas virtuales, extrae todo o solo la selección y abre archivos desde dentro de un ZIP. Las rutas inseguras se rechazan.
- **Papelera de reciclaje** como pestaña en la barra lateral: explora los elementos eliminados de todas las unidades, restáuralos a su ubicación original, elimínalos permanentemente, vacía la papelera con confirmación y envía a la papelera los archivos eliminados en RustExplorer. Las eliminaciones grandes se ejecutan en segundo plano con un popup modal de progreso: porcentaje real al eliminar permanentemente y barra animada al mover a la papelera.
- **Comprobación de actualizaciones** — consulta GitHub Releases como máximo una vez cada 24 horas (persistido entre inicios) y manualmente desde **Settings**; la barra lateral muestra **Actualización disponible** cuando hay una versión nueva. Detecta si la copia es portátil o instalada, descarga el archivo correspondiente (`rustexplorer.exe` o `RustExplorer-Setup.exe`), ejecuta el instalador en copias instaladas o reemplaza y reinicia el ejecutable portátil.

### Teléfonos, unidades USB y shell
Las unidades conectadas aparecen automáticamente con barras de capacidad. Los teléfonos MTP aparecen como dispositivos portátiles y se pueden navegar, buscar, previsualizar y modificar dentro de RustExplorer: crear carpetas, renombrar, eliminar, copiar/cortar/pegar y arrastrar y soltar en ambos sentidos entre PC y teléfono.

### Quick Look y vista previa
Pulsa `Space` o `Ctrl+P` para mostrar u ocultar el panel de vista previa. Admite imágenes, carátulas de video (con el icono del reproductor), PDF paginados, texto, directorios, información binaria y errores; se actualiza con la selección y se puede redimensionar arrastrando su borde.

### Navegación, búsqueda y organización
- Pestañas con apertura/cierre con clic central, historial atrás/adelante/subir y una barra de direcciones con migas clicables: haz clic en cualquier segmento anterior para navegar; haz clic en el segmento actual, en el espacio vacío o pulsa `Ctrl+L`/`Alt+D` para editar la ruta completa como input.
- Búsqueda en la carpeta actual con coincidencia difusa y filtros: `ext:rs,ts`, `size:>1mb`, `size:<500kb`, `type:file`, `type:dir`.
- Búsqueda de contenido, renombrado masivo, etiquetas de color y nombres únicos `nombre - Copy.ext` al copiar en la misma carpeta.
- Orden por nombre, tipo, fecha de modificación o tamaño, ascendente o descendente; la columna y dirección elegidas se recuerdan en `settings.json`, con **fecha de modificación (descendente)** por defecto.
- Favoritos y unidades en la barra lateral: ancla carpetas desde el menú contextual, arrástralas para reordenar o anclar en los bordes, y suelta archivos sobre un favorito para moverlos o copiarlos allí.

### Integración con el Explorador
- **Open in RustExplorer** en el menú contextual de carpetas y del fondo de carpeta.
- Manejador de carpetas predeterminado opcional en el instalador; los valores previos del Registro se restauran al desinstalar.
- Drag & drop OLE nativo hacia y desde el Explorador, navegadores (incluido `<input type="file">`), editores y otras apps.
- Abre archivos con la app predeterminada del sistema o con **Open with…**; diálogo nativo de Propiedades con `Alt+Enter`.

## Comparativa

| Capacidad | RustExplorer | Explorador de Windows |
| --- | --- | --- |
| Consumo de memoria (Escritorio, medición propia) | **~27 MB estables** | ~146 MB en la misma prueba |
| Doble panel nativo | Sí (`Ctrl+D`) | No integrado (requiere dos ventanas) |
| Compresión integrada | ZIP, 7Z, RAR, TAR, TAR.GZ con progreso | Principalmente ZIP; RAR requiere WinRAR |
| Soporte de teléfonos MTP | Navegación, escritura y drag & drop dentro de la app | Integración básica del sistema |
| Etiquetas de color visuales | Sí, persistentes | No nativo para archivos |
| Renombrado masivo y búsqueda de contenido | Integrados | Requiere extensión o PowerShell |
| Vista previa con Space + PDF paginado | Integrada | Panel de vista previa más limitado |
| ZIP explorable con extracción selectiva | Sí | Sí |
| Interfaz GPU y temas | Sí (Light / Dark / System) | Sí (según versión) |
| Código abierto y extensible | MIT | Propietario |

## Descarga

RustExplorer funciona en **Windows 11 (x64)**. Sin cuentas, sin telemetría y sin servicios en segundo plano.

### Instalador (recomendado)

[**Descargar RustExplorer-Setup.exe**](https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe) · ~5.0 MB

- Instalación por usuario en `%LOCALAPPDATA%\Programs\RustExplorer` — no requiere administrador.
- Acceso directo en el menú Inicio y acceso directo opcional en el escritorio.
- Menú contextual opcional **Open in RustExplorer** para carpetas.
- Manejador de carpetas predeterminado opcional; al desinstalar se restauran los valores previos del Registro.
- Desinstalador limpio que conserva tus datos en `%LOCALAPPDATA%\RustExplorer`.
- Volver a ejecutar el instalador actualiza la app conservando tus ajustes.

### Portable

[**Descargar rustexplorer.exe**](https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe) · ~10.7 MB

- Un solo ejecutable: descárgalo y ejecútalo.
- Sin instalación, permisos de administrador ni cambios en el Registro.
- Ideal para memorias USB, pruebas o tener una copia junto a la versión instalada.

Ambas builds enlazan el runtime de Visual C++ estáticamente, así que funcionan en un Windows 11 limpio sin instalar el Visual C++ Redistributable.

### O directo desde PowerShell

Portable:

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe -OutFile rustexplorer.exe
```

Instalador:

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe -OutFile RustExplorer-Setup.exe
```

Los checksums SHA-256 se publican como `SHA256SUMS.txt` en la página de [Releases](https://github.com/marcozsh/rustexplorer/releases).

> [!WARNING]
> **Aviso de Windows SmartScreen / antivirus:** por ahora RustExplorer se distribuye sin un certificado comercial de firma de código Authenticode. Windows SmartScreen o algunos motores antivirus pueden mostrar una advertencia o marcar un falso positivo. RustExplorer es código abierto (MIT) — puedes inspeccionarlo y compilarlo tú mismo — y puedes verificar las descargas con el `SHA256SUMS.txt` publicado en la release. Si Windows muestra *"Windows protegió tu PC"*, elige **Más información → Ejecutar de todas formas**. Si tu antivirus bloquea el archivo, añade una excepción solo después de comprobar el checksum y el origen.

## Uso

Ejecuta la app normalmente o pasa una carpeta, archivo o `.zip` como primer argumento:

```powershell
rustexplorer.exe "C:\ruta\a\carpeta"
rustexplorer.exe "C:\ruta\a\archivo.zip"
rustexplorer.exe "C:\ruta\a\archivo.txt"   # abre la carpeta contenedora
```

- Sin argumentos, RustExplorer abre la carpeta de inicio configurada (si existe) o el directorio actual.
- La pestaña **Settings** (al final de la barra lateral) permite elegir entre temas Light, Dark y System y configurar la carpeta de inicio.
- Los ajustes se guardan en `%LOCALAPPDATA%\RustExplorer\settings.json`.

### Datos y persistencia

RustExplorer guarda sus datos en `%LOCALAPPDATA%\RustExplorer` (independiente del directorio de trabajo y de dónde esté el `.exe`):

- `settings.json` — modo de vista, tema y carpeta de inicio.
- `pinned.json` — favoritos de la barra lateral y entradas de unidades.
- `tags.json` — etiquetas de color persistentes.
- `thumbnails\` — caché en disco de miniaturas.
- Los archivos de caché de índice antiguos (`index.cache`, `index.root`) ya no se crean y se eliminan automáticamente. Los archivos antiguos en el CWD (`.rustexplorer_*.json`, `.finder_*.json`) se migran cuando hace falta.

## Atajos de teclado

| Atajo | Acción |
| --- | --- |
| **Navegación** | |
| `Ctrl+L` / `Alt+D` | Editar la barra de direcciones (selecciona toda la ruta); hacer clic en migas anteriores navega |
| Clic / arrastrar en la barra de direcciones | Colocar el cursor / seleccionar un rango |
| `Shift+clic`, `Shift+flechas`, `Shift+Home/End` | Ampliar selección |
| `Ctrl+←` / `Ctrl+→` | Saltar por palabras en campos de texto |
| `Alt+←` / `Alt+→` | Atrás / adelante |
| `Alt+↑` / `Backspace` | Ir a la carpeta padre |
| `Enter` | Abrir carpeta o archivo seleccionado |
| Doble clic | Abrir carpeta / archivo con la app predeterminada |
| Clic central en carpeta o favorito | Abrir en una pestaña nueva |
| Clic central en pestaña | Cerrar esa pestaña |
| **Pestañas y paneles** | |
| `Ctrl+T` / `Ctrl+W` | Nueva pestaña / cerrar pestaña |
| `Ctrl+D` | Activar/desactivar panel dual |
| `Ctrl+1` / `Ctrl+2` | Vista Details / vista Large icons |
| `Ctrl+P` | Mostrar u ocultar el panel de vista previa |
| `Space` | Vista previa Quick Look |
| `Ctrl + rueda del mouse` | Zoom de iconos y miniaturas; alterna la vista en los límites |
| **Portapapeles y edición** | |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copiar / cortar / pegar archivos o texto en campos |
| `Ctrl+A` | Seleccionar todos los archivos del panel activo / todo el texto de un campo |
| `F2` | Renombrar el elemento seleccionado |
| `Delete` | Eliminar los elementos seleccionados |
| `Shift+clic` | Agregar/quitar un elemento de la selección |
| `Ctrl+Z` / `Ctrl+Y` | Deshacer / rehacer (básico) |
| `Escape` | Limpiar búsqueda, cerrar menú/diálogo o cancelar arrastre |
| **Campos de texto** | |
| Escribir para buscar | Enfocar el buscador y filtrar la carpeta actual |
| `Home` / `End` / flechas | Mover el cursor; `Shift` amplía la selección |
| `Ctrl+Backspace` / `Ctrl+Delete` | Borrar la palabra anterior / siguiente |
| `Ctrl+A/C/X/V` | Seleccionar todo / copiar / cortar / pegar en el campo activo |

## Compilar desde el código fuente

Requisitos:

- Rust estable (probado con Rust 1.91.1).
- Windows 11 y MSVC Build Tools / Windows SDK.

```powershell
# Ejecutar en modo debug
cargo run

# Compilar y ejecutar optimizado
cargo run --release

# Compilar el binario release
cargo build --release -p rustexplorer

# Ejecutar tests
cargo test --workspace
```

El binario release se genera en `target\release\rustexplorer.exe`. El archivo `.cargo/config.toml` del repositorio activa `+crt-static` para `x86_64-pc-windows-msvc`, así que los builds release no requieren `VCRUNTIME140.dll`.

### Compilar el instalador

El instalador opcional se construye con **Inno Setup 6** usando `installer/RustExplorer.iss` y `installer/build-installer.ps1`.

```powershell
# Compilar release + instalador -> target\installer\RustExplorer-Setup.exe y SHA256SUMS.txt
.\installer\build-installer.ps1

# Empaquetar un binario release ya compilado
.\installer\build-installer.ps1 -SkipBuild -Version 1.7.0

# Firmar el ejecutable y el instalador (opcional)
.\installer\build-installer.ps1 -CertificatePath .\cert.pfx -CertificatePassword "***"
```

Se puede pasar `-SignTool` explícitamente; si no, `signtool.exe` se busca en PATH o en el Windows SDK. El script también acepta las variables de entorno `RUSTEXPLORER_SIGNTOOL`, `RUSTEXPLORER_CERT_PATH` y `RUSTEXPLORER_CERT_PASSWORD`.

El workflow de GitHub Actions `.github/workflows/build-installer.yml` compila el portable y el instalador en `workflow_dispatch` (con input opcional `release_tag` para adjuntar los assets a una release existente) y en `release: published`. Descarga Inno Setup 6.7.3 directamente de GitHub y verifica su SHA-256; después adjunta `RustExplorer-Setup.exe`, `SHA256SUMS.txt` y `rustexplorer.exe` a la release. Secretos opcionales de firma: `SIGNING_PFX_BASE64` y `SIGNING_PFX_PASSWORD`.

## Estructura del proyecto

```text
RustExplorer/
├── crates/
│   ├── app/       # App de escritorio GPUI (binario rustexplorer.exe)
│   ├── core/      # Operaciones de archivos, búsqueda, preview, tags, undo
│   └── common/    # Tipos compartidos FileEntry y EntryKind
├── docs/
│   └── screenshots/
├── installer/     # Script de Inno Setup y build/firma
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

- La interfaz es una única vista GPUI (`FinderView`) dividida en renderers en `app/ui/` y lógica en `app/actions/`.
- Los listados se leen directamente del disco; un watcher ligero actualiza las carpetas visibles cuando hay cambios externos.
- Las operaciones de archivos, previews, renderizado de PDF, miniaturas, compresión, eliminación (incluidos movimientos a la papelera y borrados permanentes) y detección de dispositivos se ejecutan fuera del hilo de UI cuando hace falta.

## Limitaciones conocidas

- El panel derecho del doble panel solo admite carpetas del sistema de archivos local (no ubicaciones ZIP ni MTP/shell).
- La búsqueda filtra la carpeta actual; la interfaz no usa el antiguo `FileIndex` global.
- Deshacer/rehacer es básico (eliminar/renombrar archivos), no un historial completo de transacciones.
- El drag-out nativo funciona con apps externas, pero el fantasma de arrastre personalizado no se muestra en todos los destinos externos.
- Las carpetas MTP/shell dependen de un refresco manual para cambios hechos fuera de la app; copiar carpetas entre dos ubicaciones MTP usa caché+subida para archivos y no está soportado para carpetas.

## Licencia

MIT © RustExplorer contributors.

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer">GitHub</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/releases">Releases</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/issues">Issues</a> ·
  <a href="https://github.com/marcozsh/rustexplorer#readme">Documentación</a>
</p>
