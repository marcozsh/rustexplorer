use std::sync::atomic::{AtomicU8, Ordering};

use super::*;

/// Languages supported by the app UI. Keep in sync with the README translations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Language {
    English,
    Spanish,
    French,
    German,
    PortugueseBrazil,
    Russian,
}

impl Language {
    pub(crate) const ALL: [Language; 6] = [
        Language::English,
        Language::Spanish,
        Language::French,
        Language::German,
        Language::PortugueseBrazil,
        Language::Russian,
    ];

    pub(crate) fn native_name(self) -> &'static str {
        match self {
            Language::English => "English",
            Language::Spanish => "Español",
            Language::French => "Français",
            Language::German => "Deutsch",
            Language::PortugueseBrazil => "Português (Brasil)",
            Language::Russian => "Русский",
        }
    }

    fn index(self) -> u8 {
        match self {
            Language::English => 0,
            Language::Spanish => 1,
            Language::French => 2,
            Language::German => 3,
            Language::PortugueseBrazil => 4,
            Language::Russian => 5,
        }
    }

    fn from_index(value: u8) -> Self {
        match value {
            1 => Language::Spanish,
            2 => Language::French,
            3 => Language::German,
            4 => Language::PortugueseBrazil,
            5 => Language::Russian,
            _ => Language::English,
        }
    }
}

/// Persisted language selection. `System` follows the Windows display language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub(crate) enum LanguagePreference {
    #[default]
    System,
    English,
    Spanish,
    French,
    German,
    PortugueseBrazil,
    Russian,
}

impl LanguagePreference {
    pub(crate) fn resolve(self) -> Language {
        match self {
            LanguagePreference::System => detect_system_language(),
            LanguagePreference::English => Language::English,
            LanguagePreference::Spanish => Language::Spanish,
            LanguagePreference::French => Language::French,
            LanguagePreference::German => Language::German,
            LanguagePreference::PortugueseBrazil => Language::PortugueseBrazil,
            LanguagePreference::Russian => Language::Russian,
        }
    }

    pub(crate) fn for_language(language: Language) -> Self {
        match language {
            Language::English => LanguagePreference::English,
            Language::Spanish => LanguagePreference::Spanish,
            Language::French => LanguagePreference::French,
            Language::German => LanguagePreference::German,
            Language::PortugueseBrazil => LanguagePreference::PortugueseBrazil,
            Language::Russian => LanguagePreference::Russian,
        }
    }
}

static CURRENT_LANGUAGE: AtomicU8 = AtomicU8::new(0);

pub(crate) fn set_language(language: Language) {
    CURRENT_LANGUAGE.store(language.index(), Ordering::Relaxed);
}

pub(crate) fn current_language() -> Language {
    Language::from_index(CURRENT_LANGUAGE.load(Ordering::Relaxed))
}

/// Detect the Windows display language and map it to one of the supported UI languages.
pub(crate) fn detect_system_language() -> Language {
    #[cfg(target_os = "windows")]
    {
        let lang_id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
        language_from_langid(lang_id)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let locale = std::env::var("LANG")
            .unwrap_or_default()
            .to_ascii_lowercase();
        language_from_locale_name(&locale)
    }
}

pub(crate) fn language_from_langid(lang_id: u16) -> Language {
    match lang_id & 0x03FF {
        0x0A => Language::Spanish,
        0x0C => Language::French,
        0x07 => Language::German,
        0x16 => Language::PortugueseBrazil,
        0x19 => Language::Russian,
        _ => Language::English,
    }
}

#[allow(dead_code)]
pub(crate) fn language_from_locale_name(name: &str) -> Language {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with("es") {
        Language::Spanish
    } else if lower.starts_with("fr") {
        Language::French
    } else if lower.starts_with("de") {
        Language::German
    } else if lower.starts_with("pt") {
        Language::PortugueseBrazil
    } else if lower.starts_with("ru") {
        Language::Russian
    } else {
        Language::English
    }
}

macro_rules! define_i18n {
    ($( $name:ident : [$en:expr, $es:expr, $fr:expr, $de:expr, $pt:expr, $ru:expr] ),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(crate) enum Key {
            $($name),*
        }

        pub(crate) fn text(language: Language, key: Key) -> &'static str {
            match key {
                $(
                    Key::$name => match language {
                        Language::English => $en,
                        Language::Spanish => $es,
                        Language::French => $fr,
                        Language::German => $de,
                        Language::PortugueseBrazil => $pt,
                        Language::Russian => $ru,
                    }
                ),*
            }
        }
    };
}

define_i18n! {
    // ── Common / top bar / sidebar / columns ──────────────────────────────
    ItemsCount: ["{0} items", "{0} elementos", "{0} éléments", "{0} Elemente", "{0} itens", "Элементов: {0}"],
    ResultsCount: ["{0} results", "{0} resultados", "{0} résultats", "{0} Ergebnisse", "{0} resultados", "Результатов: {0}"],
    SelectedCount: ["{0} selected", "{0} seleccionados", "{0} sélectionnés", "{0} ausgewählt", "{0} selecionados", "Выбрано: {0}"],
    Ready: ["Ready", "Listo", "Prêt", "Bereit", "Pronto", "Готово"],
    Searching: ["Searching...", "Buscando...", "Recherche...", "Suche...", "Pesquisando...", "Поиск..."],
    Favorites: ["Favorites", "Favoritos", "Favoris", "Favoriten", "Favoritos", "Избранное"],
    Settings: ["Settings", "Configuración", "Paramètres", "Einstellungen", "Configurações", "Настройки"],
    Name: ["Name", "Nombre", "Nom", "Name", "Nome", "Имя"],
    Size: ["Size", "Tamaño", "Taille", "Größe", "Tamanho", "Размер"],
    Modified: ["Modified", "Modificado", "Modifié", "Geändert", "Modificado", "Изменён"],
    Type: ["Type", "Tipo", "Type", "Typ", "Tipo", "Тип"],
    SearchPlaceholder: ["Search {0}", "Buscar en {0}", "Rechercher dans {0}", "In {0} suchen", "Pesquisar em {0}", "Поиск в {0}"],
    TypePathPlaceholder: ["Type a path...", "Escribe una ruta...", "Saisissez un chemin...", "Pfad eingeben...", "Digite um caminho...", "Введите путь..."],
    New: ["New", "Nuevo", "Nouveau", "Neu", "Novo", "Создать"],
    Sort: ["Sort", "Ordenar", "Trier", "Sortieren", "Ordenar", "Сортировка"],
    View: ["View", "Vista", "Affichage", "Ansicht", "Exibir", "Вид"],
    SortBy: ["Sort by", "Ordenar por", "Trier par", "Sortieren nach", "Ordenar por", "Сортировать по"],
    ModifiedDate: ["Modified date", "Fecha de modificación", "Date de modification", "Änderungsdatum", "Data de modificação", "Дата изменения"],
    Ascending: ["Ascending", "Ascendente", "Croissant", "Aufsteigend", "Crescente", "По возрастанию"],
    Descending: ["Descending", "Descendente", "Décroissant", "Absteigend", "Decrescente", "По убыванию"],
    Folder: ["Folder", "Carpeta", "Dossier", "Ordner", "Pasta", "Папка"],
    File: ["File", "Archivo", "Fichier", "Datei", "Arquivo", "Файл"],
    Details: ["Details", "Detalles", "Détails", "Details", "Detalhes", "Детали"],
    LargeIcons: ["Large icons", "Iconos grandes", "Grandes icônes", "Große Symbole", "Ícones grandes", "Крупные значки"],
    PortableDevice: ["Portable device", "Dispositivo portátil", "Appareil portable", "Tragbares Gerät", "Dispositivo portátil", "Портативное устройство"],

    // ── Settings page ──────────────────────────────────────────────────────
    SettingsTitle: ["Settings", "Configuración", "Paramètres", "Einstellungen", "Configurações", "Настройки"],
    SettingsSubtitle: [
        "Changes are saved automatically.",
        "Los cambios se guardan automáticamente.",
        "Les modifications sont enregistrées automatiquement.",
        "Änderungen werden automatisch gespeichert.",
        "As alterações são salvas automaticamente.",
        "Изменения сохраняются автоматически."
    ],
    ThemeTitle: ["Theme", "Tema", "Thème", "Design", "Tema", "Тема"],
    ThemeDesc: [
        "Choose how RustExplorer looks. System follows your Windows app theme.",
        "Elige cómo se ve RustExplorer. System sigue el tema de las aplicaciones de Windows.",
        "Choisissez l’apparence de RustExplorer. System suit le thème des applications Windows.",
        "Wähle das Aussehen von RustExplorer. System folgt dem App-Design von Windows.",
        "Escolha a aparência do RustExplorer. System segue o tema dos aplicativos do Windows.",
        "Выберите внешний вид RustExplorer. System следует теме приложений Windows."
    ],
    ThemeLight: ["Light", "Claro", "Clair", "Hell", "Claro", "Светлая"],
    ThemeDark: ["Dark", "Oscuro", "Sombre", "Dunkel", "Escuro", "Тёмная"],
    ThemeSystem: ["System", "Sistema", "Système", "System", "Sistema", "Система"],
    ThemeLightDesc: [
        "Always use the light theme",
        "Usar siempre el tema claro",
        "Toujours utiliser le thème clair",
        "Immer das helle Design verwenden",
        "Usar sempre o tema claro",
        "Всегда использовать светлую тему"
    ],
    ThemeDarkDesc: [
        "Always use the dark theme",
        "Usar siempre el tema oscuro",
        "Toujours utiliser le thème sombre",
        "Immer das dunkle Design verwenden",
        "Usar sempre o tema escuro",
        "Всегда использовать тёмную тему"
    ],
    ThemeSystemDesc: [
        "Follow the Windows app theme",
        "Seguir el tema de las aplicaciones de Windows",
        "Suivre le thème des applications Windows",
        "Dem App-Design von Windows folgen",
        "Seguir o tema dos aplicativos do Windows",
        "Следовать теме приложений Windows"
    ],
    WindowsThemeLight: [
        "Windows is currently set to light mode.",
        "Windows está configurado actualmente en modo claro.",
        "Windows est actuellement en mode clair.",
        "Windows ist derzeit auf hellen Modus eingestellt.",
        "O Windows está definido atualmente como modo claro.",
        "В Windows сейчас включён светлый режим."
    ],
    WindowsThemeDark: [
        "Windows is currently set to dark mode.",
        "Windows está configurado actualmente en modo oscuro.",
        "Windows est actuellement en mode sombre.",
        "Windows ist derzeit auf dunklen Modus eingestellt.",
        "O Windows está definido atualmente como modo escuro.",
        "В Windows сейчас включён тёмный режим."
    ],
    EffectTitle: ["Window effect", "Efecto de ventana", "Effet de fenêtre", "Fenstereffekt", "Efeito da janela", "Эффект окна"],
    EffectDesc: [
        "Choose the window backdrop and surface style.",
        "Elige el fondo de ventana y el estilo de las superficies.",
        "Choisissez l’arrière-plan de la fenêtre et le style des surfaces.",
        "Wähle Fensterhintergrund und Oberflächenstil.",
        "Escolha o fundo da janela e o estilo das superfícies.",
        "Выберите фон окна и стиль поверхностей."
    ],
    EffectStandard: ["Standard", "Estándar", "Standard", "Standard", "Padrão", "Стандартный"],
    EffectStandardDesc: [
        "Opaque, flat surfaces",
        "Superficies opacas y planas",
        "Surfaces opaques et plates",
        "Undurchsichtige, flache Oberflächen",
        "Superfícies opacas e planas",
        "Непрозрачные плоские поверхности"
    ],
    EffectLiquidGlass: ["Liquid Glass", "Vidrio líquido", "Verre liquide", "Liquid Glass", "Vidro líquido", "Жидкое стекло"],
    EffectLiquidGlassDesc: [
        "Windows only: Acrylic blur, flowing color and translucent glass panels",
        "Solo Windows: desenfoque acrílico, color en movimiento y paneles de vidrio translúcidos",
        "Windows uniquement : flou acrylique, couleurs fluides et panneaux de verre translucides",
        "Nur Windows: Acryl-Unschärfe, fließende Farben und durchscheinende Glasflächen",
        "Somente Windows: desfoque acrílico, cores em movimento e painéis de vidro translúcidos",
        "Только Windows: акриловое размытие, переливающийся цвет и полупрозрачные стеклянные панели"
    ],
    EffectUpdated: ["Window effect: {0}", "Efecto de ventana: {0}", "Effet de fenêtre : {0}", "Fenstereffekt: {0}", "Efeito da janela: {0}", "Эффект окна: {0}"],
    GlassColorsTitle: ["Liquid Glass colors", "Colores de Liquid Glass", "Couleurs de Liquid Glass", "Liquid-Glass-Farben", "Cores do Liquid Glass", "Цвета Liquid Glass"],
    GlassColorsDesc: [
        "Customize the flowing colors and glass intensity. Changes apply instantly.",
        "Personaliza los colores fluidos y la intensidad del vidrio. Los cambios se aplican al instante.",
        "Personnalisez les couleurs fluides et l’intensité du verre. Les modifications s’appliquent instantanément.",
        "Passe die fließenden Farben und die Glasintensität an. Änderungen werden sofort übernommen.",
        "Personalize as cores fluidas e a intensidade do vidro. As alterações são aplicadas na hora.",
        "Настройте переливающиеся цвета и интенсивность стекла. Изменения применяются сразу."
    ],
    GlassPresets: ["Presets", "Preajustes", "Préréglages", "Voreinstellungen", "Predefinições", "Пресеты"],
    GlassPresetAurora: ["Aurora", "Aurora", "Aurore", "Polarlicht", "Aurora", "Аврора"],
    GlassPresetCrimson: ["Crimson", "Carmesí", "Cramoisi", "Karmesin", "Carmesim", "Багровый"],
    GlassPresetOcean: ["Ocean", "Océano", "Océan", "Ozean", "Oceano", "Океан"],
    GlassPresetViolet: ["Violet", "Violeta", "Violet", "Violett", "Violeta", "Фиолетовый"],
    GlassPresetSunset: ["Sunset", "Atardecer", "Coucher de soleil", "Sonnenuntergang", "Pôr do sol", "Закат"],
    GlassPresetEmerald: ["Emerald", "Esmeralda", "Émeraude", "Smaragd", "Esmeralda", "Изумруд"],
    GlassPresetCustom: ["Custom", "Personalizado", "Personnalisé", "Benutzerdefiniert", "Personalizado", "Пользовательский"],
    GlassColorOne: ["Color 1", "Color 1", "Couleur 1", "Farbe 1", "Cor 1", "Цвет 1"],
    GlassColorTwo: ["Color 2", "Color 2", "Couleur 2", "Farbe 2", "Cor 2", "Цвет 2"],
    GlassColorThree: ["Color 3", "Color 3", "Couleur 3", "Farbe 3", "Cor 3", "Цвет 3"],
    GlassColorFour: ["Color 4", "Color 4", "Couleur 4", "Farbe 4", "Cor 4", "Цвет 4"],
    GlassIntensity: ["Intensity", "Intensidad", "Intensité", "Intensität", "Intensidade", "Интенсивность"],
    LanguageTitle: ["Language", "Idioma", "Langue", "Sprache", "Idioma", "Язык"],
    LanguageDesc: [
        "Choose the app language. System follows the Windows display language.",
        "Elige el idioma de la app. System sigue el idioma de Windows.",
        "Choisissez la langue de l’application. System suit la langue d’affichage de Windows.",
        "Wähle die Sprache der App. System folgt der Anzeigesprache von Windows.",
        "Escolha o idioma do app. System segue o idioma de exibição do Windows.",
        "Выберите язык приложения. System следует языку интерфейса Windows."
    ],
    LanguageSystem: ["System", "Sistema", "Système", "System", "Sistema", "Система"],
    LanguageSystemHint: [
        "Windows language: {0}",
        "Idioma de Windows: {0}",
        "Langue de Windows : {0}",
        "Windows-Sprache: {0}",
        "Idioma do Windows: {0}",
        "Язык Windows: {0}"
    ],
    StartFolderTitle: ["Start folder", "Carpeta de inicio", "Dossier de démarrage", "Startordner", "Pasta inicial", "Стартовая папка"],
    StartFolderDesc: [
        "Folder that opens when RustExplorer starts without a path argument.",
        "Carpeta que se abre cuando RustExplorer inicia sin una ruta como argumento.",
        "Dossier ouvert au démarrage de RustExplorer sans argument de chemin.",
        "Ordner, der beim Start von RustExplorer ohne Pfadargument geöffnet wird.",
        "Pasta aberta quando o RustExplorer inicia sem um caminho como argumento.",
        "Папка, открываемая при запуске RustExplorer без аргумента пути."
    ],
    StartFolderPlaceholder: [
        "Type a folder path...",
        "Escribe una ruta de carpeta...",
        "Saisissez un chemin de dossier...",
        "Ordnepfad eingeben...",
        "Digite o caminho de uma pasta...",
        "Введите путь к папке..."
    ],
    DefaultFolder: ["Default ({0})", "Predeterminada ({0})", "Par défaut ({0})", "Standard ({0})", "Padrão ({0})", "По умолчанию ({0})"],
    Save: ["Save", "Guardar", "Enregistrer", "Speichern", "Salvar", "Сохранить"],
    Cancel: ["Cancel", "Cancelar", "Annuler", "Abbrechen", "Cancelar", "Отмена"],
    Change: ["Change", "Cambiar", "Modifier", "Ändern", "Alterar", "Изменить"],
    HomeFolder: ["Home folder", "Carpeta personal", "Dossier personnel", "Home-Ordner", "Pasta pessoal", "Домашняя папка"],
    Reset: ["Reset", "Restablecer", "Réinitialiser", "Zurücksetzen", "Redefinir", "Сбросить"],
    StartFolderSavedHint: [
        "Saved. Takes effect the next time RustExplorer starts.",
        "Guardado. Se aplicará la próxima vez que inicie RustExplorer.",
        "Enregistré. Prendra effet au prochain démarrage de RustExplorer.",
        "Gespeichert. Wird beim nächsten Start von RustExplorer wirksam.",
        "Salvo. Terá efeito na próxima vez que o RustExplorer iniciar.",
        "Сохранено. Применится при следующем запуске RustExplorer."
    ],
    ThemeUpdated: ["Theme: {0}", "Tema: {0}", "Thème : {0}", "Design: {0}", "Tema: {0}", "Тема: {0}"],
    LanguageUpdated: ["Language updated", "Idioma actualizado", "Langue mise à jour", "Sprache aktualisiert", "Idioma atualizado", "Язык обновлён"],
    StartFolderReset: ["Start folder reset to default", "Carpeta de inicio restablecida", "Dossier de démarrage réinitialisé", "Startordner zurückgesetzt", "Pasta inicial redefinida", "Стартовая папка сброшена"],
    StartFolderUpdated: ["Start folder updated", "Carpeta de inicio actualizada", "Dossier de démarrage mis à jour", "Startordner aktualisiert", "Pasta inicial atualizada", "Стартовая папка обновлена"],
    FolderNotFound: ["Folder not found: {0}", "Carpeta no encontrada: {0}", "Dossier introuvable : {0}", "Ordner nicht gefunden: {0}", "Pasta não encontrada: {0}", "Папка не найдена: {0}"],

    // ── Context menus, toolbar menus, overlays ─────────────────────────────
    CtxOpen: ["📂 Open", "📂 Abrir", "📂 Ouvrir", "📂 Öffnen", "📂 Abrir", "📂 Открыть"],
    CtxOpenWith: ["🧩 Open with...", "🧩 Abrir con…", "🧩 Ouvrir avec…", "🧩 Öffnen mit…", "🧩 Abrir com…", "🧩 Открыть с помощью…"],
    CtxOpenInNewTab: ["📑 Open in new tab", "📑 Abrir en una pestaña nueva", "📑 Ouvrir dans un nouvel onglet", "📑 In neuem Tab öffnen", "📑 Abrir em nova aba", "📑 Открыть в новой вкладке"],
    CtxOpenInNewWindow: ["🪟 Open in new window", "🪟 Abrir en una ventana nueva", "🪟 Ouvrir dans une nouvelle fenêtre", "🪟 In neuem Fenster öffnen", "🪟 Abrir em nova janela", "🪟 Открыть в новом окне"],
    CtxPinToSidebar: ["📌 Pin to sidebar", "📌 Anclar a la barra lateral", "📌 Épingler dans la barre latérale", "📌 An Seitenleiste anheften", "📌 Fixar na barra lateral", "📌 Закрепить на боковой панели"],
    CtxRemoveFromSidebar: ["📌 Remove from sidebar", "📌 Quitar de la barra lateral", "📌 Retirer de la barre latérale", "📌 Von Seitenleiste entfernen", "📌 Remover da barra lateral", "📌 Убрать с боковой панели"],
    CtxExtractWith: ["📦 Extract with...", "📦 Extraer con…", "📦 Extraire avec…", "📦 Entpacken mit…", "📦 Extrair com…", "📦 Извлечь с помощью…"],
    CtxExtractHere: ["📦 Extract here", "📦 Extraer aquí", "📦 Extraire ici", "📦 Hier entpacken", "📦 Extrair aqui", "📦 Извлечь сюда"],
    CtxOpenTerminalHere: ["Open terminal here", "Abrir terminal aquí", "Ouvrir un terminal ici", "Terminal hier öffnen", "Abrir terminal aqui", "Открыть терминал здесь"],
    CtxCompress: ["📦 Compress", "📦 Comprimir", "📦 Compresser", "📦 Komprimieren", "📦 Comprimir", "📦 Сжать"],
    CtxCopy: ["📋 Copy", "📋 Copiar", "📋 Copier", "📋 Kopieren", "📋 Copiar", "📋 Копировать"],
    CtxCut: ["✂️ Cut", "✂️ Cortar", "✂️ Couper", "✂️ Ausschneiden", "✂️ Recortar", "✂️ Вырезать"],
    CtxPaste: ["📋 Paste", "📋 Pegar", "📋 Coller", "📋 Einfügen", "📋 Colar", "📋 Вставить"],
    CtxDelete: ["🗑 Delete", "🗑 Eliminar", "🗑 Supprimer", "🗑 Löschen", "🗑 Excluir", "🗑 Удалить"],
    CtxRename: ["✏️ Rename", "✏️ Renombrar", "✏️ Renommer", "✏️ Umbenennen", "✏️ Renomear", "✏️ Переименовать"],
    CtxNewFolder: ["📁 New folder", "📁 Nueva carpeta", "📁 Nouveau dossier", "📁 Neuer Ordner", "📁 Nova pasta", "📁 Новая папка"],
    CtxNewFile: ["📄 New file", "📄 Nuevo archivo", "📄 Nouveau fichier", "📄 Neue Datei", "📄 Novo arquivo", "📄 Новый файл"],
    CtxBulkRename: ["🔄 Bulk rename", "🔄 Renombrado masivo", "🔄 Renommage en masse", "🔄 Massenumbenennung", "🔄 Renomeação em massa", "🔄 Массовое переименование"],
    CtxSearchContent: ["🔎 Search content", "🔎 Buscar contenido", "🔎 Rechercher du contenu", "🔎 Inhalt durchsuchen", "🔎 Pesquisar conteúdo", "🔎 Поиск по содержимому"],
    CtxCopyPath: ["🔗 Copy path", "🔗 Copiar ruta", "🔗 Copier le chemin", "🔗 Pfad kopieren", "🔗 Copiar caminho", "🔗 Копировать путь"],
    CtxCopyAsPath: ["🔗 Copy as path", "🔗 Copiar como ruta", "🔗 Copier comme chemin", "🔗 Als Pfad kopieren", "🔗 Copiar como caminho", "🔗 Копировать как путь"],
    CtxProperties: ["ℹ️ Properties", "ℹ️ Propiedades", "ℹ️ Propriétés", "ℹ️ Eigenschaften", "ℹ️ Propriedades", "ℹ️ Свойства"],
    CtxColorTags: ["Color Tags", "Etiquetas de color", "Étiquettes de couleur", "Farb-Tags", "Tags de cor", "Цветные метки"],
    CtxTagRed: ["● Red", "● Rojo", "● Rouge", "● Rot", "● Vermelho", "● Красный"],
    CtxTagOrange: ["● Orange", "● Naranja", "● Orange", "● Orange", "● Laranja", "● Оранжевый"],
    CtxTagYellow: ["● Yellow", "● Amarillo", "● Jaune", "● Gelb", "● Amarelo", "● Жёлтый"],
    CtxTagGreen: ["● Green", "● Verde", "● Vert", "● Grün", "● Verde", "● Зелёный"],
    CtxTagBlue: ["● Blue", "● Azul", "● Bleu", "● Blau", "● Azul", "● Синий"],
    CtxTagPurple: ["● Purple", "● Morado", "● Violet", "● Violett", "● Roxo", "● Фиолетовый"],
    CtxTagRemove: ["○ Remove tag", "○ Quitar etiqueta", "○ Retirer l’étiquette", "○ Tag entfernen", "○ Remover tag", "○ Убрать метку"],

    // ── Dialogs ────────────────────────────────────────────────────────────
    RenameTitle: ["Rename", "Renombrar", "Renommer", "Umbenennen", "Renomear", "Переименовать"],
    NewFolderTitle: ["New folder", "Nueva carpeta", "Nouveau dossier", "Neuer Ordner", "Nova pasta", "Новая папка"],
    NewFileTitle: ["New file", "Nuevo archivo", "Nouveau fichier", "Neue Datei", "Novo arquivo", "Новый файл"],
    EnterNamePlaceholder: ["Enter name...", "Escribe un nombre...", "Saisissez un nom...", "Namen eingeben...", "Digite um nome...", "Введите имя..."],
    OkEnter: ["OK (Enter)", "Aceptar (Enter)", "OK (Entrée)", "OK (Eingabe)", "OK (Enter)", "ОК (Enter)"],
    CancelEsc: ["Cancel (Esc)", "Cancelar (Esc)", "Annuler (Échap)", "Abbrechen (Esc)", "Cancelar (Esc)", "Отмена (Esc)"],
    CreateEnter: ["Create (Enter)", "Crear (Enter)", "Créer (Entrée)", "Erstellen (Eingabe)", "Criar (Enter)", "Создать (Enter)"],
    BulkRenameTitle: ["Bulk Rename (find)", "Renombrado masivo (buscar)", "Renommage en masse (rechercher)", "Massenumbenennung (suchen)", "Renomeação em massa (localizar)", "Массовое переименование (найти)"],
    PatternPlaceholder: ["Pattern...", "Patrón...", "Motif...", "Muster...", "Padrão...", "Шаблон..."],
    RenameEnter: ["Rename (Enter)", "Renombrar (Enter)", "Renommer (Entrée)", "Umbenennen (Eingabe)", "Renomear (Enter)", "Переименовать (Enter)"],
    SearchTextPlaceholder: ["Search text...", "Buscar texto...", "Rechercher du texte...", "Text suchen...", "Pesquisar texto...", "Поиск текста..."],
    SearchContentTitle: ["Search content", "Buscar contenido", "Rechercher du contenu", "Inhalt durchsuchen", "Pesquisar conteúdo", "Поиск по содержимому"],
    SearchEnter: ["Search (Enter)", "Buscar (Enter)", "Rechercher (Entrée)", "Suchen (Eingabe)", "Pesquisar (Enter)", "Искать (Enter)"],
    Working: ["Working...", "Trabajando...", "En cours...", "Wird bearbeitet...", "Trabalhando...", "Выполняется..."],

    // ── Preview ────────────────────────────────────────────────────────────
    PreviewTitle: ["Preview (Space)", "Vista previa (Space)", "Aperçu (Espace)", "Vorschau (Leertaste)", "Visualização (Espaço)", "Предпросмотр (Пробел)"],
    PreviewLoading: ["Loading preview...", "Cargando vista previa…", "Chargement de l’aperçu…", "Vorschau wird geladen…", "Carregando visualização…", "Загрузка предпросмотра…"],
    PreviewLoadFailed: ["Could not load preview", "No se pudo cargar la vista previa", "Impossible de charger l’aperçu", "Vorschau konnte nicht geladen werden", "Não foi possível carregar a visualização", "Не удалось загрузить предпросмотр"],
    PreviewPdfRendering: ["Rendering PDF page...", "Renderizando página del PDF…", "Rendu de la page PDF…", "PDF-Seite wird gerendert…", "Renderizando página do PDF…", "Отрисовка страницы PDF…"],
    PreviewPdfFailed: ["Could not render PDF", "No se pudo renderizar el PDF", "Impossible de rendre le PDF", "PDF konnte nicht gerendert werden", "Não foi possível renderizar o PDF", "Не удалось отрисовать PDF"],
    PreviewPrevious: ["← Previous", "← Anterior", "← Précédent", "← Zurück", "← Anterior", "← Назад"],
    PreviewNext: ["Next →", "Siguiente →", "Suivant →", "Weiter →", "Próximo →", "Далее →"],
    PreviewPageOf: ["Page {0} of {1}", "Página {0} de {1}", "Page {0} sur {1}", "Seite {0} von {1}", "Página {0} de {1}", "Страница {0} из {1}"],
    PreviewFolder: ["📁 Folder", "📁 Carpeta", "📁 Dossier", "📁 Ordner", "📁 Pasta", "📁 Папка"],
    PreviewItemsCount: ["{0} items", "{0} elementos", "{0} éléments", "{0} Elemente", "{0} itens", "Элементов: {0}"],
    PreviewSize: ["Size: {0}", "Tamaño: {0}", "Taille : {0}", "Größe: {0}", "Tamanho: {0}", "Размер: {0}"],
    PreviewBinary: ["📄 Binary file", "📄 Archivo binario", "📄 Fichier binaire", "📄 Binärdatei", "📄 Arquivo binário", "📄 Двоичный файл"],
    PreviewType: ["Type: {0}", "Tipo: {0}", "Type : {0}", "Typ: {0}", "Tipo: {0}", "Тип: {0}"],
    PreviewError: ["Error: {0}", "Error: {0}", "Erreur : {0}", "Fehler: {0}", "Erro: {0}", "Ошибка: {0}"],
    PreviewSelectFile: ["Select a file to preview", "Selecciona un archivo para previsualizar", "Sélectionnez un fichier à prévisualiser", "Datei zum Anzeigen auswählen", "Selecione um arquivo para visualizar", "Выберите файл для предпросмотра"],
    PreviewSelectFileSpace: ["Select a file or press Space to preview", "Selecciona un archivo o presiona Space para previsualizar", "Sélectionnez un fichier ou appuyez sur Espace pour prévisualiser", "Datei auswählen oder Leertaste für die Vorschau drücken", "Selecione um arquivo ou pressione Espaço para visualizar", "Выберите файл или нажмите Пробел для предпросмотра"],

    // ── Drag overlays ──────────────────────────────────────────────────────
    DragBadgeCopy: ["Copy", "Copiar", "Copier", "Kopieren", "Copiar", "Копировать"],
    DragBadgeMove: ["Move", "Mover", "Déplacer", "Verschieben", "Mover", "Переместить"],
    DragBadgePin: ["Pin to sidebar", "Anclar a la barra lateral", "Épingler dans la barre latérale", "An Seitenleiste anheften", "Fixar na barra lateral", "Закрепить на боковой панели"],
    DragItemsBadge: ["📄 {0} items", "📄 {0} elementos", "📄 {0} éléments", "📄 {0} Elemente", "📄 {0} itens", "📄 Элементов: {0}"],

    // ── Status messages: files/clipboard/delete ────────────────────────────
    StatusCopyCutUnavailableZip: ["Copy/Cut not available inside a ZIP archive", "Copiar/Cortar no está disponible dentro de un ZIP", "Copier/Couper indisponible dans une archive ZIP", "Kopieren/Ausschneiden in einem ZIP-Archiv nicht verfügbar", "Copiar/Recortar não disponível dentro de um ZIP", "Копирование/вырезание недоступно внутри ZIP-архива"],
    StatusSelectItemFirst: ["Select an item first", "Selecciona primero un elemento", "Sélectionnez d’abord un élément", "Wähle zuerst ein Element aus", "Selecione um item primeiro", "Сначала выберите элемент"],
    StatusCutItems: ["Cut {0} items", "{0} elementos cortados", "{0} éléments coupés", "{0} Elemente ausgeschnitten", "{0} itens recortados", "Вырезано элементов: {0}"],
    StatusCopiedItems: ["Copied {0} items", "{0} elementos copiados", "{0} éléments copiés", "{0} Elemente kopiert", "{0} itens copiados", "Скопировано элементов: {0}"],
    StatusCannotPasteZip: ["Cannot paste inside a ZIP archive", "No se puede pegar dentro de un ZIP", "Impossible de coller dans une archive ZIP", "Einfügen in einem ZIP-Archiv nicht möglich", "Não é possível colar dentro de um ZIP", "Вставка внутрь ZIP-архива невозможна"],
    StatusClipboardEmpty: ["Clipboard is empty", "El portapapeles está vacío", "Le presse-papiers est vide", "Die Zwischenablage ist leer", "A área de transferência está vazia", "Буфер обмена пуст"],
    StatusNoPortablePaste: ["No portable folder available to paste into", "No hay carpeta portátil disponible para pegar", "Aucun dossier portable disponible pour le collage", "Kein tragbarer Ordner zum Einfügen verfügbar", "Nenhuma pasta portátil disponível para colar", "Нет доступной портативной папки для вставки"],
    StatusAlreadyInFolder: ["Items are already in this folder", "Los elementos ya están en esta carpeta", "Les éléments sont déjà dans ce dossier", "Die Elemente befinden sich bereits in diesem Ordner", "Os itens já estão nesta pasta", "Элементы уже находятся в этой папке"],
    StatusMovingItems: ["Moving {0} items...", "Moviendo {0} elementos…", "Déplacement de {0} éléments…", "{0} Elemente werden verschoben…", "Movendo {0} itens…", "Перемещение элементов: {0}…"],
    StatusCopyingItems: ["Copying {0} items...", "Copiando {0} elementos…", "Copie de {0} éléments…", "{0} Elemente werden kopiert…", "Copiando {0} itens…", "Копирование элементов: {0}…"],
    StatusMovedItems: ["Moved {0} items", "{0} elementos movidos", "{0} éléments déplacés", "{0} Elemente verschoben", "{0} itens movidos", "Перемещено элементов: {0}"],
    StatusOperationFailed: ["Operation failed: {0}", "La operación falló: {0}", "Échec de l’opération : {0}", "Vorgang fehlgeschlagen: {0}", "A operação falhou: {0}", "Операция не выполнена: {0}"],
    StatusDeleteUnavailableZip: ["Delete is not available inside a ZIP archive", "Eliminar no está disponible dentro de un ZIP", "La suppression n’est pas disponible dans une archive ZIP", "Löschen ist in einem ZIP-Archiv nicht verfügbar", "Excluir não está disponível dentro de um ZIP", "Удаление недоступно внутри ZIP-архива"],
    StatusDeletingItems: ["Deleting {0} item(s)...", "Eliminando {0} elemento(s)…", "Suppression de {0} élément(s)…", "{0} Element(e) werden gelöscht…", "Excluindo {0} item(ns)…", "Удаление элементов: {0}…"],
    StatusDeletedItems: ["Deleted {0} item(s)", "{0} elemento(s) eliminado(s)", "{0} élément(s) supprimé(s)", "{0} Element(e) gelöscht", "{0} item(ns) excluído(s)", "Удалено элементов: {0}"],
    StatusDeleteFailed: ["Delete failed: {0}", "Error al eliminar: {0}", "Échec de la suppression : {0}", "Löschen fehlgeschlagen: {0}", "Falha ao excluir: {0}", "Ошибка удаления: {0}"],
    StatusPortableDeviceError: ["Portable device error: {0}", "Error del dispositivo portátil: {0}", "Erreur de l’appareil portable : {0}", "Fehler beim tragbaren Gerät: {0}", "Erro do dispositivo portátil: {0}", "Ошибка портативного устройства: {0}"],
    StatusOpeningPath: ["Opening {0}", "Abriendo {0}", "Ouverture de {0}", "{0} wird geöffnet", "Abrindo {0}", "Открытие {0}"],
    StatusOpenedPath: ["Opened {0}", "{0} abierto", "{0} ouvert", "{0} geöffnet", "{0} aberto", "Открыто: {0}"],
    StatusFailedOpenFile: ["Failed to open file: {0}", "No se pudo abrir el archivo: {0}", "Impossible d’ouvrir le fichier : {0}", "Datei konnte nicht geöffnet werden: {0}", "Falha ao abrir o arquivo: {0}", "Не удалось открыть файл: {0}"],
    StatusPortableItemUnavailable: ["Portable item is no longer available", "El elemento portátil ya no está disponible", "L’élément portable n’est plus disponible", "Das portable Element ist nicht mehr verfügbar", "O item portátil não está mais disponível", "Портативный элемент больше недоступен"],
    StatusCopyingFromDevice: ["Copying {0} from portable device...", "Copiando {0} desde el dispositivo portátil…", "Copie de {0} depuis l’appareil portable…", "{0} wird vom tragbaren Gerät kopiert…", "Copiando {0} do dispositivo portátil…", "Копирование {0} с портативного устройства…"],
    StatusCouldNotOpenFromDevice: ["Could not open file from device: {0}", "No se pudo abrir el archivo del dispositivo: {0}", "Impossible d’ouvrir le fichier depuis l’appareil : {0}", "Datei konnte nicht vom Gerät geöffnet werden: {0}", "Não foi possível abrir o arquivo do dispositivo: {0}", "Не удалось открыть файл с устройства: {0}"],
    StatusPortableFolderUnavailable: ["Portable folder is no longer available", "La carpeta portátil ya no está disponible", "Le dossier portable n’est plus disponible", "Der portable Ordner ist nicht mehr verfügbar", "A pasta portátil não está mais disponível", "Портативная папка больше недоступна"],
    StatusOpeningProperties: ["Opening properties for {0}...", "Abriendo propiedades de {0}…", "Ouverture des propriétés de {0}…", "Eigenschaften für {0} werden geöffnet…", "Abrindo propriedades de {0}…", "Открытие свойств для {0}…"],
    StatusPropertiesOpened: ["Properties opened for {0}", "Propiedades abiertas para {0}", "Propriétés ouvertes pour {0}", "Eigenschaften für {0} geöffnet", "Propriedades abertas para {0}", "Свойства открыты для {0}"],
    StatusCouldNotOpenProperties: ["Could not open properties: {0}", "No se pudieron abrir las propiedades: {0}", "Impossible d’ouvrir les propriétés : {0}", "Eigenschaften konnten nicht geöffnet werden: {0}", "Não foi possível abrir as propriedades: {0}", "Не удалось открыть свойства: {0}"],
    StatusChooseAppFor: ["Choose an app for {0}", "Elige una app para {0}", "Choisissez une application pour {0}", "App für {0} auswählen", "Escolha um app para {0}", "Выберите приложение для {0}"],
    StatusOpenWithLaunched: ["Open with dialog launched", "Diálogo Abrir con lanzado", "Boîte de dialogue Ouvrir avec lancée", "Dialog „Öffnen mit“ gestartet", "Diálogo Abrir com iniciado", "Открыто окно «Открыть с помощью»"],
    StatusOpenWithFailed: ["Open with failed: {0}", "Error en Abrir con: {0}", "Échec d’Ouvrir avec : {0}", "„Öffnen mit“ fehlgeschlagen: {0}", "Falha em Abrir com: {0}", "Ошибка «Открыть с помощью»: {0}"],

    // ── Status messages: compression/extract ───────────────────────────────
    StatusCompressionInProgress: ["A compression is already in progress", "Ya hay una compresión en curso", "Une compression est déjà en cours", "Eine Komprimierung läuft bereits", "Já existe uma compactação em andamento", "Сжатие уже выполняется"],
    StatusCompressUnavailablePortable: ["Compress is not available on portable devices", "Compress no está disponible en dispositivos portátiles", "Compress n’est pas disponible sur les appareils portables", "Compress ist auf tragbaren Geräten nicht verfügbar", "Compress não está disponível em dispositivos portáteis", "Compress недоступен на портативных устройствах"],
    StatusCompressUnavailableZip: ["Compress is not available inside a ZIP archive", "Compress no está disponible dentro de un ZIP", "Compress n’est pas disponible dans une archive ZIP", "Compress ist in einem ZIP-Archiv nicht verfügbar", "Compress não está disponível dentro de um ZIP", "Compress недоступен внутри ZIP-архива"],
    StatusSelectItemsLeft: ["Select items in the left pane to compress", "Selecciona elementos en el panel izquierdo para comprimir", "Sélectionnez des éléments dans le volet gauche à compresser", "Wähle Elemente im linken Bereich zum Komprimieren aus", "Selecione itens no painel esquerdo para compactar", "Выберите элементы в левой панели для сжатия"],
    StatusSelectItemsCompress: ["Select one or more items to compress", "Selecciona uno o más elementos para comprimir", "Sélectionnez un ou plusieurs éléments à compresser", "Wähle ein oder mehrere Elemente zum Komprimieren aus", "Selecione um ou mais itens para compactar", "Выберите один или несколько элементов для сжатия"],
    StatusCurrentFolderUnavailable: ["Current folder is not available", "La carpeta actual no está disponible", "Le dossier actuel n’est pas disponible", "Der aktuelle Ordner ist nicht verfügbar", "A pasta atual não está disponível", "Текущая папка недоступна"],
    StatusCompressingItemsAs: ["Compressing {0} item(s) as {1}...", "Comprimiendo {0} elemento(s) como {1}…", "Compression de {0} élément(s) en {1}…", "{0} Element(e) werden als {1} komprimiert…", "Compactando {0} item(ns) como {1}…", "Сжатие элементов ({0}) в {1}…"],
    StatusCompressedTo: ["Compressed to {0}", "Comprimido en {0}", "Compressé dans {0}", "Komprimiert als {0}", "Compactado em {0}", "Сжато в {0}"],
    StatusCompressFailed: ["Compress failed: {0}", "Error al comprimir: {0}", "Échec de la compression : {0}", "Komprimieren fehlgeschlagen: {0}", "Falha ao compactar: {0}", "Ошибка сжатия: {0}"],
    StatusExtracting: ["Extracting {0}...", "Extrayendo {0}…", "Extraction de {0}…", "{0} wird entpackt…", "Extraindo {0}…", "Извлечение {0}…"],
    StatusExtractedTo: ["Extracted to {0}", "Extraído en {0}", "Extrait dans {0}", "Entpackt nach {0}", "Extraído em {0}", "Извлечено в {0}"],
    StatusArchiveOpened: ["Archive opened with its associated application", "Archivo abierto con su aplicación asociada", "Archive ouvert avec son application associée", "Archiv mit der zugeordneten Anwendung geöffnet", "Arquivo aberto com o aplicativo associado", "Архив открыт связанным приложением"],
    StatusExtractFailed: ["Extract failed: {0}", "Error al extraer: {0}", "Échec de l’extraction : {0}", "Entpacken fehlgeschlagen: {0}", "Falha ao extrair: {0}", "Ошибка извлечения: {0}"],
    StatusExtractUnavailablePortable: ["Extract is not available on portable devices yet", "Extraer aún no está disponible en dispositivos portátiles", "L’extraction n’est pas encore disponible sur les appareils portables", "Entpacken ist auf tragbaren Geräten noch nicht verfügbar", "Extrair ainda não está disponível em dispositivos portáteis", "Извлечение пока недоступно на портативных устройствах"],
    StatusSelectZipToExtract: ["Select a .zip archive or a file inside a ZIP to extract", "Selecciona un archivo .zip o un archivo dentro de un ZIP para extraer", "Sélectionnez une archive .zip ou un fichier dans un ZIP à extraire", "Wähle ein .zip-Archiv oder eine Datei in einem ZIP zum Entpacken aus", "Selecione um arquivo .zip ou um arquivo dentro de um ZIP para extrair", "Выберите .zip-архив или файл внутри ZIP для извлечения"],
    StatusExtractedFilesTo: ["Extracted {0} file(s) to {1}", "{0} archivo(s) extraído(s) en {1}", "{0} fichier(s) extrait(s) dans {1}", "{0} Datei(en) entpackt nach {1}", "{0} arquivo(s) extraído(s) em {1}", "Извлечено файлов ({0}) в {1}"],

    // ── Status messages: rename/create/bulk/content search ─────────────────
    StatusRenameUnavailableZip: ["Rename is not available inside a ZIP archive", "Renombrar no está disponible dentro de un ZIP", "Le renommage n’est pas disponible dans une archive ZIP", "Umbenennen ist in einem ZIP-Archiv nicht verfügbar", "Renomear não está disponível dentro de um ZIP", "Переименование недоступно внутри ZIP-архива"],
    StatusRenameInvalidName: ["Rename failed: invalid name", "Error al renombrar: nombre no válido", "Échec du renommage : nom invalide", "Umbenennen fehlgeschlagen: ungültiger Name", "Falha ao renomear: nome inválido", "Ошибка переименования: недопустимое имя"],
    StatusRenamingEntry: ["Renaming {0}...", "Renombrando {0}…", "Renommage de {0}…", "{0} wird umbenannt…", "Renomeando {0}…", "Переименование {0}…"],
    StatusRenamedTo: ["Renamed to {0}", "Renombrado a {0}", "Renommé en {0}", "Umbenannt in {0}", "Renomeado para {0}", "Переименовано в {0}"],
    StatusRenamed: ["Renamed", "Renombrado", "Renommé", "Umbenannt", "Renomeado", "Переименовано"],
    StatusNewFilesPortable: ["New files are not supported on portable devices", "Los archivos nuevos no están soportados en dispositivos portátiles", "Les nouveaux fichiers ne sont pas pris en charge sur les appareils portables", "Neue Dateien werden auf tragbaren Geräten nicht unterstützt", "Novos arquivos não são compatíveis com dispositivos portáteis", "Создание новых файлов не поддерживается на портативных устройствах"],
    StatusNoPortableFolder: ["No portable folder available", "No hay carpeta portátil disponible", "Aucun dossier portable disponible", "Kein tragbarer Ordner verfügbar", "Nenhuma pasta portátil disponível", "Нет доступной портативной папки"],
    StatusCreateInvalidName: ["Create failed: invalid name", "Error al crear: nombre no válido", "Échec de la création : nom invalide", "Erstellen fehlgeschlagen: ungültiger Name", "Falha ao criar: nome inválido", "Ошибка создания: недопустимое имя"],
    StatusCreatingFolder: ["Creating folder {0}...", "Creando carpeta {0}…", "Création du dossier {0}…", "Ordner {0} wird erstellt…", "Criando pasta {0}…", "Создание папки {0}…"],
    StatusCreatedFolder: ["Created folder {0}", "Carpeta {0} creada", "Dossier {0} créé", "Ordner {0} erstellt", "Pasta {0} criada", "Папка {0} создана"],
    StatusCannotCreateZip: ["Cannot create items inside a ZIP archive", "No se pueden crear elementos dentro de un ZIP", "Impossible de créer des éléments dans une archive ZIP", "Elemente können nicht in einem ZIP-Archiv erstellt werden", "Não é possível criar itens dentro de um ZIP", "Нельзя создавать элементы внутри ZIP-архива"],
    StatusCreatedName: ["Created {0}", "Creado {0}", "Créé {0}", "{0} erstellt", "Criado {0}", "Создано: {0}"],
    StatusUndo: ["Undo", "Deshacer", "Annuler", "Rückgängig", "Desfazer", "Отменить"],
    StatusRedo: ["Redo", "Rehacer", "Rétablir", "Wiederholen", "Refazer", "Повторить"],
    StatusRenamedFiles: ["Renamed {0} files", "{0} archivos renombrados", "{0} fichiers renommés", "{0} Dateien umbenannt", "{0} arquivos renomeados", "Переименовано файлов: {0}"],
    StatusContentSearchPortable: ["Content search is not available on portable devices yet", "La búsqueda de contenido aún no está disponible en dispositivos portátiles", "La recherche de contenu n’est pas encore disponible sur les appareils portables", "Inhaltssuche ist auf tragbaren Geräten noch nicht verfügbar", "A pesquisa de conteúdo ainda não está disponível em dispositivos portáteis", "Поиск по содержимому пока недоступен на портативных устройствах"],
    StatusContentSearchUnavailablePortable: ["Content search is not available on portable devices", "La búsqueda de contenido no está disponible en dispositivos portátiles", "La recherche de contenu n’est pas disponible sur les appareils portables", "Inhaltssuche ist auf tragbaren Geräten nicht verfügbar", "A pesquisa de conteúdo não está disponível em dispositivos portáteis", "Поиск по содержимому недоступен на портативных устройствах"],
    StatusContentSearchZip: ["Content search is not available inside a ZIP archive", "La búsqueda de contenido no está disponible dentro de un ZIP", "La recherche de contenu n’est pas disponible dans une archive ZIP", "Inhaltssuche ist in einem ZIP-Archiv nicht verfügbar", "A pesquisa de conteúdo não está disponível dentro de um ZIP", "Поиск по содержимому недоступен внутри ZIP-архива"],
    StatusFoundFiles: ["Found {0} files", "{0} archivos encontrados", "{0} fichiers trouvés", "{0} Dateien gefunden", "{0} arquivos encontrados", "Найдено файлов: {0}"],
    StatusAddressCopied: ["Address copied", "Dirección copiada", "Adresse copiée", "Adresse kopiert", "Endereço copiado", "Адрес скопирован"],
    StatusAddressCut: ["Address cut", "Dirección cortada", "Adresse coupée", "Adresse ausgeschnitten", "Endereço recortado", "Адрес вырезан"],
    StatusDropItemsOntoFolder: ["Drop items onto a folder, a sidebar favorite, or an empty area of a pane", "Suelta los elementos sobre una carpeta, un favorito de la barra lateral o un área vacía de un panel", "Déposez les éléments sur un dossier, un favori de la barre latérale ou une zone vide d’un volet", "Elemente auf einen Ordner, einen Seitenleisten-Favoriten oder eine leere Bereichsfläche ziehen", "Solte os itens sobre uma pasta, um favorito da barra lateral ou uma área vazia de um painel", "Перетащите элементы на папку, избранное или пустую область панели"],
    StatusSelectedItems: ["Selected {0} items", "{0} elementos seleccionados", "{0} éléments sélectionnés", "{0} Elemente ausgewählt", "{0} itens selecionados", "Выбрано элементов: {0}"],
    StatusSelectionCleared: ["Selection cleared", "Selección borrada", "Sélection effacée", "Auswahl aufgehoben", "Seleção limpa", "Выделение снято"],
    StatusDragCancelled: ["Drag cancelled", "Arrastre cancelado", "Glisser-déposer annulé", "Ziehen abgebrochen", "Arrasto cancelado", "Перетаскивание отменено"],
    StatusZipError: ["ZIP error: {0}", "Error de ZIP: {0}", "Erreur ZIP : {0}", "ZIP-Fehler: {0}", "Erro de ZIP: {0}", "Ошибка ZIP: {0}"],
    StatusPathNotFound: ["Path not found: {0}", "Ruta no encontrada: {0}", "Chemin introuvable : {0}", "Pfad nicht gefunden: {0}", "Caminho não encontrado: {0}", "Путь не найден: {0}"],
    StatusCouldNotOpenDevice: ["Could not open device: {0}", "No se pudo abrir el dispositivo: {0}", "Impossible d’ouvrir l’appareil : {0}", "Gerät konnte nicht geöffnet werden: {0}", "Não foi possível abrir o dispositivo: {0}", "Не удалось открыть устройство: {0}"],
    StatusOpenWithUnavailablePortable: ["Open with is not available on portable devices yet", "Abrir con aún no está disponible en dispositivos portátiles", "Ouvrir avec n’est pas encore disponible sur les appareils portables", "Öffnen mit ist auf tragbaren Geräten noch nicht verfügbar", "Abrir com ainda não está disponível em dispositivos portáteis", "«Открыть с помощью» пока недоступно на портативных устройствах"],
    StatusOpenWithUnavailableZip: ["Open with is not available inside a ZIP archive", "Abrir con no está disponible dentro de un ZIP", "Ouvrir avec n’est pas disponible dans une archive ZIP", "Öffnen mit ist in einem ZIP-Archiv nicht verfügbar", "Abrir com não está disponível dentro de um ZIP", "«Открыть с помощью» недоступно внутри ZIP-архива"],
    StatusCouldNotOpenPath: ["Could not open {0}: {1}", "No se pudo abrir {0}: {1}", "Impossible d’ouvrir {0} : {1}", "{0} konnte nicht geöffnet werden: {1}", "Não foi possível abrir {0}: {1}", "Не удалось открыть {0}: {1}"],
    StatusNoFolderForTerminal: ["There is no folder available to open a terminal", "No hay carpeta disponible para abrir una terminal", "Aucun dossier disponible pour ouvrir un terminal", "Kein Ordner zum Öffnen eines Terminals verfügbar", "Não há pasta disponível para abrir um terminal", "Нет доступной папки для открытия терминала"],
    StatusCopiedPath: ["Copied path: {0}", "Ruta copiada: {0}", "Chemin copié : {0}", "Pfad kopiert: {0}", "Caminho copiado: {0}", "Путь скопирован: {0}"],
    StatusNewFolderUnavailableZip: ["New folder is not available inside a ZIP archive", "Nueva carpeta no está disponible dentro de un ZIP", "Nouveau dossier n’est pas disponible dans une archive ZIP", "Neuer Ordner ist in einem ZIP-Archiv nicht verfügbar", "Nova pasta não está disponível dentro de um ZIP", "Создание папки недоступно внутри ZIP-архива"],
    StatusNewFileUnavailableZip: ["New file is not available inside a ZIP archive", "Nuevo archivo no está disponible dentro de un ZIP", "Nouveau fichier n’est pas disponible dans une archive ZIP", "Neue Datei ist in einem ZIP-Archiv nicht verfügbar", "Novo arquivo não está disponível dentro de um ZIP", "Создание файла недоступно внутри ZIP-архива"],
    StatusBulkRenameUnavailablePortable: ["Bulk rename is not available on portable devices", "El renombrado masivo no está disponible en dispositivos portátiles", "Le renommage en masse n’est pas disponible sur les appareils portables", "Massenumbenennung ist auf tragbaren Geräten nicht verfügbar", "A renomeação em massa não está disponível em dispositivos portáteis", "Массовое переименование недоступно на портативных устройствах"],
    StatusBulkRenameUnavailableZip: ["Bulk rename is not available inside a ZIP archive", "El renombrado masivo no está disponible dentro de un ZIP", "Le renommage en masse n’est pas disponible dans une archive ZIP", "Massenumbenennung ist in einem ZIP-Archiv nicht verfügbar", "A renomeação em massa não está disponível dentro de um ZIP", "Массовое переименование недоступно внутри ZIP-архива"],
    StatusPathNotAvailable: ["Path not available: {0}", "Ruta no disponible: {0}", "Chemin indisponible : {0}", "Pfad nicht verfügbar: {0}", "Caminho indisponível: {0}", "Путь недоступен: {0}"],
    StatusCouldNotOpenNewWindow: ["Could not open a new window: {0}", "No se pudo abrir una ventana nueva: {0}", "Impossible d’ouvrir une nouvelle fenêtre : {0}", "Neues Fenster konnte nicht geöffnet werden: {0}", "Não foi possível abrir uma nova janela: {0}", "Не удалось открыть новое окно: {0}"],
    StatusRemovedFromSidebar: ["Removed {0} from sidebar", "{0} quitado de la barra lateral", "{0} retiré de la barre latérale", "{0} von der Seitenleiste entfernt", "{0} removido da barra lateral", "Убрано с боковой панели: {0}"],
    StatusRefreshed: ["Refreshed", "Actualizado", "Actualisé", "Aktualisiert", "Atualizado", "Обновлено"],
    StatusSortedAscending: ["Sorted ascending", "Orden ascendente", "Tri croissant", "Aufsteigend sortiert", "Ordenado crescente", "Сортировка по возрастанию"],
    StatusSortedDescending: ["Sorted descending", "Orden descendente", "Tri décroissant", "Absteigend sortiert", "Ordenado decrescente", "Сортировка по убыванию"],
    StatusOnlyFoldersPinned: ["Only folders can be pinned to the sidebar", "Solo se pueden anclar carpetas a la barra lateral", "Seuls les dossiers peuvent être épinglés dans la barre latérale", "Nur Ordner können an die Seitenleiste angeheftet werden", "Somente pastas podem ser fixadas na barra lateral", "На боковую панель можно закреплять только папки"],
    StatusPinnedToSidebar: ["Pinned {0} to sidebar", "{0} anclado a la barra lateral", "{0} épinglé dans la barre latérale", "{0} an die Seitenleiste angeheftet", "{0} fixado na barra lateral", "Закреплено на боковой панели: {0}"],
    StatusSidebarPositionUpdated: ["Sidebar position updated", "Posición en la barra lateral actualizada", "Position dans la barre latérale mise à jour", "Position in der Seitenleiste aktualisiert", "Posição na barra lateral atualizada", "Позиция на боковой панели обновлена"],
    StatusCouldNotStartDragNoWindow: ["Could not start drag: no window", "No se pudo iniciar el arrastre: sin ventana", "Impossible de démarrer le glisser : aucune fenêtre", "Ziehen konnte nicht gestartet werden: kein Fenster", "Não foi possível iniciar o arrasto: sem janela", "Не удалось начать перетаскивание: нет окна"],
    StatusItemsNoLongerAvailable: ["Items are no longer available", "Los elementos ya no están disponibles", "Les éléments ne sont plus disponibles", "Die Elemente sind nicht mehr verfügbar", "Os itens não estão mais disponíveis", "Элементы больше недоступны"],
    StatusCouldNotStartDrag: ["Could not start drag", "No se pudo iniciar el arrastre", "Impossible de démarrer le glisser", "Ziehen konnte nicht gestartet werden", "Não foi possível iniciar o arrasto", "Не удалось начать перетаскивание"],
    StatusDraggingItems: ["Dragging {0} item(s)...", "Arrastrando {0} elemento(s)…", "Glisser de {0} élément(s)…", "{0} Element(e) werden gezogen…", "Arrastando {0} item(ns)…", "Перетаскивание элементов: {0}…"],
    StatusMovedItemsCount: ["Moved {0} item(s)", "{0} elemento(s) movido(s)", "{0} élément(s) déplacé(s)", "{0} Element(e) verschoben", "{0} item(ns) movido(s)", "Перемещено элементов: {0}"],
    StatusDropCompleted: ["Drop completed ({0} item(s))", "Soltado completado ({0} elemento(s))", "Dépôt terminé ({0} élément(s))", "Ablegen abgeschlossen ({0} Element(e))", "Soltar concluído ({0} item(ns))", "Перетаскивание завершено (элементов: {0})"],
    StatusDragFailed: ["Drag failed: {0}", "Error en el arrastre: {0}", "Échec du glisser : {0}", "Ziehen fehlgeschlagen: {0}", "Falha no arrasto: {0}", "Ошибка перетаскивания: {0}"],
    StatusInvalidDropTarget: ["Invalid drop target", "Destino de soltado no válido", "Cible de dépôt invalide", "Ungültiges Ablegeziel", "Destino de soltura inválido", "Недопустимая цель перетаскивания"],
    StatusDropTargetNotFolder: ["Drop target is not a folder", "El destino no es una carpeta", "La cible du dépôt n’est pas un dossier", "Das Ablegeziel ist kein Ordner", "O destino não é uma pasta", "Цель перетаскивания не является папкой"],
    StatusNothingToDrop: ["Nothing to drop", "Nada que soltar", "Rien à déposer", "Nichts zum Ablegen", "Nada para soltar", "Нечего перетаскивать"],
    StatusMovingTo: ["Moving {0} item(s) to {1}...", "Moviendo {0} elemento(s) a {1}…", "Déplacement de {0} élément(s) vers {1}…", "{0} Element(e) werden nach {1} verschoben…", "Movendo {0} item(ns) para {1}…", "Перемещение элементов ({0}) в {1}…"],
    StatusCopyingTo: ["Copying {0} item(s) to {1}...", "Copiando {0} elemento(s) a {1}…", "Copie de {0} élément(s) vers {1}…", "{0} Element(e) werden nach {1} kopiert…", "Copiando {0} item(ns) para {1}…", "Копирование элементов ({0}) в {1}…"],
    StatusMovedTo: ["Moved {0} item(s) to {1}", "{0} elemento(s) movido(s) a {1}", "{0} élément(s) déplacé(s) vers {1}", "{0} Element(e) nach {1} verschoben", "{0} item(ns) movido(s) para {1}", "Перемещено элементов ({0}) в {1}"],
    StatusCopiedTo: ["Copied {0} item(s) to {1}", "{0} elemento(s) copiado(s) a {1}", "{0} élément(s) copié(s) vers {1}", "{0} Element(e) nach {1} kopiert", "{0} item(ns) copiado(s) para {1}", "Скопировано элементов ({0}) в {1}"],
    StatusDropFilesOnto: ["Drop files onto a folder, the sidebar, or an empty area of a pane", "Suelta archivos sobre una carpeta, la barra lateral o un área vacía de un panel", "Déposez des fichiers sur un dossier, la barre latérale ou une zone vide d’un volet", "Dateien auf einen Ordner, die Seitenleiste oder eine leere Bereichsfläche ziehen", "Solte arquivos sobre uma pasta, a barra lateral ou uma área vazia de um painel", "Перетащите файлы на папку, боковую панель или пустую область панели"],

    // ── Drives ─────────────────────────────────────────────────────────────
    DriveRemovable: ["Removable Disk", "Disco extraíble", "Disque amovible", "Wechseldatenträger", "Disco removível", "Съёмный диск"],
    DriveLocal: ["Local Disk", "Disco local", "Disque local", "Lokaler Datenträger", "Disco local", "Локальный диск"],
    DriveNetwork: ["Network Drive", "Unidad de red", "Lecteur réseau", "Netzlaufwerk", "Unidade de rede", "Сетевой диск"],
    DriveCd: ["CD Drive", "Unidad de CD", "Lecteur CD", "CD-Laufwerk", "Unidade de CD", "Дисковод CD"],
    DriveDisk: ["Disk", "Disco", "Disque", "Datenträger", "Disco", "Диск"],
    DriveCapacity: ["{0} free of {1}", "{0} libres de {1}", "{0} libres sur {1}", "{0} frei von {1}", "{0} livres de {1}", "Свободно {0} из {1}"],

    StatusRenameFailed: ["Rename failed: {0}", "Error al renombrar: {0}", "Échec du renommage : {0}", "Umbenennen fehlgeschlagen: {0}", "Falha ao renomear: {0}", "Ошибка переименования: {0}"],
    StatusCreateFailed: ["Create failed: {0}", "Error al crear: {0}", "Échec de la création : {0}", "Erstellen fehlgeschlagen: {0}", "Falha ao criar: {0}", "Ошибка создания: {0}"],
    CompressWait: ["Please wait...", "Espera un momento…", "Veuillez patienter…", "Bitte warten…", "Aguarde…", "Пожалуйста, подождите…"],

    StatusOpenedIn: ["Opened {0} in {1}", "{0} abierto en {1}", "{0} ouvert dans {1}", "{0} in {1} geöffnet", "{0} aberto em {1}", "{0} открыто в {1}"],
    StatusOpenedInNewWindow: ["Opened {0} in a new window", "{0} abierto en una ventana nueva", "{0} ouvert dans une nouvelle fenêtre", "{0} in einem neuen Fenster geöffnet", "{0} aberto em uma nova janela", "{0} открыто в новом окне"],
    StatusDropSidebarFolder: [
        "Drop onto a folder in the sidebar, or drop a single folder to pin it",
        "Suelta sobre una carpeta de la barra lateral, o suelta una sola carpeta para anclarla",
        "Déposez sur un dossier de la barre latérale, ou déposez un seul dossier pour l’épingler",
        "Auf einen Ordner in der Seitenleiste ziehen oder einen einzelnen Ordner zum Anheften ablegen",
        "Solte sobre uma pasta na barra lateral, ou solte uma única pasta para fixá-la",
        "Перетащите на папку в боковой панели или одну папку для закрепления"
    ],
    PreviewPortableError: ["Portable file: {0}", "Archivo portátil: {0}", "Fichier portable : {0}", "Portable Datei: {0}", "Arquivo portátil: {0}", "Портативный файл: {0}"],
    PreviewPdfError: ["PDF: {0}", "PDF: {0}", "PDF : {0}", "PDF: {0}", "PDF: {0}", "PDF: {0}"],

    StatusSortedBy: ["Sorted by {0} ({1})", "Ordenado por {0} ({1})", "Trié par {0} ({1})", "Sortiert nach {0} ({1})", "Ordenado por {0} ({1})", "Сортировка по {0} ({1})"],

    FolderDesktop: ["Desktop", "Escritorio", "Bureau", "Desktop", "Área de Trabalho", "Рабочий стол"],
    FolderDownloads: ["Downloads", "Descargas", "Téléchargements", "Downloads", "Downloads", "Загрузки"],
    FolderDocuments: ["Documents", "Documentos", "Documents", "Dokumente", "Documentos", "Документы"],
    FolderPictures: ["Pictures", "Imágenes", "Images", "Bilder", "Imagens", "Изображения"],
    PreviewLoadingDevice: ["Loading file from device...", "Cargando archivo del dispositivo…", "Chargement du fichier depuis l’appareil…", "Datei wird vom Gerät geladen…", "Carregando arquivo do dispositivo…", "Загрузка файла с устройства…"],
    PreviewInvalidPdf: ["Invalid PDF preview image", "Imagen de vista previa PDF no válida", "Image d’aperçu PDF invalide", "Ungültiges PDF-Vorschaubild", "Imagem de visualização PDF inválida", "Недопустимое изображение предпросмотра PDF"],

    RecycleSubtitle: ["Deleted items from all drives", "Elementos eliminados de todas las unidades", "Éléments supprimés de tous les lecteurs", "Gelöschte Elemente aller Laufwerke", "Itens excluídos de todas as unidades", "Удалённые элементы со всех дисков"],
    RecycleEmptyTitle: ["Recycle Bin is empty", "La papelera de reciclaje está vacía", "La corbeille est vide", "Der Papierkorb ist leer", "A lixeira está vazia", "Корзина пуста"],
    RecycleEmptyHint: ["Files deleted from RustExplorer or Windows will appear here.", "Los archivos eliminados desde RustExplorer o Windows aparecerán aquí.", "Les fichiers supprimés depuis RustExplorer ou Windows apparaîtront ici.", "In RustExplorer oder Windows gelöschte Dateien erscheinen hier.", "Arquivos excluídos do RustExplorer ou do Windows aparecerão aqui.", "Удалённые в RustExplorer или Windows файлы появятся здесь."],
    RecycleRestoreSelected: ["Restore selected", "Restaurar seleccionados", "Restaurer la sélection", "Auswahl wiederherstellen", "Restaurar selecionados", "Восстановить выбранное"],
    RecycleDeletePermanently: ["Delete permanently", "Eliminar permanentemente", "Supprimer définitivement", "Endgültig löschen", "Excluir permanentemente", "Удалить навсегда"],
    RecycleEmptyButton: ["Empty Recycle Bin", "Vaciar papelera", "Vider la corbeille", "Papierkorb leeren", "Esvaziar lixeira", "Очистить корзину"],
    RecycleRefresh: ["Refresh", "Actualizar", "Actualiser", "Aktualisieren", "Atualizar", "Обновить"],
    RecycleSelectAll: ["Select all", "Seleccionar todo", "Tout sélectionner", "Alle auswählen", "Selecionar tudo", "Выбрать все"],
    RecycleOriginalLocation: ["Original location", "Ubicación original", "Emplacement d’origine", "Ursprünglicher Ort", "Local original", "Исходное расположение"],
    RecycleDeleted: ["Deleted", "Eliminado", "Supprimé", "Gelöscht", "Excluído", "Удалён"],
    RecycleItemRestored: ["Restored {0} item(s)", "{0} elemento(s) restaurado(s)", "{0} élément(s) restauré(s)", "{0} Element(e) wiederhergestellt", "{0} item(ns) restaurado(s)", "Восстановлено элементов: {0}"],
    RecycleItemDeleted: ["Permanently deleted {0} item(s)", "{0} elemento(s) eliminado(s) permanentemente", "{0} élément(s) supprimé(s) définitivement", "{0} Element(e) endgültig gelöscht", "{0} item(ns) excluído(s) permanentemente", "Удалено навсегда элементов: {0}"],
    RecycleBinEmptied: ["Recycle Bin emptied ({0} item(s))", "Papelera vaciada ({0} elemento(s))", "Corbeille vidée ({0} élément(s))", "Papierkorb geleert ({0} Element(e))", "Lixeira esvaziada ({0} item(ns))", "Корзина очищена (элементов: {0})"],
    RecycleRestoreExists: ["Cannot restore {0}: destination already exists ({1})", "No se puede restaurar {0}: el destino ya existe ({1})", "Impossible de restaurer {0} : la destination existe déjà ({1})", "{0} kann nicht wiederhergestellt werden: Ziel existiert bereits ({1})", "Não é possível restaurar {0}: o destino já existe ({1})", "Не удалось восстановить {0}: назначение уже существует ({1})"],
    RecycleRestoreFailed: ["Could not restore {0}: {1}", "No se pudo restaurar {0}: {1}", "Impossible de restaurer {0} : {1}", "{0} konnte nicht wiederhergestellt werden: {1}", "Não foi possível restaurar {0}: {1}", "Не удалось восстановить {0}: {1}"],
    RecycleDeleteFailed: ["Could not delete {0}: {1}", "No se pudo eliminar {0}: {1}", "Impossible de supprimer {0} : {1}", "{0} konnte nicht gelöscht werden: {1}", "Não foi possível excluir {0}: {1}", "Не удалось удалить {0}: {1}"],
    RecycleConfirmEmptyTitle: ["Empty Recycle Bin?", "¿Vaciar la papelera de reciclaje?", "Vider la corbeille ?", "Papierkorb leeren?", "Esvaziar a lixeira?", "Очистить корзину?"],
    RecycleConfirmEmptyDesc: ["Permanently delete all {0} item(s)? This cannot be undone.", "¿Eliminar permanentemente los {0} elemento(s)? Esto no se puede deshacer.", "Supprimer définitivement les {0} élément(s) ? Action irréversible.", "Alle {0} Element(e) endgültig löschen? Dies kann nicht rückgängig gemacht werden.", "Excluir permanentemente todos os {0} item(ns)? Isso não pode ser desfeito.", "Удалить навсегда все элементы ({0})? Это действие необратимо."],
    RecycleConfirmDeleteTitle: ["Delete permanently?", "¿Eliminar permanentemente?", "Supprimer définitivement ?", "Endgültig löschen?", "Excluir permanentemente?", "Удалить навсегда?"],
    RecycleConfirmDeleteDesc: ["Permanently delete {0} selected item(s)? This cannot be undone.", "¿Eliminar permanentemente los {0} elemento(s) seleccionados? Esto no se puede deshacer.", "Supprimer définitivement les {0} élément(s) sélectionnés ? Action irréversible.", "{0} ausgewählte Element(e) endgültig löschen? Dies kann nicht rückgängig gemacht werden.", "Excluir permanentemente os {0} item(ns) selecionados? Isso não pode ser desfeito.", "Удалить навсегда выбранные элементы ({0})? Это действие необратимо."],
    StatusMovedToRecycleBin: ["Moved {0} item(s) to Recycle Bin", "{0} elemento(s) movido(s) a la papelera de reciclaje", "{0} élément(s) déplacé(s) vers la corbeille", "{0} Element(e) in den Papierkorb verschoben", "{0} item(ns) movido(s) para a lixeira", "Перемещено в корзину элементов: {0}"],

    // ── Updates ────────────────────────────────────────────────────────────
    SidebarUpdateAvailable: ["Update available", "Actualización disponible", "Mise à jour disponible", "Update verfügbar", "Atualização disponível", "Доступно обновление"],
    UpdatesTitle: ["Updates", "Actualizaciones", "Mises à jour", "Updates", "Atualizações", "Обновления"],
    UpdatesDesc: ["Check GitHub Releases for a newer version of RustExplorer.", "Comprueba en GitHub Releases si hay una versión más reciente de RustExplorer.", "Vérifie sur GitHub Releases s’il existe une version plus récente de RustExplorer.", "Prüft auf GitHub Releases, ob eine neuere Version von RustExplorer verfügbar ist.", "Verifica no GitHub Releases se há uma versão mais recente do RustExplorer.", "Проверяет на GitHub Releases наличие более новой версии RustExplorer."],
    CurrentVersion: ["Current version: {0} ({1})", "Versión actual: {0} ({1})", "Version actuelle : {0} ({1})", "Aktuelle Version: {0} ({1})", "Versão atual: {0} ({1})", "Текущая версия: {0} ({1})"],
    UpdateModePortable: ["Portable", "Portátil", "Portable", "Portable", "Portátil", "Портативная"],
    UpdateModeInstalled: ["Installed", "Instalada", "Installée", "Installiert", "Instalada", "Установленная"],
    CheckForUpdates: ["Check for updates", "Buscar actualizaciones", "Rechercher des mises à jour", "Nach Updates suchen", "Verificar atualizações", "Проверить обновления"],
    CheckingForUpdates: ["Checking for updates...", "Buscando actualizaciones…", "Recherche de mises à jour…", "Suche nach Updates…", "Verificando atualizações…", "Проверка обновлений…"],
    UpdateUpToDate: ["RustExplorer is up to date.", "RustExplorer está actualizado.", "RustExplorer est à jour.", "RustExplorer ist auf dem neuesten Stand.", "O RustExplorer está atualizado.", "RustExplorer обновлён до последней версии."],
    UpdateAvailableVersion: ["Update available: {0}", "Actualización disponible: {0}", "Mise à jour disponible : {0}", "Update verfügbar: {0}", "Atualização disponível: {0}", "Доступно обновление: {0}"],
    UpdateLastChecked: ["Last checked: {0}", "Última comprobación: {0}", "Dernière vérification : {0}", "Zuletzt geprüft: {0}", "Última verificação: {0}", "Последняя проверка: {0}"],
    UpdateNeverChecked: ["Not checked yet.", "Aún no se ha comprobado.", "Pas encore vérifié.", "Noch nicht geprüft.", "Ainda não verificado.", "Ещё не проверялось."],
    UpdateDownloadInstall: ["Download and install", "Descargar e instalar", "Télécharger et installer", "Herunterladen und installieren", "Baixar e instalar", "Скачать и установить"],
    DownloadingUpdate: ["Downloading update...", "Descargando actualización…", "Téléchargement de la mise à jour…", "Update wird heruntergeladen…", "Baixando atualização…", "Загрузка обновления…"],
    DownloadingUpdatePercent: ["Downloading update... {0}%", "Descargando actualización… {0} %", "Téléchargement de la mise à jour… {0} %", "Update wird heruntergeladen… {0} %", "Baixando atualização… {0}%", "Загрузка обновления… {0}%"],
    UpdateCheckFailed: ["Could not check for updates: {0}", "No se pudieron buscar actualizaciones: {0}", "Impossible de rechercher les mises à jour : {0}", "Updates konnten nicht gesucht werden: {0}", "Não foi possível verificar atualizações: {0}", "Не удалось проверить обновления: {0}"],
    UpdateDownloadFailed: ["Could not download the update: {0}", "No se pudo descargar la actualización: {0}", "Impossible de télécharger la mise à jour : {0}", "Update konnte nicht heruntergeladen werden: {0}", "Não foi possível baixar a atualização: {0}", "Не удалось загрузить обновление: {0}"],
    UpdateNoAsset: ["No compatible download was found for this version.", "No se encontró una descarga compatible para esta versión.", "Aucun téléchargement compatible trouvé pour cette version.", "Kein kompatibler Download für diese Version gefunden.", "Nenhum download compatível encontrado para esta versão.", "Не найдена совместимая загрузка для этой версии."],
    UpdateLaunchFailed: ["Could not start the update: {0}", "No se pudo iniciar la actualización: {0}", "Impossible de démarrer la mise à jour : {0}", "Update konnte nicht gestartet werden: {0}", "Não foi possível iniciar a atualização: {0}", "Не удалось запустить обновление: {0}"],
    ViewReleaseNotes: ["Release notes", "Notas de la versión", "Notes de version", "Versionshinweise", "Notas da versão", "Примечания к выпуску"],

    // ── Recycle Bin / misc ─────────────────────────────────────────────────
    RecycleBin: ["Recycle Bin", "Papelera de reciclaje", "Corbeille", "Papierkorb", "Lixeira", "Корзина"]
}

pub(crate) fn tr(key: Key) -> &'static str {
    text(current_language(), key)
}

/// Format a translated template replacing `{0}`, `{1}`, ... placeholders.
pub(crate) fn tf(key: Key, args: &[&str]) -> String {
    let mut result = tr(key).to_string();
    for (index, arg) in args.iter().enumerate() {
        result = result.replace(&format!("{{{}}}", index), arg);
    }
    result
}

/// Display label for default Windows folders in the current UI language.
pub(crate) fn favorite_display_name(name: &str, path: &std::path::Path) -> String {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from);
    if let Some(home) = home {
        let path_key = path.to_string_lossy().to_ascii_lowercase();
        for (folder, key) in [
            ("Desktop", Key::FolderDesktop),
            ("Downloads", Key::FolderDownloads),
            ("Documents", Key::FolderDocuments),
            ("Pictures", Key::FolderPictures),
        ] {
            let candidate = home.join(folder).to_string_lossy().to_ascii_lowercase();
            if path_key == candidate {
                return tr(key).to_string();
            }
        }
    }
    name.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_windows_language_ids() {
        assert_eq!(language_from_langid(0x0409), Language::English);
        assert_eq!(language_from_langid(0x0C0A), Language::Spanish);
        assert_eq!(language_from_langid(0x040C), Language::French);
        assert_eq!(language_from_langid(0x0407), Language::German);
        assert_eq!(language_from_langid(0x0416), Language::PortugueseBrazil);
        assert_eq!(language_from_langid(0x0419), Language::Russian);
        assert_eq!(language_from_langid(0x0411), Language::English);
    }

    #[test]
    fn resolves_explicit_language_preferences() {
        assert_eq!(LanguagePreference::Spanish.resolve(), Language::Spanish);
        assert_eq!(LanguagePreference::Russian.resolve(), Language::Russian);
        assert_eq!(
            LanguagePreference::for_language(Language::French),
            LanguagePreference::French
        );
    }

    #[test]
    fn localizes_builtin_location_titles() {
        set_language(Language::English);
        let settings_title = |location: Location| location.display_title();
        assert_eq!(settings_title(Location::Settings), "Settings");
        assert_eq!(settings_title(Location::RecycleBin), "Recycle Bin");
        set_language(Language::Spanish);
        assert_eq!(settings_title(Location::Settings), "Configuración");
        assert_eq!(
            settings_title(Location::RecycleBin),
            "Papelera de reciclaje"
        );
        set_language(Language::English);
    }

    #[test]
    fn formats_placeholders() {
        set_language(Language::English);
        assert_eq!(tf(Key::ItemsCount, &["4"]), "4 items");
        set_language(Language::Spanish);
        assert_eq!(tf(Key::ItemsCount, &["4"]), "4 elementos");
        set_language(Language::English);
    }
}
