<p align="center">
  <a href="README.md">English</a> · <a href="README.es.md">Español</a> · <strong>Français</strong> · <a href="README.de.md">Deutsch</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <img src="crates/app/assets/app_icon.png" alt="Icône RustExplorer" width="132">
</p>

<h1 align="center">RustExplorer</h1>

<p align="center">
  <strong>Vos fichiers, à la vitesse native.</strong><br>
  Un gestionnaire de fichiers de bureau pour Windows, écrit en Rust avec GPUI.<br>
  Rapide, léger et fourni avec les outils que l’Explorateur Windows n’a pas.
</p>

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer/releases/latest"><img alt="Dernière version" src="https://img.shields.io/github/v/release/marcozsh/rustexplorer?label=release&color=e63946"></a>
  <img alt="Windows 11" src="https://img.shields.io/badge/Windows-11-0078D4">
  <img alt="Rust 2021" src="https://img.shields.io/badge/Rust-2021-orange">
  <img alt="GPUI 0.2" src="https://img.shields.io/badge/UI-GPUI%200.2-blue">
  <img alt="Licence MIT" src="https://img.shields.io/badge/license-MIT-green">
</p>

<p align="center">
  <a href="#téléchargement">Téléchargement</a> ·
  <a href="#captures-décran">Captures d’écran</a> ·
  <a href="#fonctionnalités">Fonctionnalités</a> ·
  <a href="#comparaison">Comparaison</a> ·
  <a href="#raccourcis-clavier">Raccourcis</a> ·
  <a href="#compiler-depuis-les-sources">Compiler</a>
</p>

---

## Pourquoi RustExplorer ?

RustExplorer est une alternative rapide et native à l’Explorateur Windows pour ceux qui veulent plus de contrôle sur leurs fichiers sans installer de plugins, créer de compte ni attendre qu’une fenêtre lourde s’ouvre.

- **Vraiment léger** — seules les lignes visibles sont rendues, aucun index récursif n’est construit au démarrage et les caches restent limités. Sur un grand Bureau, il est resté stable autour de **~27 Mo de RAM**, contre **~146 Mo** pour l’Explorateur Windows dans le même test. Les images qui quittent l’écran libèrent aussi leurs ressources GPU.
- **Double volet natif** — deux volets indépendants (`Ctrl+D`) avec leur propre navigation et sélection. Copiez, déplacez et glissez des fichiers entre dossiers sans ouvrir une seconde fenêtre.
- **Compress intégré** — ZIP est intégré ; 7Z, RAR, TAR et TAR.GZ sont disponibles lorsque l’outil correspondant est installé. Une fenêtre modale affiche la progression et les outils externes s’exécutent sans fenêtre de console.
- **Téléphones et USB** — détecte les téléphones et stockages MTP dès leur connexion et les parcourt dans l’app : aperçu, copier, déplacer, renommer, supprimer, créer des dossiers et glisser-déposer entre PC et téléphone.
- **Quick Look avec Espace** — panneau d’aperçu redimensionnable pour images, affiches de vidéos, PDF paginés, texte, détails de dossiers et métadonnées.
- **Miniatures vidéo** — charge une image d’affiche pour les vidéos via Windows Shell et superpose l’icône du lecteur associé dans le coin, avec un cadre pellicule style Explorer dans la grille et le même aperçu dans Quick Look.
- **Navigation et organisation** — onglets, historique, barre d’adresse modifiable, recherche floue avec filtres `ext:`, `size:` et `type:`, recherche de contenu, étiquettes de couleur, renommage en masse, noms uniques à la copie, annuler/rétablir de base et barres de défilement verticales déplaçables dans les listes de fichiers.
- **Glisser-déposer complet** — dans l’app, entre volets, vers les favoris de la barre latérale ou les segments parents du fil d’Ariane, vers et depuis d’autres applications via OLE natif, et entre PC et téléphone.
- **Interface GPU native** — fenêtre sans cadre sur GPUI avec polices et icônes Windows 11, thèmes **Light / Dark / System**, vues Details et Large icons, zoom `Ctrl+molette`, un effet de fenêtre **Liquid Glass** optionnel pour **Windows** (flou acrylique, couleurs fluides, panneaux de verre translucides, préréglages de couleurs, couleurs RGB personnalisées et intensité) et un onglet Settings pour le thème, l’effet de fenêtre et le dossier de démarrage.
- **Portable ou installé** — exécutez le fichier unique sans installation, ou utilisez l’installateur optionnel par utilisateur avec raccourcis, intégration à l’Explorateur et désinstallation propre.
- **Open source (MIT)** — écrit en Rust, facile à inspecter, auditer et étendre.

- **Six langues d’interface** — anglais, espagnol, français, allemand, portugais (Brésil) et russe. Suit la langue d’affichage de Windows par défaut ; modifiable dans **Settings**.

## Captures d’écran

<p align="center">
  <img src="docs/screenshots/details-preview.png" alt="RustExplorer en vue détails avec le panneau d’aperçu affichant sunrise.jpg" width="100%">
</p>
<p align="center"><sub><strong>Vue Details + Quick Look</strong> — images, PDF, texte et métadonnées sans ouvrir une autre app.</sub></p>

<p align="center">
  <img src="docs/screenshots/grid-view.png" alt="RustExplorer en vue grandes icônes avec miniatures d’images" width="100%">
</p>
<p align="center"><sub><strong>Large icons</strong> — parcourez les dossiers avec miniatures et cartes épurées.</sub></p>

<p align="center">
  <img src="docs/screenshots/dual-pane.png" alt="RustExplorer avec double volet : photos dans la grille à gauche et fichiers de design à droite" width="100%">
</p>
<p align="center"><sub><strong>Double volet</strong> — deux dossiers indépendants côte à côte.</sub></p>

<p align="center">
  <img src="docs/screenshots/compress-menu.png" alt="Menu contextuel de RustExplorer avec le sous-menu Compress montrant ZIP, 7Z, RAR, TAR et TAR.GZ" width="100%">
</p>
<p align="center"><sub><strong>Compress intégré</strong> — ZIP, 7Z, RAR, TAR et TAR.GZ avec progression.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-dark.png" alt="RustExplorer avec l’effet Liquid Glass (Windows uniquement) en thème sombre : panneaux translucides sur un fond de couleurs fluides" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Sombre (Windows uniquement)</strong> — fond acrylique, couleurs fluides et panneaux de verre translucides.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-light.png" alt="RustExplorer avec l’effet Liquid Glass (Windows uniquement) en thème clair" width="100%">
</p>
<p align="center"><sub><strong>Liquid Glass — Clair (Windows uniquement)</strong> — le même effet de verre configurable en thème clair.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors.png" alt="Panneau de personnalisation des couleurs Liquid Glass en thème sombre avec préréglages, emplacements de couleur et curseurs RGB" width="100%">
</p>
<p align="center"><sub><strong>Couleurs Liquid Glass</strong> — préréglages, couleurs RGB personnalisées et intensité appliqués instantanément.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-colors-light.png" alt="Panneau de personnalisation des couleurs Liquid Glass en thème clair" width="100%">
</p>
<p align="center"><sub><strong>Couleurs Liquid Glass — Clair</strong> — les mêmes contrôles de personnalisation en thème clair.</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings.png" alt="Paramètres de RustExplorer montrant la section Effet de fenêtre avec les cartes Standard et Liquid Glass (Windows uniquement) en thème sombre" width="100%">
</p>
<p align="center"><sub><strong>Paramètres d’effet de fenêtre</strong> — basculez entre Standard et Liquid Glass (Windows uniquement).</sub></p>

<p align="center">
  <img src="docs/screenshots/liquid-glass-settings-light.png" alt="Paramètres de RustExplorer montrant la section Effet de fenêtre en thème clair" width="100%">
</p>
<p align="center"><sub><strong>Paramètres d’effet de fenêtre — Clair</strong> — paramètres adaptés au thème clair.</sub></p>

## Fonctionnalités

### Léger par conception
Seules les lignes visibles sont rendues. RustExplorer lit les dossiers directement sur le disque, surveille les dossiers visibles pour les changements externes, limite les caches d’icônes et de miniatures et libère les ressources GPU des images qui disparaissent de l’écran. Lorsqu’il est réduit, l’ensemble de travail du processus est encore réduit.

### Double volet
Ouvrez un second volet avec `Ctrl+D`. Chaque côté possède ses propres onglets, historique, fil d’Ariane, recherche, tri et sélection. Copiez, déplacez ou glissez entre les volets sans ouvrir une autre fenêtre.

### Compression et archives
- **Compress** depuis le menu contextuel avec ZIP, 7Z, RAR, TAR ou TAR.GZ selon les outils installés.
- Fenêtre modale de progression : pourcentage réel pour ZIP et 7Z, animation indéterminée pour RAR/TAR/TAR.GZ.
- Les outils externes s’exécutent masqués, sans fenêtre de console.
- Parcourez les fichiers `.zip` comme des dossiers virtuels, extrayez tout ou seulement la sélection et ouvrez des fichiers depuis une archive. Les chemins dangereux sont refusés.
- **Corbeille** en onglet dans la barre latérale : parcourez les éléments supprimés de tous les lecteurs, restaurez-les à leur emplacement d’origine, supprimez-les définitivement, videz la corbeille avec confirmation et envoyez à la corbeille les fichiers supprimés dans RustExplorer. Les suppressions volumineuses s’exécutent en arrière-plan avec une fenêtre modale de progression : pourcentage réel pour une suppression définitive et barre animée pour les déplacements vers la corbeille.
- **Recherche de mises à jour** — interroge GitHub Releases au plus une fois toutes les 24 heures (mémorisé entre les lancements) et manuellement depuis **Settings** ; la barre latérale affiche **Mise à jour disponible** lorsqu’une version plus récente existe. Détecte les copies portable ou installée, télécharge le fichier correspondant (`rustexplorer.exe` ou `RustExplorer-Setup.exe`), lance l’installateur pour une copie installée ou remplace et relance l’exécutable portable.

### Téléphones, clés USB et shell
Les lecteurs connectés apparaissent automatiquement avec des barres de capacité. Les téléphones MTP apparaissent comme appareils portables et peuvent être parcourus, recherchés, prévisualisés et modifiés dans RustExplorer : créer des dossiers, renommer, supprimer, copier/couper/coller et glisser-déposer dans les deux sens entre PC et téléphone.

### Quick Look et aperçu
Appuyez sur `Espace` ou `Ctrl+P` pour afficher ou masquer le panneau d’aperçu. Il prend en charge les images, affiches de vidéos (avec l’icône du lecteur), PDF paginés, texte, dossiers, informations binaires et erreurs, se met à jour avec la sélection et se redimensionne en tirant son bord.

### Navigation, recherche et organisation
- Onglets avec ouverture/fermeture par clic central, historique précédent/suivant/parent et barre d’adresse avec fil d’Ariane cliquable : cliquez sur n’importe quel segment parent pour y naviguer ; cliquez sur le segment actuel, l’espace vide ou appuyez sur `Ctrl+L`/`Alt+D` pour modifier le chemin complet comme un champ.
- Recherche dans le dossier courant avec correspondance floue et filtres : `ext:rs,ts`, `size:>1mb`, `size:<500kb`, `type:file`, `type:dir`.
- Recherche de contenu, renommage en masse, étiquettes de couleur et noms uniques `nom - Copy.ext` lors d’une copie dans le même dossier.
- Tri par nom, type, date de modification ou taille, croissant ou décroissant ; la colonne et le sens choisis sont mémorisés dans `settings.json`, avec par défaut **date de modification (décroissant)**.
- Favoris et lecteurs dans la barre latérale : épinglez des dossiers depuis le menu contextuel, glissez-les pour les réorganiser ou les épingler aux bords, et déposez des fichiers sur un favori pour les y déplacer/copier.

### Intégration avec l’Explorateur
- **Open in RustExplorer** dans les menus contextuels des dossiers et de l’arrière-plan d’un dossier.
- Gestionnaire de dossiers par défaut optionnel dans l’installateur ; les valeurs précédentes du Registre sont restaurées à la désinstallation.
- Glisser-déposer OLE natif vers et depuis l’Explorateur, les navigateurs (dont `<input type="file">`), les éditeurs et d’autres apps.
- Ouvrez des fichiers avec l’app par défaut du système ou **Open with…** ; boîte de dialogue Propriétés native avec `Alt+Entrée`.

## Comparaison

| Capacité | RustExplorer | Explorateur Windows |
| --- | --- | --- |
| Utilisation mémoire (Bureau, mesure personnelle) | **~27 Mo stables** | ~146 Mo dans le même test |
| Double volet natif | Oui (`Ctrl+D`) | Non intégré (deux fenêtres requises) |
| Compression intégrée | ZIP, 7Z, RAR, TAR, TAR.GZ avec progression | Surtout ZIP ; RAR nécessite WinRAR |
| Prise en charge des téléphones MTP | Navigation, écriture et glisser-déposer dans l’app | Intégration système basique |
| Étiquettes de couleur visuelles | Oui, persistantes | Pas natif pour les fichiers |
| Renommage en masse et recherche de contenu | Intégrés | Nécessite une extension ou PowerShell |
| Aperçu avec Espace + PDF paginé | Intégré | Panneau d’aperçu plus limité |
| ZIP navigable avec extraction sélective | Oui | Oui |
| Interface GPU et thèmes | Oui (Light / Dark / System) | Oui (selon la version) |
| Open source et extensible | MIT | Propriétaire |

## Téléchargement

RustExplorer fonctionne sur **Windows 11 (x64)**. Sans compte, sans télémétrie et sans service en arrière-plan.

### Installateur (recommandé)

[**Télécharger RustExplorer-Setup.exe**](https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe) · ~5,0 Mo

- Installation par utilisateur dans `%LOCALAPPDATA%\Programs\RustExplorer` — aucun droit administrateur requis.
- Raccourci dans le menu Démarrer et raccourci bureau optionnel.
- Menu contextuel optionnel **Open in RustExplorer** pour les dossiers.
- Gestionnaire de dossiers par défaut optionnel ; les valeurs précédentes du Registre sont restaurées à la désinstallation.
- Désinstalleur propre qui conserve vos données dans `%LOCALAPPDATA%\RustExplorer`.
- Relancer l’installateur met à jour l’app tout en conservant vos réglages.

### Portable

[**Télécharger rustexplorer.exe**](https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe) · ~10,7 Mo

- Un seul exécutable : téléchargez-le et lancez-le.
- Aucune installation, aucun droit administrateur et aucune modification du Registre.
- Idéal pour une clé USB, des tests ou garder une copie à côté de la version installée.

Les deux versions lient le runtime Visual C++ statiquement : elles fonctionnent sur un Windows 11 propre sans installer le Visual C++ Redistributable.

### Ou directement depuis PowerShell

Portable :

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/rustexplorer.exe -OutFile rustexplorer.exe
```

Installateur :

```powershell
irm https://github.com/marcozsh/rustexplorer/releases/latest/download/RustExplorer-Setup.exe -OutFile RustExplorer-Setup.exe
```

Les sommes SHA-256 sont publiées dans `SHA256SUMS.txt` sur la page [Releases](https://github.com/marcozsh/rustexplorer/releases).

> [!WARNING]
> **Avertissement Windows SmartScreen / antivirus :** RustExplorer est actuellement distribué sans certificat commercial de signature de code Authenticode. Windows SmartScreen ou certains antivirus peuvent afficher un avertissement ou signaler un faux positif. RustExplorer est open source (MIT) — vous pouvez l’inspecter et le compiler vous-même — et vérifier les téléchargements avec le `SHA256SUMS.txt` publié dans la release. Si Windows affiche *« Windows a protégé votre ordinateur »*, choisissez **Plus d’informations → Exécuter quand même**. Si votre antivirus bloque le fichier, ajoutez une exception uniquement après avoir vérifié la somme et la source.

## Utilisation

Lancez l’app normalement, ou passez un dossier, fichier ou archive `.zip` en premier argument :

```powershell
rustexplorer.exe "C:\chemin\vers\dossier"
rustexplorer.exe "C:\chemin\vers\archive.zip"
rustexplorer.exe "C:\chemin\vers\fichier.txt"   # ouvre le dossier parent
```

- Sans argument, RustExplorer ouvre le dossier de démarrage configuré (s’il existe) ou le répertoire courant.
- L’onglet **Settings** (en bas de la barre latérale) permet de choisir entre les thèmes Light, Dark et System et de définir le dossier de démarrage.
- Les réglages sont enregistrés dans `%LOCALAPPDATA%\RustExplorer\settings.json`.

### Données et persistance

RustExplorer conserve ses données dans `%LOCALAPPDATA%\RustExplorer` (indépendamment du répertoire courant et de l’emplacement du `.exe`) :

- `settings.json` — mode d’affichage, thème et dossier de démarrage.
- `pinned.json` — favoris de la barre latérale et lecteurs.
- `tags.json` — étiquettes de couleur persistantes.
- `thumbnails\` — cache disque des miniatures.
- Les anciens fichiers de cache d’index (`index.cache`, `index.root`) ne sont plus créés et sont supprimés automatiquement. Les anciens fichiers du CWD (`.rustexplorer_*.json`, `.finder_*.json`) sont migrés si nécessaire.

## Raccourcis clavier

| Raccourci | Action |
| --- | --- |
| **Navigation** | |
| `Ctrl+L` / `Alt+D` | Modifier la barre d’adresse (sélectionne tout le chemin) ; cliquer sur les segments précédents navigue |
| Clic / glisser dans la barre d’adresse | Placer le curseur / sélectionner une plage |
| `Shift+clic`, `Shift+flèches`, `Shift+Home/End` | Étendre la sélection |
| `Ctrl+←` / `Ctrl+→` | Se déplacer par mots dans les champs texte |
| `Alt+←` / `Alt+→` | Précédent / suivant |
| `Alt+↑` / `Retour arrière` | Dossier parent |
| `Entrée` | Ouvrir le dossier ou fichier sélectionné |
| Double-clic | Ouvrir le dossier / fichier avec l’app par défaut |
| Clic central sur un dossier ou favori | Ouvrir dans un nouvel onglet |
| Clic central sur un onglet | Fermer cet onglet |
| **Onglets et volets** | |
| `Ctrl+T` / `Ctrl+W` | Nouvel onglet / fermer l’onglet |
| `Ctrl+D` | Activer/désactiver le double volet |
| `Ctrl+1` / `Ctrl+2` | Vue Details / vue Large icons |
| `Ctrl+P` | Afficher ou masquer le panneau d’aperçu |
| `Espace` | Aperçu Quick Look |
| `Ctrl + molette` | Zoom des icônes et miniatures ; alterne la vue aux limites |
| **Presse-papiers et édition** | |
| `Ctrl+C` / `Ctrl+X` / `Ctrl+V` | Copier / couper / coller des fichiers ou du texte dans les champs |
| `Ctrl+A` | Sélectionner tous les fichiers du volet actif / tout le texte d’un champ |
| `F2` | Renommer l’élément sélectionné |
| `Suppr` | Supprimer les éléments sélectionnés |
| `Shift+clic` | Ajouter/retirer un élément de la sélection |
| `Ctrl+Z` / `Ctrl+Y` | Annuler / rétablir (basique) |
| `Échap` | Effacer la recherche, fermer un menu/dialogue ou annuler un glisser |
| **Champs texte** | |
| Taper pour rechercher | Activer la recherche et filtrer le dossier courant |
| `Home` / `End` / flèches | Déplacer le curseur ; `Shift` étend la sélection |
| `Ctrl+Retour arrière` / `Ctrl+Suppr` | Supprimer le mot précédent / suivant |
| `Ctrl+A/C/X/V` | Tout sélectionner / copier / couper / coller dans le champ actif |

## Compiler depuis les sources

Prérequis :

- Rust stable (testé avec Rust 1.91.1).
- Windows 11 et MSVC Build Tools / Windows SDK.

```powershell
# Lancer en mode debug
cargo run

# Compiler et lancer en optimisé
cargo run --release

# Compiler le binaire release
cargo build --release -p rustexplorer

# Lancer les tests
cargo test --workspace
```

Le binaire release est généré dans `target\release\rustexplorer.exe`. Le fichier `.cargo/config.toml` du dépôt active `+crt-static` pour `x86_64-pc-windows-msvc`, donc les builds release ne nécessitent pas `VCRUNTIME140.dll`.

### Compiler l’installateur

L’installateur optionnel est construit avec **Inno Setup 6** via `installer/RustExplorer.iss` et `installer/build-installer.ps1`.

```powershell
# Compiler release + installateur -> target\installer\RustExplorer-Setup.exe et SHA256SUMS.txt
.\installer\build-installer.ps1

# Empaqueter un binaire release déjà compilé
.\installer\build-installer.ps1 -SkipBuild -Version 1.7.0

# Signer l’exécutable et l’installateur (optionnel)
.\installer\build-installer.ps1 -CertificatePath .\cert.pfx -CertificatePassword "***"
```

`-SignTool` peut être fourni explicitement ; sinon `signtool.exe` est recherché dans le PATH ou le Windows SDK. Le script accepte aussi les variables d’environnement `RUSTEXPLORER_SIGNTOOL`, `RUSTEXPLORER_CERT_PATH` et `RUSTEXPLORER_CERT_PASSWORD`.

Le workflow GitHub Actions `.github/workflows/build-installer.yml` compile le portable et l’installateur sur `workflow_dispatch` (avec l’entrée optionnelle `release_tag` pour joindre les fichiers à une release existante) et sur `release: published`. Il télécharge Inno Setup 6.7.3 depuis GitHub et vérifie son SHA-256, puis joint `RustExplorer-Setup.exe`, `SHA256SUMS.txt` et `rustexplorer.exe` à la release. Secrets de signature optionnels : `SIGNING_PFX_BASE64` et `SIGNING_PFX_PASSWORD`.

## Structure du projet

```text
RustExplorer/
├── crates/
│   ├── app/       # Application GPUI (binaire rustexplorer.exe)
│   ├── core/      # Opérations fichiers, recherche, aperçu, tags, undo
│   └── common/    # Types partagés FileEntry et EntryKind
├── docs/
│   └── screenshots/
├── installer/     # Script Inno Setup et build/signature
├── .cargo/
│   └── config.toml  # Flags CRT statique pour Windows MSVC
├── .github/
│   └── workflows/   # Workflow installateur/release
├── Cargo.toml
├── README.md      # English (principal)
├── README.es.md   # Español
├── README.fr.md   # Français
├── README.de.md   # Deutsch
├── README.pt-BR.md # Português (Brasil)
└── README.ru.md   # Русский
```

- L’interface est une vue GPUI unique (`FinderView`) divisée en renderers `app/ui/` et logique `app/actions/`.
- Les listes de dossiers sont lues directement sur le disque ; un watcher léger actualise les dossiers visibles lors de changements externes.
- Les opérations fichiers, aperçus, rendu PDF, miniatures, compression, suppression (y compris déplacements vers la corbeille et suppressions définitives) et détection d’appareils s’exécutent hors du thread UI si nécessaire.

## Limitations connues

- Le volet droit du double volet ne prend en charge que les dossiers du système de fichiers local (pas les emplacements ZIP ni MTP/shell).
- La recherche filtre le dossier courant ; l’interface n’utilise pas l’ancien `FileIndex` global.
- Annuler/rétablir est basique (supprimer/renommer des fichiers), pas un historique complet de transactions.
- Le glisser natif fonctionne avec les apps externes, mais le fantôme de glisser personnalisé n’est pas affiché dans toutes les cibles externes.
- Les dossiers MTP/shell dépendent d’un rafraîchissement manuel pour les changements externes ; copier des dossiers entre deux emplacements MTP utilise cache+upload pour les fichiers et n’est pas pris en charge pour les dossiers.

## Licence

MIT © RustExplorer contributors.

<p align="center">
  <a href="https://github.com/marcozsh/rustexplorer">GitHub</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/releases">Releases</a> ·
  <a href="https://github.com/marcozsh/rustexplorer/issues">Issues</a> ·
  <a href="https://github.com/marcozsh/rustexplorer#readme">Documentation</a>
</p>
