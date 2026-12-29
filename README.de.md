<p align="center">
  <a href="README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <strong>Deutsch</strong> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <img src="crates/app/assets/app_icon.png" alt="RustExplorer-Symbol" width="132">
</p>

<h1 align="center">RustExplorer</h1>

<p align="center">
  <strong>Deine Dateien, mit nativer Geschwindigkeit.</strong><br>
  Ein Desktop-Dateimanager für Windows, geschrieben in Rust mit GPUI.<br>
  Schnell, leichtgewichtig und voll mit Werkzeugen, die der Windows-Explorer nicht hat.
</p>

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer/releases/latest"><img alt="Neueste Version" src="https://img.shields.io/github/v/release/marcozsh/rustexplorer?label=release&color=e63946"></a>
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-0078D4">
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-orange">
  <img alt="GPUI 0.2" src="https://img.shields.io/badge/UI-GPUI%200.2-blue">
  <img alt="MIT-Lizenz" src="https://img.shields.io/badge/license-MIT-green">
</p>

<p align="center">
  <a href="#download">Download</a> ·
  <a href="#screenshots">Screenshots</a> ·
  <a href="#funktionen">Funktionen</a> ·
  <a href="#vergleich">Vergleich</a> ·
  <a href="#tastenkürzel">Tastenkürzel</a> ·
  <a href="#aus-dem-quellcode-kompilieren">Kompilieren</a>
</p>

---

## Warum RustExplorer?

RustExplorer ist eine schnelle, native Alternative zum Windows-Explorer für alle, die mehr Kontrolle über ihre Dateien wollen – ohne Plugins zu installieren, Konten anzulegen oder auf ein überladenes Fenster zu warten.

- **Wirklich leichtgewichtig** — nur sichtbare Zeilen werden gerendert, beim Start wird kein rekursiver Index aufgebaut und Caches bleiben begrenzt. In einem großen Desktop-Test blieb er stabil bei **~27 MB RAM**, verglichen mit **~146 MB** für den Windows-Explorer im selben Test. Bilder, die aus dem sichtbaren Bereich scrollen, geben ihre GPU-Ressourcen ebenfalls frei.
- **Nativer Doppelbereich** — zwei unabhängige Bereiche (`Ctrl+D`) mit eigener Navigation und Auswahl. Dateien zwischen Ordnern kopieren, verschieben und ziehen, ohne ein zweites Fenster zu öffnen.
- **Integriertes Compress** — ZIP ist integriert; 7Z, RAR, TAR und TAR.GZ stehen zur Verfügung, wenn das jeweilige Werkzeug installiert ist. Ein modaler Fortschrittsdialog zeigt den Fortschritt, externe Werkzeuge laufen ohne Konsolenfenster.
- **Telefone und USB** — erkennt Telefone und MTP-Speicher beim Anschließen und durchsucht sie in der App: Vorschau, Kopieren, Verschieben, Umbenennen, Löschen, Ordner erstellen sowie Drag & Drop zwischen PC und Telefon.
- **Quick Look mit Leertaste** — größenverstellbares Vorschaufenster für Bilder, Video-Posterframes, paginierte PDFs, Text, Ordnerdetails und Dateimetadaten.
- **Video-Miniaturansichten** — lädt ein Posterframe für Videos über die Windows-Shell und legt das Symbol der zugeordneten App in die Ecke, mit Filmstreifenrahmen im Explorer-Stil im Raster und derselben Vorschau in Quick Look.
- **Navigation und Organisation** — Tabs, Verlauf, editierbare Adressleiste, unscharfe Suche mit Filtern `ext:`, `size:` und `type:`, Inhaltssuche, Farb-Tags, Massenumbenennung, eindeutige Kopiernamen, einfache Rückgängig/Wiederholen-Funktion sowie ziehbare vertikale Scrollbalken in Dateilisten.
- **Vollständiges Drag & Drop** — innerhalb der App, zwischen Bereichen, auf Seitenleisten-Favoriten oder übergeordnete Brotkrümel-Segmente in der Adressleiste, zu und von anderen Anwendungen über natives OLE-Drag & Drop sowie zwischen PC und Telefon.
- **Native GPU-Oberfläche** — rahmenloses Fenster auf GPUI mit Windows-11-Schriften und -Symbolen, **Light / Dark / System**-Themes, Details- und Large-icons-Ansichten, `Ctrl+Mausrad`-Zoom, ein optionaler **Liquid-Glass**-Fenstereffekt für **Windows** (Acryl-Unschärfe, fließende Farben, durchscheinende Glasflächen, Farbvoreinstellungen, eigene RGB-Farben und Intensität) sowie ein Settings-Tab für Theme, Fenstereffekt und Startordner.
- **Portable oder installiert** — die einzelne `.exe` ohne Installation ausführen oder den optionalen Pro-Benutzer-Installer mit Verknüpfungen, Explorer-Integration und sauberer Deinstallation nutzen.
- **Open Source (MIT)** — in Rust geschrieben, leicht zu prüfen, zu auditieren und zu erweitern.

- **Sechs Oberflächensprachen** — Englisch, Spanisch, Französisch, Deutsch, Portugiesisch (Brasilien) und Russisch. Folgt standardmäßig der Anzeigesprache von Windows und ist in **Settings** änderbar.

## Screenshots

<p align="center">
  <img src="docs/screenshots/details-preview.png" alt="RustExplorer in der Detailansicht mit Vorschaufenster für sunrise.jpg" width="100%">
</p>
<p align="center"><sub><strong>Detailansicht + Quick Look</strong> — Bilder, PDFs, Text und Metadaten ohne separate App.</sub></p>

<p align="center">
  <img src="docs/screenshots/grid-view.png" alt="RustExplorer in der Ansicht großer Symbole mit Bildvorschauen" width="100%">
</p>
<p align="center"><sub><strong>Large icons</strong> — Ordner mit Vorschaubildern und klaren Karten durchsuchen.</sub></p>

<p align="center">
  <img src="docs/screenshots/dual-pane.png" alt="RustExplorer mit Doppelbereich: Fotos im Raster links und Design-Dateien rechts" width="100%">
</p>
<p align="center"><sub><strong>Doppelbereich</strong> — zwei unabhängige Ordner nebeneinander.</sub></p>

<p align="center">
  <img src="docs/screenshots/compress-menu.png" alt="RustExplorer-Kontextmenü mit Compress-Untermenü für ZIP, 7Z, RAR, TAR und TAR.GZ" width="100%">
</p>
<p align="center"><sub><strong>Integriertes Compress</strong> — ZIP, 7Z, RAR, TAR und TAR.GZ mit Fortschritt.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-dark.png" alt="RustExplorer mit dem Liquid-Glass-Effekt (nur Windows) im dunklen Design: durchscheinende Flächen über einem fließenden Farbverlauf" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Dunkel (nur Windows)</strong> — Acryl-Hintergrund, fließende Farben und durchscheinende Glasflächen.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-light.png" alt="RustExplorer mit dem Liquid-Glass-Effekt (nur Windows) im hellen Design" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Hell (nur Windows)</strong> — derselbe konfigurierbare Glaseffekt im hellen Design.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors.png" alt="Liquid-Glass-Farbanpassung im dunklen Design mit Voreinstellungen, Farbfeldern und RGB-Reglern" width="100%">
</p>
<p align="center"><sub><strong>Liquid-Glass-Farben</strong> — Voreinstellungen, eigene RGB-Farben und Intensität werden sofort angewendet.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors-light.png" alt="Liquid-Glass-Farbanpassung im hellen Design" width="100%">
</p>
<p align="center"><sub><strong>Liquid-Glass-Farben — Hell</strong> — dieselben Anpassungsregler im hellen Design.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings.png" alt="RustExplorer-Einstellungen mit dem Abschnitt Fenstereffekt und den Karten Standard und Liquid Glass (nur Windows) im dunklen Design" width="100%">
</p>
<p align="center"><sub><strong>Fenstereffekt-Einstellungen</strong> — zwischen Standard und Liquid Glass (nur Windows) wechseln.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings-light.png" alt="RustExplorer-Einstellungen mit dem Abschnitt Fenstereffekt im hellen Design" width="100%">
</p>
<p align="center"><sub><strong>Fenstereffekt-Einstellungen — Hell</strong> — theme-passende Einstellungen im hellen Design.</sub></p>

## Funktionen

### Leichtgewichtig von Grund auf
Nur sichtbare Zeilen werden gerendert. RustExplorer liest Ordner direkt von der Festplatte, überwacht die sichtbaren Ordner auf externe Änderungen, hält Icon- und Thumbnail-Caches begrenzt und gibt GPU-Ressourcen für Bilder frei, die den Bildschirm verlassen. Beim Minimieren wird der Working Set des Prozesses weiter reduziert.

### Doppelbereich
Öffne einen zweiten Bereich mit `Ctrl+D`. Jede Seite hat eigene Tabs, Verlauf, Breadcrumb, Suche, Sortierung und Auswahl. Kopiere, verschiebe oder ziehe Dateien zwischen Bereichen, ohne ein weiteres Fenster zu öffnen.

### Komprimierung und Archive
- **Compress** über das Kontextmenü mit ZIP, 7Z, RAR, TAR oder TAR.GZ – je nach installierten Werkzeugen.
- Modaler Fortschrittsdialog: echte Prozentanzeige für ZIP und 7Z, unbestimmte Animation für RAR/TAR/TAR.GZ.
- Externe Werkzeuge laufen verborgen – ohne Konsolenfenster.
- `.zip`-Dateien als virtuelle Ordner durchsuchen, alles oder nur die Auswahl entpacken und Dateien aus einem Archiv öffnen. Unsichere Pfade werden abgelehnt.
- **Papierkorb** als Tab in der Seitenleiste: Gelöschte Elemente aller Laufwerke durchsuchen, an ihren ursprünglichen Ort wiederherstellen, endgültig löschen, den Papierkorb mit Bestätigung leeren und in RustExplorer gelöschte Dateien in den Papierkorb verschieben. Große Löschvorgänge laufen im Hintergrund mit einem modalen Fortschrittsfenster: echter Prozentwert beim endgültigen Löschen und animierter Balken beim Verschieben in den Papierkorb.
- **Update-Prüfung** — fragt GitHub Releases höchstens einmal alle 24 Stunden ab (zwischen Starts gespeichert) und manuell über **Settings**; in der Seitenleiste erscheint **Update verfügbar**, wenn eine neuere Version existiert. Erkennt Portable- oder installierte Versionen, lädt die passende Datei (`rustexplorer.exe` oder `RustExplorer-Setup.exe`), startet den Installer für installierte Kopien oder ersetzt und startet die portable ausführbare Datei neu.

### Telefone, USB-Laufwerke und Shell
Verbundene Laufwerke erscheinen automatisch mit Kapazitätsbalken. MTP-Telefone erscheinen als portable Geräte und können in RustExplorer durchsucht, in der Vorschau betrachtet und bearbeitet werden: Ordner erstellen, umbenennen, löschen, kopieren/ausschneiden/einfügen und Drag & Drop in beide Richtungen zwischen PC und Telefon.

### Quick Look und Vorschau
Drücke `Leertaste` oder `Ctrl+P`, um das Vorschaufenster ein-/auszublenden. Es unterstützt Bilder, Video-Posterframes (mit dem Player-Symbol), paginierte PDFs, Text, Ordner, Binärinformationen und Fehler, aktualisiert sich mit der Auswahl und lässt sich am Rand ziehen.

### Navigation, Suche und Organisation
- Tabs mit Öffnen/Schließen per mittlerer Maustaste, Verlauf zurück/vorwärts/übergeordnet und klickbarer Adressleisten-Brotkrümel: Klicke auf ein übergeordnetes Segment, um dorthin zu navigieren; klicke auf das aktuelle Segment, leeren Bereich oder `Ctrl+L`/`Alt+D`, um den gesamten Pfad als Eingabefeld zu bearbeiten.
- Suche im aktuellen Ordner mit unscharfer Übereinstimmung und Filtern: `ext:rs,ts`, `size:>1mb`, `size:<500kb`, `type:file`, `type:dir`.
- Inhaltssuche, Massenumbenennung, Farb-Tags und eindeutige Namen `name - Copy.ext` beim Kopieren im selben Ordner.
- Sortierung nach Name, Typ, Änderungsdatum oder Größe, auf- oder absteigend; gewählte Spalte und Richtung werden in `settings.json` gespeichert, standardmäßig **Änderungsdatum (absteigend)**.
- Favoriten und Laufwerke in der Seitenleiste: Ordner per Kontextmenü anheften, zum Umsortieren oder Anheften an Ränder ziehen und Dateien auf einen Favoriten ziehen, um sie dorthin zu verschieben/kopieren.

### Explorer-Integration
- **Open in RustExplorer** in den Kontextmenüs von Ordnern und Ordnerhintergründen.
- Optionaler Standard-Ordnerhandler im Installer; vorherige Registry-Werte werden bei der Deinstallation wiederhergestellt.
- Natives OLE-Drag & Drop von und zu Explorer, Browsern (inklusive `<input type="file">`), Editoren und anderen Apps.
- Dateien mit der Standard-App des Systems oder **Open with…** öffnen; nativer Eigenschaften-Dialog mit `Alt+Enter`.

## Vergleich

| Funktion | RustExplorer | Windows-Explorer |
| --- | --- | --- |
| Speicherverbrauch (Desktop, eigene Messung) | **~27 MB stabil** | ~146 MB im selben Test |
| Nativer Doppelbereich | Ja (`Ctrl+D`) | Nicht integriert (zwei Fenster nötig) |
| Integrierte Komprimierung | ZIP, 7Z, RAR, TAR, TAR.GZ mit Fortschritt | Meist ZIP; RAR benötigt WinRAR |
| MTP-Telefonunterstützung | Durchsuchen, Schreiben und Drag & Drop in der App | Grundlegende Systemintegration |
| Farb-Tags | Ja, persistent | Nicht nativ für Dateien |
| Massenumbenennung und Inhaltssuche | Integriert | Erfordert Erweiterung oder PowerShell |
| Leertaste-Vorschau + paginiertes PDF | Integriert | Eingeschränkteres Vorschaufenster |
| Durchsuchbare ZIPs mit selektivem Entpacken | Ja | Ja |
| GPU-Oberfläche und Themes | Ja (Light / Dark / System) | Ja (versionsabhängig) |
| Open Source und erweiterbar | MIT | Proprietär |

## Download

RustExplorer läuft auf **Windows 11 (x64)**. Keine Konten, keine Telemetrie und keine Hintergrunddienste.

### Installer (empfohlen)

[**RustExplorer-Setup.exe herunterladen**](https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe) · ~5,0 MB

- Installation pro Benutzer unter `%LOCALAPPDATA%\Programs\RustExplorer` — keine Administratorrechte nötig.
- Startmenü-Verknüpfung und optionale Desktop-Verknüpfung.
- Optionales Kontextmenü **Open in RustExplorer** für Ordner.
- Optionaler Standard-Ordnerhandler; vorherige Registry-Werte werden bei der Deinstallation wiederhergestellt.
- Sauberer Deinstaller, der deine Daten in `%LOCALAPPDATA%\RustExplorer` behält.
- Erneutes Ausführen des Installers aktualisiert die App und behält deine Einstellungen.

### Portable

[**rustexplorer.exe herunterladen**](https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe) · ~10,7 MB

- Einzelne ausführbare Datei: herunterladen und starten.
- Keine Installation, keine Adminrechte und keine Registry-Änderungen.
- Ideal für USB-Sticks, Tests oder als Kopie neben der installierten Version.

Beide Builds binden die Visual-C++-Runtime statisch ein und laufen daher auf einem sauberen Windows 11 ohne Installation des Visual C++ Redistributable.

### Oder direkt über PowerShell

Portable:

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe -OutFile rustexplorer.exe
```

Installer:

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe -OutFile RustExplorer-Setup.exe
```

SHA-256-Prüfsummen werden als `SHA256SUMS.txt` auf der [Releases](https://github.com/marcozsh/rustexplorer/releases)-Seite veröffentlicht.

> [!WARNING]
> **Windows SmartScreen / Antivirus-Warnung:** RustExplorer wird derzeit ohne kommerzielles Authenticode-Code-Signing-Zertifikat verteilt. Windows SmartScreen oder manche Antivirus-Engines können eine Warnung anzeigen oder einen Fehlalarm melden. RustExplorer ist Open Source (MIT) — du kannst den Code prüfen und selbst bauen — und Downloads anhand der in der Release veröffentlichten `SHA256SUMS.txt` überprüfen. Wenn Windows *„Der Computer wurde durch Windows geschützt“* anzeigt, wähle **Weitere Informationen → Trotzdem ausführen**. Wenn dein Antivirus die Datei blockiert, füge eine Ausnahme erst nach Prüfung von Prüfsumme und Quelle hinzu.

## Verwendung

Starte die App normal oder übergib einen Ordner, eine Datei oder ein `.zip`-Archiv als erstes Argument:

```powershell
rustexplorer.exe "C:\Pfad\zum\Ordner"
rustexplorer.exe "C:\Pfad\zum\archiv.zip"
rustexplorer.exe "C:\Pfad\zur\datei.txt"   # öffnet den übergeordneten Ordner
```

- Ohne Argumente öffnet RustExplorer den konfigurierten Startordner (falls vorhanden) oder das aktuelle Verzeichnis.
- Der **Settings**-Tab (unten in der Seitenleiste) erlaubt die Wahl zwischen Light-, Dark- und System-Theme sowie das Festlegen des Startordners.
- Einstellungen werden in `%LOCALAPPDATA%\RustExplorer\settings.json` gespeichert.

### Daten und Persistenz

RustExplorer speichert seine Daten in `%LOCALAPPDATA%\RustExplorer` (unabhängig vom Arbeitsverzeichnis und vom Speicherort der `.exe`):

- `settings.json` — Ansichtsmodus, Theme-Einstellung und Startordner.
- `pinned.json` — Favoriten der Seitenleiste und Laufwerkseinträge.
- `tags.json` — persistente Farb-Tags.
- `thumbnails\` — Festplatten-Cache für Vorschaubilder.
- Alte Index-Cache-Dateien (`index.cache`, `index.root`) werden nicht mehr erstellt und automatisch entfernt. Alte CWD-Dateien (`.rustexplorer_*.json`, `.finder_*.json`) werden bei Bedarf migriert.

## Tastenkürzel

| Kürzel | Aktion |
| --- | --- |
| **Navigation** | |
| `Ctrl+L` / `Alt+D` | Adressleiste bearbeiten (markiert den gesamten Pfad); Klick auf vorherige Segmente navigiert |
| Klick / Ziehen in der Adressleiste | Cursor setzen / Bereich auswählen |
| `Shift+Klick`, `Shift+Pfeile`, `Shift+Home/End` | Auswahl erweitern |
| `Ctrl+←` / `Ctrl+→` | Wortweise in Textfeldern springen |
| `Alt+←` / `Alt+→` | Zurück / Vorwärts |
| `Alt+↑` / `Rücktaste` | Übergeordneten Ordner öffnen |
| `Enter` | Ausgewählten Ordner oder Datei öffnen |
| Doppelklick | Ordner / Datei mit Standard-App öffnen |
| Mittlere Maustaste auf Ordner oder Favorit | In neuem Tab öffnen |
| Mittlere Maustaste auf Tab | Tab schließen |
| **Tabs und Bereiche** | |
| `Ctrl+T` / `Ctrl+W` | Neuer Tab / Tab schließen |
| `Ctrl+D` | Doppelbereich ein-/ausschalten |
| `Ctrl+1` / `Ctrl+2` | Details- / Large-icons-Ansicht |
| `Ctrl+P` | Vorschaufenster ein-/ausblenden |
| `Leertaste` | Quick-Look-Vorschau |
| `Ctrl + Mausrad` | Symbole und Vorschaubilder zoomen; wechselt an Grenzen die Ansicht |
| **Zwischenablage und Bearbeitung** | |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Dateien oder Text in Feldern kopieren / ausschneiden / einfügen |
| `Ctrl+A` | Alle Dateien im aktiven Bereich / gesamten Text in einem Feld markieren |
| `F2` | Ausgewähltes Element umbenennen |
| `Entf` | Ausgewählte Elemente löschen |
| `Shift+Klick` | Element zur Auswahl hinzufügen/entfernen |
| `Ctrl+Z` / `Ctrl+Y` | Rückgängig / Wiederholen (einfach) |
| `Esc` | Suche leeren, Menü/Dialog schließen oder Ziehen abbrechen |
| **Textfelder** | |
| Tippen zum Suchen | Suchfeld fokussieren und aktuellen Ordner filtern |
| `Home` / `End` / Pfeile | Cursor bewegen; `Shift` erweitert die Auswahl |
| `Ctrl+Rücktaste` / `Ctrl+Entf` | Vorheriges / nächstes Wort löschen |
| `Ctrl+A/C/X/V` | Alles markieren / kopieren / ausschneiden / einfügen im aktiven Feld |

## Aus dem Quellcode kompilieren

Voraussetzungen:

- Stabiles Rust (getestet mit Rust 1.91.1).
- Windows 11 und MSVC Build Tools / Windows SDK.

```powershell
# Im Debug-Modus starten
cargo run

# Optimiert bauen und starten
cargo run --release

# Release-Binary bauen
cargo build --release -p rustexplorer

# Tests ausführen
cargo test --workspace
```

Das Release-Binary liegt unter `target\release\rustexplorer.exe`. Die `.cargo/config.toml` des Repositories aktiviert `+crt-static` für `x86_64-pc-windows-msvc`, daher benötigen Release-Builds kein `VCRUNTIME140.dll`.

### Installer bauen

Der optionale Installer wird mit **Inno Setup 6** über `installer/RustExplorer.iss` und `installer/build-installer.ps1` gebaut.

```powershell
# Release + Installer bauen -> target\installer\RustExplorer-Setup.exe und SHA256SUMS.txt
.\installer\build-installer.ps1

# Bereits gebautes Release-Binary verpacken
.\installer\build-installer.ps1 -SkipBuild -Version 1.7.0

# Ausführbare Datei und Installer signieren (optional)
.\installer\build-installer.ps1 -CertificatePath .\cert.pfx -CertificatePassword "***"
```

`-SignTool` kann explizit angegeben werden; sonst wird `signtool.exe` im PATH oder Windows SDK gesucht. Das Skript akzeptiert auch die Umgebungsvariablen `RUSTEXPLORER_SIGNTOOL`, `RUSTEXPLORER_CERT_PATH` und `RUSTEXPLORER_CERT_PASSWORD`.

Der GitHub-Actions-Workflow `.github/workflows/build-installer.yml` baut Portable und Installer bei `workflow_dispatch` (mit optionalem Input `release_tag`, um Assets an eine bestehende Release anzuhängen) und bei `release: published`. Er lädt Inno Setup 6.7.3 direkt von GitHub, prüft dessen SHA-256 und hängt `RustExplorer-Setup.exe`, `SHA256SUMS.txt` und `rustexplorer.exe` an die Release an. Optionale Signing-Secrets: `SIGNING_PFX_BASE64` und `SIGNING_PFX_PASSWORD`.

## Projektstruktur

```text
RustExplorer/
├── crates/
│   ├── app/       # GPUI-Desktop-App (Binary rustexplorer.exe)
│   ├── core/      # Dateioperationen, Suche, Vorschau, Tags, Undo
│   └── common/    # Gemeinsame Typen FileEntry und EntryKind
├── docs/
│   └── screenshots/
├── installer/     # Inno-Setup-Skript und Build/Signieren
├── .cargo/
│   └── config.toml  # Statische CRT-Flags für Windows MSVC
├── .github/
│   └── workflows/   # Installer/Release-Workflow
├── Cargo.toml
├── README.md      # English (Hauptversion)
├── README.es.md   # Español
├── README.fr.md   # Français
├── README.de.md   # Deutsch
├── README.pt-BR.md # Português (Brasil)
└── README.ru.md   # Русский
```

- Die Oberfläche ist eine einzelne GPUI-View (`FinderView`), getrennt in Renderer unter `app/ui/` und Logik unter `app/actions/`.
- Ordnerlisten werden direkt von der Festplatte gelesen; ein leichter Watcher aktualisiert die sichtbaren Ordner bei externen Änderungen.
- Dateioperationen, Vorschauen, PDF-Rendering, Vorschaubilder, Archivierung, Löschvorgänge (einschließlich Verschieben in den Papierkorb und endgültiges Löschen) und Geräteerkennung laufen bei Bedarf außerhalb des UI-Threads.

## Bekannte Einschränkungen

- Der rechte Bereich des Doppelbereichs unterstützt nur lokale Dateisystemordner (keine ZIP- oder MTP/Shell-Orte).
- Die Suche filtert den aktuellen Ordner; die Oberfläche nutzt nicht den alten globalen `FileIndex`.
- Rückgängig/Wiederholen ist einfach (Dateien löschen/umbenennen), keine vollständige Transaktionshistorie.
- Natives Drag-out funktioniert mit externen Apps, aber der benutzerdefinierte Drag-Ghost wird nicht in allen externen Zielen angezeigt.
- MTP/Shell-Ordner benötigen bei externen Änderungen eine manuelle Aktualisierung; das Kopieren von Ordnern zwischen zwei MTP-Orten nutzt Cache+Upload für Dateien und wird für Ordner nicht unterstützt.

## Lizenz

MIT © RustExplorer contributors.

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer">GitHub</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/releases">Releases</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/issues">Issues</a> ·
  <a href="https://github.com/marcozsh/rustexplorer#readme">Dokumentation</a>
</p>
