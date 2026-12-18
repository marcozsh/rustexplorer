# RustExplorer

<p align="center">
  <img src="crates/app/assets/app_icon.png" alt="RustExplorer icon" width="160" />
</p>

Explorador de archivos de escritorio escrito en Rust con interfaz GPU usando [GPUI](https://github.com/zed-industries/zed) (el framework de UI de Zed).

![Rust](https://img.shields.io/badge/Rust-2021-orange)
![GPUI](https://img.shields.io/badge/UI-GPUI%200.2-blue)

## Capturas

<p align="center">
  <img src="docs/screenshots/details-preview.png" alt="RustExplorer en vista de detalles con el panel de vista previa abierto" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/grid-view.png" alt="RustExplorer en vista de cuadrícula con miniaturas de imágenes" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/dual-pane.png" alt="RustExplorer con el doble panel activo: fotos en cuadrícula a la izquierda y carpeta de diseño a la derecha" width="100%">
</p>

<p align="center">
  <img src="docs/screenshots/compress-menu.png" alt="Menú contextual de RustExplorer con el submenú Compress y los formatos disponibles" width="100%">
</p>

## ¿Por qué RustExplorer?

### Características destacadas

- **Ligero y rápido de verdad**: solo renderiza las filas visibles, no construye un índice recursivo de todo el árbol al arrancar y libera las texturas/recursos de imágenes que ya no se ven. En nuestras mediciones con un Escritorio grande (~814.000 entradas), RustExplorer se mantuvo alrededor de **80 MB** de memoria de trabajo frente a unos **167 MB** del Explorador de Windows en la misma pantalla; al minimizar recorta aún más el working set.
- **Doble panel integrado**: dos paneles independientes (`Ctrl+D`) para copiar, mover y arrastrar archivos de una carpeta a otra sin abrir dos ventanas.
- **Compresión sin salir de la app**: menú **Compress** con submenú que detecta qué herramientas hay instaladas y ofrece **ZIP** (integrado), **7Z** (7-Zip), **RAR** (WinRAR) y **TAR / TAR.GZ** (tar de Windows). Muestra un popup modal con barra de progreso (porcentaje real en ZIP/7Z) y ejecuta las herramientas externas sin abrir ventanas de consola.
- **Teléfonos MTP integrados**: detecta teléfonos y almacenamientos USB al conectarlos y permite navegarlos dentro de la app, abrir y previsualizar archivos, crear carpetas, renombrar, eliminar, copiar/cortar/pegar y arrastrar y soltar entre PC y teléfono.
- **Vista previa Quick Look (`Space`)**: imágenes, PDF con paginación, texto y metadatos de carpetas/binarios sin abrir otra aplicación; panel redimensionable.
- **Productividad**: pestañas, historial atrás/adelante/subir, barra de direcciones editable (clic para escribir o copiar la ruta; `Ctrl+L` / `Alt+D`), búsqueda difusa con filtros (`ext:`, `size:`, `type:`), búsqueda de contenido, orden persistente, renombrado masivo, etiquetas de color persistentes, copias con nombres únicos y deshacer/rehacer básico.
- **ZIP como carpeta virtual**: entra en archivos `.zip` como si fueran carpetas, navega subcarpetas y extrae todo o solo una selección, con protección contra rutas inseguras.
- **Drag & drop completo**: dentro de la app, entre paneles, hacia favoritos de la barra lateral, hacia/desde el Explorador y otros programas (OLE nativo), y entre PC y teléfono.
- **Interfaz GPU moderna y coherente**: temas **oscuro** y **claro** (o **System** para seguir el tema de Windows), fuentes e iconos de Windows 11, lista y cuadrícula virtualizadas.
- **Código abierto (MIT)** en Rust + GPUI: ligero, auditable y fácil de extender.

### RustExplorer vs. Explorador de Windows

| Capacidad | RustExplorer | Explorador de Windows |
| --- | --- | --- |
| Consumo de memoria (Escritorio grande, medición propia) | ~80 MB estables | ~167 MB en la misma prueba |
| Doble panel nativo | Sí (`Ctrl+D`) | No integrado (requiere dos ventanas) |
| Compresión integrada con detección de herramientas | ZIP, 7Z, RAR, TAR, TAR.GZ + progreso | Principalmente ZIP y formatos según versión; RAR requiere WinRAR |
| Teléfono MTP | Navegación, escritura y drag & drop dentro de la app | Integración básica del sistema |
| Etiquetas de color visuales | Sí, persistentes | No nativo para archivos |
| Renombrado masivo y búsqueda de contenido | Integrados | Requiere extensión o PowerShell |
| Vista previa con `Space` + PDF paginado | Integrada | Panel de vista previa más limitado / PDF sin paginación integrada |
| Zip explorable con extracción selectiva | Sí | Sí |
| Interfaz GPU y temas oscuro/claro/sistema | Sí | Sí (tema oscuro/claro, según versión) |
| Código abierto y extensible | MIT | Propietario |

> El Explorador de Windows sigue teniendo ventajas en integración profunda con el sistema (búsqueda indexada global, cuentas de nube, accesos de red, compartición y configuración de Windows). RustExplorer está enfocado en **navegación diaria rápida, control y ligereza**, no en reemplazar todos los servicios del sistema.

## Características

- **Interfaz rápida y virtualizada** con listas virtualizadas (`uniform_list`): solo se renderizan las filas visibles.
- **Barra superior estilo Windows Explorer**:
  - Ventana sin barra de título nativa: la fila de pestañas actúa como barra de título personalizada, con zona arrastrable (doble clic para maximizar/restaurar; al soltar en el borde superior se maximiza y en los bordes izquierdo/derecho se acopla a media pantalla) y botones minimizar, maximizar/restaurar y cerrar integrados a la derecha.
  - Fila de pestañas con icono de carpeta, cierre individual y botón `+` para nueva pestaña.
  - Fila de navegación con atrás, adelante, subir y actualizar, barra de dirección editable y buscador con lupa. Al hacer clic en cualquier parte de la barra (o con `Ctrl+L` / `Alt+D`) el breadcrumb se convierte en un campo de texto con la ruta completa seleccionada en rojo; un clic posterior dentro del texto coloca el cursor (que parpadea) y arrastrar con el mouse selecciona solo un tramo. Las teclas `←`/`→`/`Home`/`End` mueven el cursor (con `Shift` amplían la selección; `Ctrl+←`/`Ctrl+→` saltan por palabras), `Backspace`/`Delete` borran la selección o un carácter, `Ctrl+A` selecciona todo, `Ctrl+C` copia la selección o la ruta completa, `Ctrl+X` corta y `Ctrl+V` pega reemplazando la selección. `Enter` navega (acepta rutas relativas, variables `%USERPROFILE%`, `C:` como raíz, comillas y rutas a archivos, que abre o revela en su carpeta); `Escape` o el botón `✕` cancela. Si la ruta no existe se muestra el aviso en la barra de estado sin cerrar la edición. En rutas largas el texto se desplaza horizontalmente alrededor del cursor con `…`.
  - Barra de comandos con **New** (Folder/File), Cut, Copy, Paste, Rename, Delete, **Sort** (menú desplegable con criterio: **Name**, **Type**, **Modified date**, **Size**, y dirección **Ascending**/**Descending**), **View** (Details/Large icons), seleccionar todo y, a la derecha, deshacer/rehacer, vista previa y panel dual; los botones no disponibles se muestran deshabilitados. El orden elegido se mantiene al navegar entre carpetas.
  - Usa las fuentes e iconos de Windows 11 (`Segoe Fluent Icons` y `Segoe UI Variable`).
- **Vistas de archivos**:
  - Vista de detalles (columnas: nombre, tamaño, modificado, tipo)
  - Vista en cuadrícula con tarjetas: los nombres se ajustan en hasta 3 líneas (sin cortar el título en una sola línea) y las tarjetas tienen espacio reservado para el nombre completo y la etiqueta de color
  - La vista elegida (**Details** o **Large icons**) se guarda automáticamente y se recuerda al volver a abrir la app (`%LOCALAPPDATA%\RustExplorer\settings.json`), incluso si se cambia con `Ctrl+1`/`Ctrl+2`, el menú **View** o `Ctrl+rueda`.
- **Miniaturas de imágenes** en todas las vistas:
  - Generación en segundo plano con un pool fijo de 2 workers.
  - Solo se generan miniaturas de los elementos visibles.
  - Caché en disco en `%LOCALAPPDATA%\RustExplorer\thumbnails` (PNG 128px).
  - Caché en memoria **LRU acotada** (máximo 192 miniaturas decodificadas): las entradas más viejas se descartan y se recargan desde la caché en disco cuando vuelven a ser visibles.
  - La caché en memoria se vacía al cambiar de carpeta o de búsqueda y se cancelan los trabajos pendientes.
- **Iconos de archivos**:
  - En Windows usa los iconos del shell (`SHGetFileInfoW`) para tipos comunes (`.zip`, `.rar`, imágenes, PDF, etc.).
  - Archivos con icono propio incrustado (`.exe`, `.lnk`, `.msi`, etc.) usan su propio icono.
  - Fallback con iconos por categoría si el icono del sistema no está disponible.
- **Memoria acotada**: la caché de iconos del shell está limitada a 512 entradas y la caché de miniaturas a 192; las imágenes evictadas/liberadas se retiran también de la caché de assets y del atlas GPU de GPUI, la imagen grande de la vista previa se libera al cerrarla o al cambiar la selección; las listas virtualizadas solo conservan lo visible. Las miniaturas/vistas previas de fotos JPEG/BMP se decodifican escaladas mediante el proveedor de miniaturas de Windows (sin decodificar la imagen completa en el proceso), se usa el allocator mimalloc y al minimizar la ventana se recorta el working set del proceso.
- **Navegación**:
  - Acepta una ruta como argumento de línea de comandos: `rustexplorer.exe "C:\carpeta"` abre esa carpeta como pestaña inicial, `rustexplorer.exe "C:\archivo.zip"` lo abre como carpeta virtual y, si se pasa otro archivo, abre su carpeta contenedora. Sirve para registrar RustExplorer como manejador de carpetas en Windows (`"%1"`).
  - Pestañas múltiples.
  - Panel dual (dual pane) con navegación independiente: atrás, adelante, subir y breadcrumb propio; doble clic para entrar a carpetas o abrir archivos.
  - Breadcrumb clickeable.
  - Historial atrás/adelante.
  - Barra lateral de favoritos y unidades. Las carpetas se pueden anclar desde el menú contextual (**Pin to sidebar**, se inserta al inicio) o arrastrándolas desde la lista/cuadrícula hasta la posición deseada en la barra lateral.
  - Las carpetas ancladas se guardan en `%LOCALAPPDATA%\RustExplorer\pinned.json` (persisten entre sesiones), se pueden **quitar** con la `✕` de cada elemento o con **Remove from sidebar** en el menú contextual, y se pueden **reposicionar** arrastrándolas dentro de la barra lateral (se muestra una línea de inserción).
  - Al final de la barra lateral hay un botón **Settings** que abre una pestaña de configuración (con su propio icono de engranaje en la barra de pestañas). Allí se puede elegir el **tema** (**Light**, **Dark** o **System**: al iniciar detecta el tema de Windows y, en modo System, lo sigue si cambia mientras la app está abierta) y la **carpeta de inicio** (la que se abre al iniciar sin argumento de ruta; se puede escribir/pegar una ruta, usar la carpeta Home o restaurar el valor por defecto). Los cambios se guardan automáticamente en `settings.json`.
  - **Campos de texto estándar**: la barra de direcciones editable, el buscador, el campo de carpeta de inicio en Settings y los diálogos (renombrar, crear, bulk rename y búsqueda de contenido) usan el mismo componente de entrada: cursor parpadeante, selección visible con el mouse (clic y arrastre), flechas/`Home`/`End` (con `Shift` para seleccionar), `Ctrl+A/C/X/V` y `Backspace`/`Delete`.
  - Las **unidades de disco** de la barra lateral muestran la etiqueta de la unidad, una barra de uso y el espacio libre/total (formato `187 GB free of 931 GB`, como el Explorador de Windows).
  - Las **unidades y dispositivos conectados** se detectan automáticamente al enchufar/desenchufar un USB o un teléfono (igual que el Explorador de Windows): las unidades nuevas aparecen como tiles con su barra de uso y desaparecen al desconectarlas; los teléfonos/dispositivos MTP sin letra de unidad se muestran con icono de teléfono en la barra lateral y se navegan **dentro de RustExplorer** (como una ubicación virtual: dispositivo → almacenamiento → carpetas/archivos, con breadcrumb, atrás/adelante/subir, pestañas, búsqueda/orden, vista previa y apertura de archivos mediante una copia temporal en caché). En el teléfono se pueden **crear carpetas, renombrar, eliminar, copiar/cortar/pegar y arrastrar y soltar** archivos y carpetas tanto dentro del dispositivo como entre el PC y el teléfono (arrastrando hacia/desde una carpeta o el panel, o usando la barra lateral; por defecto copia entre PC y teléfono y mueve dentro del mismo dispositivo/volumen, con Ctrl para copiar y Shift para mover).
- **Búsqueda en la carpeta actual**:
  - Filtra el listado del directorio abierto (sin consultar otros discos ni índices globales).
  - Búsqueda difusa por nombre con `nucleo-matcher`.
  - Filtros: `ext:rs,ts`, `size:>1mb`, `size:<500kb`, `type:file`, `type:dir`.
  - Cursor parpadeante, selección con el mouse y edición con flechas, `Home`, `End`, `Shift`, `Ctrl+A/C/X/V`, `Backspace` y `Delete`.
  - La barra pierde foco al hacer clic en un archivo o en el área de trabajo, para que `Space` (vista previa) y `Enter` funcionen aunque haya un filtro de búsqueda activo.
- **Selección múltiple**:
  - Clic normal selecciona un solo elemento.
  - `Ctrl + clic` agrega/quita elementos de la selección.
  - Arrastrar el mouse desde un espacio vacío dibuja un **recuadro de selección** y selecciona los elementos dentro de él; con `Ctrl` mantiene la selección anterior.
  - Un clic simple en un espacio vacío deselecciona todo.
  - Botón de seleccionar todo en la barra de comandos o `Ctrl+A` selecciona todo en el panel activo.
  - Las acciones de copiar, cortar, pegar, eliminar y bulk rename actúan sobre toda la selección.
- **Operaciones de archivos**:
  - La interfaz se actualiza sola: crear, eliminar, renombrar, pegar o mover se reflejan de inmediato en la lista (se relee la carpeta visible desde disco) y el watcher en segundo plano vigila las carpetas visibles (panel izquierdo y panel derecho si está activo, actualizándose al navegar) con un respaldo por sondeo de fechas de carpeta, refrescando automáticamente la vista ante cambios hechos por otras aplicaciones (con un pequeño debounce) y conservando la posición de scroll de la lista. Al crear una carpeta o archivo, el nuevo elemento se selecciona y se desplaza a la vista si hace falta, sin saltar al principio de la lista.
  - Copiar, cortar y pegar con `Ctrl+C`, `Ctrl+X`, `Ctrl+V` o desde el menú contextual.
  - Si se pega en la misma carpeta, crea `archivo - Copy.ext`, `archivo - Copy (2).ext`, etc.
  - Operaciones de copia/movimiento en segundo plano con refresco automático.
  - Eliminar, renombrar, crear carpeta/archivo.
  - Renombrado masivo (bulk rename).
  - Deshacer / rehacer básico.
- **Abrir archivos**:
  - Doble clic o `Enter` abre archivos con la aplicación predeterminada del sistema.
  - Las carpetas se abren dentro de RustExplorer.
  - Los archivos `.zip` se abren dentro de RustExplorer como carpetas virtuales: se puede navegar por sus subcarpetas, usar `..`, atrás/adelante y breadcrumb.
  - **Extract here** en el menú contextual extrae un `.zip` dentro de una carpeta con el mismo nombre del archivo (sin la extensión) en su carpeta actual; si estás dentro de un ZIP, extrae la entrada/subcarpeta seleccionada dentro de esa misma carpeta. Al terminar, navega a la carpeta destino y filtra automáticamente por el nombre de la carpeta extraída para mostrarla de inmediato. Incluye protección contra rutas inseguras.
  - Otros formatos comprimidos (`.rar`, `.7z`, `.tar`, `.gz`, `.bz2`, `.xz`, etc.) muestran **Extract with…**: se abre el programa extractor instalado (WinRAR o 7-Zip) para extraer en una carpeta con el mismo nombre del archivo, o la aplicación asociada por Windows si no se encuentra ninguno.
  - El lanzamiento se hace en un hilo de fondo para evitar reentrancia con el message loop de Windows/GPUI.
- **Menú contextual**:
  - Se posiciona dentro de los límites de la ventana y solo se abre haciendo clic derecho dentro del área principal de listados (el espacio de archivos); no aparece en la barra superior, barra de estado, panel de vista previa ni en la sidebar vacía.
  - Acciones: Open, Open with…, Open in new tab, Compress (submenú con los formatos disponibles en el sistema), Extract here, Copy, Cut, Paste, Delete, Rename, New folder, New file, Bulk rename, Search content, etiquetas de color, Copy path, Properties.
  - **Compress**: al pasar el mouse o hacer clic se abre un submenú con los formatos validados en el sistema: **ZIP** siempre (integrado), **7Z** si 7-Zip (`7z.exe`/`7za.exe`) está instalado, **RAR** si WinRAR (`Rar.exe`) está instalado, y **TAR** / **TAR.GZ** si existe `tar.exe` de Windows. Comprime la selección (uno o varios archivos/carpetas) en la carpeta actual con nombre único (`nombre.zip`, `nombre (2).zip`, ...) y muestra un **popup modal con barra de progreso** (porcentaje para ZIP y 7Z; barra animada indeterminada para RAR/TAR/TAR.GZ), sin abrir ventanas de consola para las herramientas externas. Al terminar actualiza la lista y selecciona el archivo creado. No se muestra en dispositivos MTP ni dentro de ZIP.
  - **Open with…** abre el diálogo nativo de Windows para elegir la aplicación con la que abrir el archivo.
  - **Properties** (o `Alt+Enter` con un archivo/carpeta seleccionado) abre el diálogo nativo de Propiedades de Windows del objeto seleccionado. También aparece al hacer clic derecho en un área vacía y abre las propiedades de la carpeta actual.
  - **Open terminal here**: aparece solo al hacer clic derecho sobre una **carpeta** (abre esa carpeta) o en un **área vacía** (abre la carpeta actual); no se muestra al hacer clic derecho sobre archivos. Dentro de un ZIP solo aparece en área vacía y usa la carpeta que contiene el ZIP. Detecta automáticamente las terminales instaladas: Command Prompt (cmd), Windows PowerShell, PowerShell (pwsh), Windows Terminal (wt), Alacritty, WezTerm y Git Bash, y muestra solo las disponibles.
  - **Menú contextual de la sidebar**: al hacer clic derecho sobre un favorito de la barra lateral se abre un menú propio con **Open in new tab**, **Open in new window**, **Copy as path**, **Unpin from Quick access** y **Properties**. Clic derecho en un espacio vacío dentro del listado deselecciona todo y abre el menú normal de esa carpeta.
- **Etiquetas de color** para archivos, persistidas en `%LOCALAPPDATA%\RustExplorer\tags.json`.
- **Vista previa (Quick Look)** con `Space`, `Ctrl+P` o haciendo clic en un archivo con el panel abierto:
  - Imágenes con vista previa real escalada (generada en segundo plano).
  - **Visor de PDF** integrado (usando `Windows.Data.Pdf`): renderiza la página y permite navegar entre páginas con botones Anterior/Siguiente.
  - Texto con tipografía más grande, mayor interlineado y alto contraste.
  - Información de carpetas, archivos binarios y errores.
  - El panel se actualiza automáticamente al cambiar la selección.
  - **Panel redimensionable**: arrastra el borde izquierdo del panel de vista previa con el mouse para cambiar su ancho.
- **Temas oscuro y claro** (configurables en **Settings**, con opción **System** para detectar/seguir el tema de Windows).

- **Arrastrar y soltar (drag & drop)**:
  - **Dentro de la app**: arrastra uno o varios elementos (si el elemento bajo el cursor no estaba seleccionado, se selecciona solo) a una carpeta de la lista o de la cuadrícula, al área vacía de un panel (mueve a la carpeta actual de ese panel), a la fila `..` (carpeta padre) o a un favorito/unidad de la barra lateral. Al arrastrar un único directorio sobre la barra lateral, soltarlo en el centro de una fila de favorito o unidad lo mueve/copia dentro de esa carpeta, mientras que soltarlo en los bordes superior/inferior de una fila (o en la cabecera/zonas vacías) lo ancla como favorito en la posición más cercana indicada por la línea de inserción; los archivos o selecciones múltiples soltados sobre un favorito/unidad se mueven o copian dentro de ella.
  - **Reglas de copia/movimiento**: por defecto mueve dentro del mismo volumen y copia entre volúmenes distintos (como el Explorador de Windows); `Ctrl` fuerza copia y `Shift` fuerza movimiento. Al copiar en la misma carpeta se generan nombres únicos (`archivo - Copy.ext`).
  - **Feedback visual**: etiqueta flotante con el nombre o la cantidad de elementos y la acción (`Move`/`Copy`/`Pin to sidebar`), resaltado del destino (fila, tarjeta o panel) y desplazamiento automático al acercarse a los bordes superior/inferior de la lista. `Esc` cancela el arrastre.
  - **Hacia otras aplicaciones**: al salir el cursor de la ventana se inicia un arrastre OLE nativo (`CF_HDROP` con `DoDragDrop` en el hilo de UI): se pueden soltar archivos en el Explorador de Windows, editores y en un `<input type="file">` del navegador. Si se cambia de ventana con `Alt+Tab` mientras se mantiene el botón apretado, el arrastre se transfiere a OLE y sigue activo bajo el cursor aunque RustExplorer pierda el foco (el destino recibe el archivo al soltar). `Esc` o soltar fuera de un destino válido cancela.
  - **Desde otras aplicaciones**: arrastrar archivos desde el Explorador u otra app a una carpeta, favorito o área vacía de un panel los mueve/copia según las mismas reglas; soltar un único directorio en la barra lateral lo ancla. Dentro de un ZIP no se permite arrastrar hacia fuera ni recibir soltados.

## Requisitos

- Rust estable (edición 2021). El proyecto fue probado con Rust 1.91.1.
- Windows 11 (los iconos de shell son específicos de Windows; en otros sistemas se usa el fallback de iconos).
- Dependencias nativas de GPUI para compilar en Windows (Visual Studio Build Tools / Windows SDK).

## Uso

```bash
# Ejecutar en modo debug
cargo run

# Compilar y ejecutar en modo release (optimizado)
cargo run --release

# Solo compilar
cargo build --release
```

> **Datos y persistencia:** los datos de la app viven en `%LOCALAPPDATA%\RustExplorer` (independiente del directorio de trabajo y de dónde esté el `.exe`): `pinned.json` (favoritos anclados), `tags.json` (etiquetas de color), `settings.json` (preferencias de interfaz: vista Details/Large icons, tema Light/Dark/System y carpeta de inicio) y `thumbnails\` (miniaturas). Las versiones anteriores guardaban además `index.cache` + `index.root`; se eliminan automáticamente al iniciar la versión actual (ya no se construye un índice recursivo del árbol de carpetas). La primera vez que se ejecute esta versión desde una carpeta que todavía tenga los archivos viejos en el CWD (`.rustexplorer_pinned.json`, `.rustexplorer_tags.json` o los `.finder_*.json`), se migran automáticamente a `%LOCALAPPDATA%\RustExplorer`.
>
> **Carpeta inicial:** sin argumentos se usa el directorio de trabajo (`current_dir`); también se puede pasar una carpeta o un `.zip` como primer argumento (`rustexplorer.exe "C:\carpeta"`).

## Instalador (opcional)

Además del `.exe` portable, el repositorio incluye un instalador clásico hecho con **Inno Setup 6** (`installer/RustExplorer.iss`). El instalador:

- Instala por usuario en `%LOCALAPPDATA%\Programs\RustExplorer` (no requiere administrador).
- Crea el acceso directo en el menú Inicio y, opcionalmente, en el escritorio.
- Ofrece la tarea opcional **Open in RustExplorer** en el menú contextual de carpetas y del fondo de una carpeta.
- Ofrece la tarea opcional **Use RustExplorer as the default folder handler**; antes de cambiar el Registro guarda una copia de los valores `HKCU` existentes y los restaura al desinstalar.
- Incluye desinstalador limpio. Los datos de usuario de `%LOCALAPPDATA%\RustExplorer` se conservan al desinstalar.
- Sirve como actualización sencilla: volver a ejecutar el instalador reemplaza la app conservando la configuración. El instalador portable y el instalado pueden convivir si se instalan en carpetas distintas.

El release se compila con el CRT de Visual C++ enlazado estáticamente (`.cargo/config.toml`: `-C target-feature=+crt-static`), por lo que `rustexplorer.exe` no depende de `VCRUNTIME140.dll` ni requiere instalar el Visual C++ Redistributable en una instalación limpia de Windows 11.

### Compilar el instalador

Requisitos: Inno Setup 6 (`ISCC.exe`) instalado y, si se va a firmar, `signtool.exe` del Windows SDK.

```powershell
# Compila release y genera target\installer\RustExplorer-Setup.exe + SHA256SUMS.txt
.\installer\build-installer.ps1

# Solo empaquetar un release ya compilado
.\installer\build-installer.ps1 -SkipBuild -Version 0.1.0

# Empaquetar y firmar (o usar las variables RUSTEXPLORER_CERT_PATH / RUSTEXPLORER_CERT_PASSWORD / RUSTEXPLORER_SIGNTOOL)
.\installer\build-installer.ps1 -CertificatePath .\cert.pfx -CertificatePassword "***"
```

El instalador se genera en `target\installer\RustExplorer-Setup.exe` y el archivo con los hashes SHA-256 en `target\installer\SHA256SUMS.txt`. Si no se pasa `-CertificatePath`, el instalador se genera sin firmar (SmartScreen puede mostrar aviso).

### Automatización y releases

El workflow `.github/workflows/build-installer.yml` se puede ejecutar manualmente (`workflow_dispatch`, con input opcional `release_tag` para adjuntar a una release existente, p. ej. `release-7`) y también se dispara al publicar una release en GitHub (`release: published`). Instala Inno Setup 6.7.3 directamente desde GitHub verificando su SHA-256, compila el portable y el instalador, sube los artefactos y adjunta `RustExplorer-Setup.exe`, `SHA256SUMS.txt` y `rustexplorer.exe` a la release. Para firmar en CI, configurar los secretos `SIGNING_PFX_BASE64` (PFX en base64) y `SIGNING_PFX_PASSWORD`.

La web enlaza el instalador con el asset estable `https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe`.

## Atajos de teclado

| Atajo | Acción |
|---|---|
| **Navegación** | |
| `Ctrl+L` / `Alt+D` | Editar la ruta en la barra de direcciones; el primer clic selecciona todo |
| Clic en la barra / arrastrar en el texto | Colocar el cursor / seleccionar un tramo de la ruta |
| `Shift+←` `Shift+→` `Shift+Home` `Shift+End` / `Ctrl+←` `Ctrl+→` | Ampliar selección / saltar por palabras en la barra de direcciones |
| `Ctrl+A` / `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Seleccionar todo / copiar / cortar / pegar en la barra de direcciones |
| `Enter` / `Escape` | Navegar a la ruta editada / cancelar la edición |
| `Alt+←` | Atrás |
| `Alt+→` | Adelante |
| `Alt+↑` / `Backspace` | Subir al directorio padre |
| `Enter` | Abrir carpeta o archivo seleccionado |
| `Doble clic` | Abrir carpeta / abrir archivo con app predeterminada |
| `Clic central` en carpeta o favorito de la barra lateral | Abrir la carpeta en una pestaña nueva |
| `Clic central` en pestaña | Cerrar esa pestaña (si hay más de una abierta) |
| `Ctrl + rueda del mouse` | Achicar / agrandar iconos y miniaturas; al llegar al límite alterna entre Detalles y Cuadrícula |
| **Pestañas y paneles** | |
| `Ctrl+T` | Nueva pestaña |
| `Ctrl+W` | Cerrar pestaña |
| `Ctrl+D` | Activar/desactivar panel dual |
| `Ctrl+1/2` | Vista Detalles / Cuadrícula |
| `Ctrl+P` | Mostrar/ocultar panel de preview |
| **Búsqueda** | |
| Escribir | Buscar en la carpeta actual |
| `←` / `→` / `Home` / `End` | Mover cursor en la búsqueda |
| `Backspace` / `Delete` | Borrar en la búsqueda |
| `Escape` | Limpiar búsqueda / cerrar diálogos o menú |
| **Archivos** | |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copiar / cortar / pegar |
| `Ctrl+A` | Seleccionar todo en el panel activo |
| `Ctrl + clic` | Agregar/quitar de la selección |
| `F2` | Renombrar seleccionado |
| `Delete` | Eliminar seleccionados |
| `Space` | Vista previa rápida |
| `Ctrl+Z` / `Ctrl+Y` | Deshacer / rehacer |

## Estructura del proyecto

```
RustExplorer/
├── Cargo.toml                 # Workspace y dependencias compartidas
├── Cargo.lock
├── README.md
├── .gitignore
└── crates/
    ├── common/                # Tipos compartidos
    │   └── src/
    │       ├── lib.rs
    │       └── entry.rs       # FileEntry, EntryKind
    ├── core/                  # Lógica sin UI
    │   └── src/
    │       ├── lib.rs
    │       ├── index/         # FileIndex, walker, watcher, store
    │       ├── search/        # SearchEngine (nucleo-matcher)
    │       ├── ops/           # Copiar/mover/eliminar/renombrar, undo
    │       ├── preview/       # Generación de previews
    │       └── tags/          # Etiquetas de color
    └── app/                   # Aplicación GPUI
        └── src/
            ├── main.rs        # Arranque: Application, ventana sin marco y ejecución
            ├── app.rs         # FinderView (estado), new() y accesores base
            ├── app/
            │   ├── model.rs   # Tipos: Tab, Location, Favorite, estados, acciones
            │   ├── util.rs    # Rutas de persistencia, texto/teclado y formato
            │   ├── terminals.rs      # Detección y lanzamiento de terminales (cmd, pwsh, wt, alacritty, ...)
            │   ├── window_chrome.rs  # Ventana sin marco: arrastre, snap y botones
            │   ├── actions/   # Lógica de la vista (impl FinderView)
            │   │   ├── navigation.rs    # Listados, historial, búsqueda, ZIP, selección
            │   │   ├── tabs.rs          # Pestañas
            │   │   ├── files.rs         # Copiar/pegar, renombrar, crear, tags, undo
            │   │   ├── preview.rs       # Vista previa y PDF
            │   │   ├── favorites.rs     # Favoritos anclados y persistencia
            │   │   ├── context_menu.rs  # Acciones del menú contextual
            │   │   ├── toolbar.rs       # Acciones de la barra de comandos
            │   │   └── input.rs         # Teclado, mouse, marquee y arrastres
            │   └── ui/        # Render (impl Render y secciones)
            │       ├── mod.rs         # Orquestación: layout principal y status bar
            │       ├── top_bar.rs     # Pestañas, navegación/dirección/búsqueda, comandos
            │       ├── sidebar.rs     # Barra lateral de favoritos
            │       ├── file_list.rs   # Filas, cuadrícula, iconos y miniaturas
            │       ├── preview.rs     # Panel de vista previa
            │       ├── overlays.rs    # Menús, diálogos, marquee y ghost de arrastre
            │       └── widgets.rs     # Botones, paleta y helpers de UI
            ├── archive.rs     # Lectura/extracción de ZIP
            ├── icons.rs       # Iconos de shell y miniaturas PNG
            ├── pdf.rs         # Renderizado de PDF
            ├── thumbs.rs      # Worker pool y caché de miniaturas
            └── theme.rs       # Paletas oscura y clara
```

## Arquitectura

- **`rustexplorer-core`**: índice en memoria (`FileIndex`) con búsqueda por nombre/extensión y jerarquía padre-hijos, watcher de sistema de archivos (`notify`), operaciones de archivos y previews.
- **`rustexplorer-common`**: `FileEntry` y `EntryKind`.
- **`rustexplorer`**:
  - `RustExplorerView` implementa `Render` de GPUI y mantiene el estado de pestañas, selección, vistas, búsqueda, clipboard interno y diálogos.
  - El código está separado por responsabilidades: `app/model.rs` (tipos y estados), `app/actions/` (lógica de navegación, archivos, pestañas, favoritos, menús, toolbar e input), `app/ui/` (render por secciones: barra superior, sidebar, listas, preview, overlays y widgets), `app/window_chrome.rs` (ventana sin marco) y `app/util.rs` (utilidades). `main.rs` solo contiene el arranque.
  - Las listas usan `uniform_list` con un pool de filas bajo demanda.
  - `thumbs.rs` usa 2 hilos dedicados con cola FIFO acotada, cancelación por generación y caché en disco.
  - `icons.rs` extrae iconos del shell de Windows y los convierte a PNG; también decodifica imágenes para miniaturas con el crate `image`.

## Límites conocidos

- Ya no se construye ni carga un índice recursivo del árbol de la carpeta inicial (en carpetas grandes como el Escritorio consumía cientos de MB); un watcher ligero (`notify`) observa solo las carpetas visibles (izquierda y derecha dual, sin recursión) más un respaldo por sondeo, y la búsqueda sigue limitada a la carpeta abierta.
- La vista previa de imágenes muestra información básica en el panel de preview (las miniaturas se muestran en las listas).
- Los iconos nativos del shell son específicos de Windows.
- Algunas operaciones de deshacer están implementadas de forma básica.

## Licencia

MIT.
