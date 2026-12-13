//! Zero-runtime-overhead compile-time localization for the 50 most spoken languages.

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Lang {
    En, Zh, Hi, Es, Fr, Ar, Bn, Pt, Ru, Ur,
    Id, De, Ja, Pcm, Mr, Te, Tr, Ta, Yue, Vi,
    Tl, Wuu, Ko, Fa, Ha, Arz, Sw, Jv, It, Pnb,
    Kn, Gu, Th, Am, Bho, Pa, Nan, Cjy, Yo, Hak,
    My, Apd, Pl, Arq, Ln, Uz, Ml, Om, Mai, Uk,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ScriptFont {
    Default,
    CjkSc,
    CjkTc,
    Japanese,
    Korean,
    Arabic,
    Devanagari,
    Bengali,
    Telugu,
    Tamil,
    Kannada,
    Gujarati,
    Gurmukhi,
    Malayalam,
    Thai,
    Ethiopic,
    Myanmar,
}

pub struct LangMeta {
    pub lang: Lang,
    pub code: &'static str,
    pub native: &'static str,
    pub english: &'static str,
    pub font: ScriptFont,
}

pub struct Strings {
    pub app_title: &'static str,
    pub back_games: &'static str,
    pub library_title: &'static str,
    pub settings: &'static str,
    pub search: &'static str,
    pub search_hint: &'static str,
    pub filter_games_hint: &'static str,
    pub rescan: &'static str,
    pub scanning_games: &'static str,
    pub no_games_found: &'static str,
    pub games_found: &'static str,
    pub mod_folder: &'static str,
    pub mod_folder_ready: &'static str,
    pub mod_folder_not_set: &'static str,
    pub select_folder: &'static str,
    pub change_folder: &'static str,
    pub choose_folder_hint: &'static str,
    pub installed_in: &'static str,
    pub providers_header: &'static str,
    pub mods: &'static str,
    pub downloads: &'static str,
    pub popular_on: &'static str,
    pub results_for: &'static str,
    pub no_mods_found: &'static str,
    pub open_page: &'static str,
    pub download_mod: &'static str,
    pub downloading: &'static str,
    pub saved: &'static str,
    pub download_failed: &'static str,
    pub error: &'static str,
    pub start_with_windows: &'static str,
    pub language: &'static str,
    pub search_language: &'static str,
    pub api_keys_header: &'static str,
    pub save_keys: &'static str,
    pub offline_games_header: &'static str,
    pub add_games_folder: &'static str,
    pub add_single_game: &'static str,
    pub remove: &'static str,
    pub clear_cache: &'static str,
    pub cache_cleared: &'static str,
    pub privacy_notice: &'static str,
}

pub const ALL_LANGS: &[LangMeta] = &[
    LangMeta { lang: Lang::En,  code: "en",  native: "English",            english: "English",                 font: ScriptFont::Default },
    LangMeta { lang: Lang::Zh,  code: "zh",  native: "中文 (普通话)",       english: "Mandarin Chinese",        font: ScriptFont::CjkSc },
    LangMeta { lang: Lang::Hi,  code: "hi",  native: "हिन्दी",               english: "Hindi",                   font: ScriptFont::Devanagari },
    LangMeta { lang: Lang::Es,  code: "es",  native: "Español",            english: "Spanish",                 font: ScriptFont::Default },
    LangMeta { lang: Lang::Fr,  code: "fr",  native: "Français",           english: "French",                  font: ScriptFont::Default },
    LangMeta { lang: Lang::Ar,  code: "ar",  native: "العربية الفصحى",      english: "Modern Standard Arabic",  font: ScriptFont::Arabic },
    LangMeta { lang: Lang::Bn,  code: "bn",  native: "বাংলা",               english: "Bengali",                 font: ScriptFont::Bengali },
    LangMeta { lang: Lang::Pt,  code: "pt",  native: "Português",          english: "Portuguese",              font: ScriptFont::Default },
    LangMeta { lang: Lang::Ru,  code: "ru",  native: "Русский",            english: "Russian",                 font: ScriptFont::Default },
    LangMeta { lang: Lang::Ur,  code: "ur",  native: "اردو",                english: "Urdu",                    font: ScriptFont::Arabic },
    LangMeta { lang: Lang::Id,  code: "id",  native: "Bahasa Indonesia",   english: "Indonesian",              font: ScriptFont::Default },
    LangMeta { lang: Lang::De,  code: "de",  native: "Deutsch",            english: "German",                  font: ScriptFont::Default },
    LangMeta { lang: Lang::Ja,  code: "ja",  native: "日本語",              english: "Japanese",                font: ScriptFont::Japanese },
    LangMeta { lang: Lang::Pcm, code: "pcm", native: "Naijá",              english: "Nigerian Pidgin",         font: ScriptFont::Default },
    LangMeta { lang: Lang::Mr,  code: "mr",  native: "मराठी",               english: "Marathi",                 font: ScriptFont::Devanagari },
    LangMeta { lang: Lang::Te,  code: "te",  native: "తెలుగు",              english: "Telugu",                  font: ScriptFont::Telugu },
    LangMeta { lang: Lang::Tr,  code: "tr",  native: "Türkçe",             english: "Turkish",                 font: ScriptFont::Default },
    LangMeta { lang: Lang::Ta,  code: "ta",  native: "தமிழ்",               english: "Tamil",                   font: ScriptFont::Tamil },
    LangMeta { lang: Lang::Yue, code: "yue", native: "粵語 (廣東話)",       english: "Yue Chinese (Cantonese)", font: ScriptFont::CjkTc },
    LangMeta { lang: Lang::Vi,  code: "vi",  native: "Tiếng Việt",         english: "Vietnamese",              font: ScriptFont::Default },
    LangMeta { lang: Lang::Tl,  code: "tl",  native: "Tagalog",            english: "Tagalog",                 font: ScriptFont::Default },
    LangMeta { lang: Lang::Wuu, code: "wuu", native: "吴语",                english: "Wu Chinese",              font: ScriptFont::CjkSc },
    LangMeta { lang: Lang::Ko,  code: "ko",  native: "한국어",              english: "Korean",                  font: ScriptFont::Korean },
    LangMeta { lang: Lang::Fa,  code: "fa",  native: "فارسی",               english: "Iranian Persian",         font: ScriptFont::Arabic },
    LangMeta { lang: Lang::Ha,  code: "ha",  native: "Hausa",              english: "Hausa",                   font: ScriptFont::Default },
    LangMeta { lang: Lang::Arz, code: "arz", native: "مصري",                english: "Egyptian Arabic",         font: ScriptFont::Arabic },
    LangMeta { lang: Lang::Sw,  code: "sw",  native: "Kiswahili",          english: "Swahili",                 font: ScriptFont::Default },
    LangMeta { lang: Lang::Jv,  code: "jv",  native: "Basa Jawa",          english: "Javanese",                font: ScriptFont::Default },
    LangMeta { lang: Lang::It,  code: "it",  native: "Italiano",           english: "Italian",                 font: ScriptFont::Default },
    LangMeta { lang: Lang::Pnb, code: "pnb", native: "پنجابی (شاہ مکھی)",   english: "Western Punjabi",         font: ScriptFont::Arabic },
    LangMeta { lang: Lang::Kn,  code: "kn",  native: "ಕನ್ನಡ",               english: "Kannada",                 font: ScriptFont::Kannada },
    LangMeta { lang: Lang::Gu,  code: "gu",  native: "ગુજરાતી",             english: "Gujarati",                font: ScriptFont::Gujarati },
    LangMeta { lang: Lang::Th,  code: "th",  native: "ไทย",                 english: "Thai",                    font: ScriptFont::Thai },
    LangMeta { lang: Lang::Am,  code: "am",  native: "አማርኛ",                english: "Amharic",                 font: ScriptFont::Ethiopic },
    LangMeta { lang: Lang::Bho, code: "bho", native: "भोजपुरी",             english: "Bhojpuri",                font: ScriptFont::Devanagari },
    LangMeta { lang: Lang::Pa,  code: "pa",  native: "ਪੰਜਾਬੀ",              english: "Eastern Punjabi",         font: ScriptFont::Gurmukhi },
    LangMeta { lang: Lang::Nan, code: "nan", native: "閩南語",              english: "Min Nan Chinese",         font: ScriptFont::CjkTc },
    LangMeta { lang: Lang::Cjy, code: "cjy", native: "晋语",                english: "Jin Chinese",             font: ScriptFont::CjkSc },
    LangMeta { lang: Lang::Yo,  code: "yo",  native: "Yorùbá",             english: "Yoruba",                  font: ScriptFont::Default },
    LangMeta { lang: Lang::Hak, code: "hak", native: "客家語",              english: "Hakka Chinese",           font: ScriptFont::CjkTc },
    LangMeta { lang: Lang::My,  code: "my",  native: "မြန်မာဘာသာ",          english: "Burmese",                 font: ScriptFont::Myanmar },
    LangMeta { lang: Lang::Apd, code: "apd", native: "سوداني",              english: "Sudanese Arabic",         font: ScriptFont::Arabic },
    LangMeta { lang: Lang::Pl,  code: "pl",  native: "Polski",             english: "Polish",                  font: ScriptFont::Default },
    LangMeta { lang: Lang::Arq, code: "arq", native: "دارجة جزائرية",       english: "Algerian Arabic",         font: ScriptFont::Arabic },
    LangMeta { lang: Lang::Ln,  code: "ln",  native: "Lingála",            english: "Lingala",                 font: ScriptFont::Default },
    LangMeta { lang: Lang::Uz,  code: "uz",  native: "Oʻzbekcha",          english: "Uzbek",                   font: ScriptFont::Default },
    LangMeta { lang: Lang::Ml,  code: "ml",  native: "മലയാളം",              english: "Malayalam",               font: ScriptFont::Malayalam },
    LangMeta { lang: Lang::Om,  code: "om",  native: "Afaan Oromoo",       english: "Oromo",                   font: ScriptFont::Default },
    LangMeta { lang: Lang::Mai, code: "mai", native: "मैथिली",              english: "Maithili",                font: ScriptFont::Devanagari },
    LangMeta { lang: Lang::Uk,  code: "uk",  native: "Українська",         english: "Ukrainian",               font: ScriptFont::Default },
];

impl Lang {
    pub fn from_code(code: &str) -> Self {
        ALL_LANGS
            .iter()
            .find(|m| m.code.eq_ignore_ascii_case(code))
            .map(|m| m.lang)
            .unwrap_or(Lang::En)
    }

    pub fn meta(self) -> &'static LangMeta {
        ALL_LANGS
            .iter()
            .find(|m| m.lang == self)
            .unwrap_or(&ALL_LANGS[0])
    }

    pub fn strings(self) -> &'static Strings {
        match self {
            Lang::En => &STR_EN,
            Lang::Zh => &STR_ZH,
            Lang::Hi => &STR_HI,
            Lang::Es => &STR_ES,
            Lang::Fr => &STR_FR,
            Lang::Ar => &STR_AR,
            Lang::Bn => &STR_BN,
            Lang::Pt => &STR_PT,
            Lang::Ru => &STR_RU,
            Lang::Ur => &STR_UR,
            Lang::Id => &STR_ID,
            Lang::De => &STR_DE,
            Lang::Ja => &STR_JA,
            Lang::Pcm => &STR_PCM,
            Lang::Mr => &STR_MR,
            Lang::Te => &STR_TE,
            Lang::Tr => &STR_TR,
            Lang::Ta => &STR_TA,
            Lang::Yue => &STR_YUE,
            Lang::Vi => &STR_VI,
            Lang::Tl => &STR_TL,
            Lang::Wuu => &STR_WUU,
            Lang::Ko => &STR_KO,
            Lang::Fa => &STR_FA,
            Lang::Ha => &STR_HA,
            Lang::Arz => &STR_ARZ,
            Lang::Sw => &STR_SW,
            Lang::Jv => &STR_JV,
            Lang::It => &STR_IT,
            Lang::Pnb => &STR_PNB,
            Lang::Kn => &STR_KN,
            Lang::Gu => &STR_GU,
            Lang::Th => &STR_TH,
            Lang::Am => &STR_AM,
            Lang::Bho => &STR_BHO,
            Lang::Pa => &STR_PA,
            Lang::Nan => &STR_NAN,
            Lang::Cjy => &STR_CJY,
            Lang::Yo => &STR_YO,
            Lang::Hak => &STR_HAK,
            Lang::My => &STR_MY,
            Lang::Apd => &STR_APD,
            Lang::Pl => &STR_PL,
            Lang::Arq => &STR_ARQ,
            Lang::Ln => &STR_LN,
            Lang::Uz => &STR_UZ,
            Lang::Ml => &STR_ML,
            Lang::Om => &STR_OM,
            Lang::Mai => &STR_MAI,
            Lang::Uk => &STR_UK,
        }
    }
}

macro_rules! def_lang {
    ($name:ident, [
        $app_title:expr, $back_games:expr, $library_title:expr, $settings:expr,
        $search:expr, $search_hint:expr, $filter_games_hint:expr, $rescan:expr,
        $scanning_games:expr, $no_games_found:expr, $games_found:expr, $mod_folder:expr,
        $mod_folder_ready:expr, $mod_folder_not_set:expr, $select_folder:expr, $change_folder:expr,
        $choose_folder_hint:expr, $installed_in:expr, $providers_header:expr, $mods:expr,
        $downloads:expr, $popular_on:expr, $results_for:expr, $no_mods_found:expr,
        $open_page:expr, $download_mod:expr, $downloading:expr, $saved:expr,
        $download_failed:expr, $error:expr, $start_with_windows:expr, $language:expr,
        $search_language:expr, $api_keys_header:expr, $save_keys:expr, $offline_games_header:expr,
        $add_games_folder:expr, $add_single_game:expr, $remove:expr, $clear_cache:expr,
        $cache_cleared:expr, $privacy_notice:expr
    ]) => {
        static $name: Strings = Strings {
            app_title: $app_title,
            back_games: $back_games,
            library_title: $library_title,
            settings: $settings,
            search: $search,
            search_hint: $search_hint,
            filter_games_hint: $filter_games_hint,
            rescan: $rescan,
            scanning_games: $scanning_games,
            no_games_found: $no_games_found,
            games_found: $games_found,
            mod_folder: $mod_folder,
            mod_folder_ready: $mod_folder_ready,
            mod_folder_not_set: $mod_folder_not_set,
            select_folder: $select_folder,
            change_folder: $change_folder,
            choose_folder_hint: $choose_folder_hint,
            installed_in: $installed_in,
            providers_header: $providers_header,
            mods: $mods,
            downloads: $downloads,
            popular_on: $popular_on,
            results_for: $results_for,
            no_mods_found: $no_mods_found,
            open_page: $open_page,
            download_mod: $download_mod,
            downloading: $downloading,
            saved: $saved,
            download_failed: $download_failed,
            error: $error,
            start_with_windows: $start_with_windows,
            language: $language,
            search_language: $search_language,
            api_keys_header: $api_keys_header,
            save_keys: $save_keys,
            offline_games_header: $offline_games_header,
            add_games_folder: $add_games_folder,
            add_single_game: $add_single_game,
            remove: $remove,
            clear_cache: $clear_cache,
            cache_cleared: $cache_cleared,
            privacy_notice: $privacy_notice,
        };
    };
}

// 1. English
def_lang!(STR_EN, [
    "Universal Mod Downloader", "Games", "Game Library", "Settings",
    "Search", "Mod name, file or version (1.20.1)", "Filter games...", "Rescan",
    "Scanning for games...", "No games found. Open Settings to add a folder with games.", "games found", "Mod folder",
    "Mod folder ready", "Not configured", "Select folder...", "Change...",
    "Choose where this game's mods go. Saved per game.", "Installed in", "Providers — Most Mods First", "mods",
    "downloads", "Popular on", "Results for", "No mods matched your filter.",
    "Open page", "Download to mod folder", "Downloading", "Saved",
    "Download failed", "Error", "Start with Windows", "Language",
    "Search 50 languages...", "API Keys (stored locally only)", "Save keys", "Offline & Custom Game Folders",
    "Add folder with games...", "Add single game folder...", "Remove", "Clear cover cache",
    "Cover cache cleared", "No telemetry (EU privacy compliant). Network calls occur only when browsing mods or fetching missing covers."
]);

// 2. Mandarin Chinese
def_lang!(STR_ZH, [
    "通用模组下载器", "游戏", "游戏库", "设置",
    "搜索", "模组名称、文件或版本 (1.20.1)", "筛选游戏...", "重新扫描",
    "正在扫描游戏...", "未找到游戏。请打开设置添加游戏文件夹。", "个游戏", "模组文件夹",
    "已配置模组文件夹", "未配置", "选择文件夹...", "更改...",
    "选择此游戏的模组目录，应用将为每个游戏单独记住。", "安装路径", "模组来源 — 按数量排序", "个模组",
    "次下载", "热门模组：", "搜索结果：", "没有匹配的模组。",
    "打开网页", "下载到模组文件夹", "正在下载", "已保存",
    "下载失败", "错误", "随 Windows 启动", "语言",
    "搜索 50 种语言...", "API 密钥（仅本地保存）", "保存密钥", "离线与自定义游戏目录",
    "添加游戏总文件夹...", "添加单个游戏文件夹...", "移除", "清除封面缓存",
    "封面缓存已清除", "无遥测数据（符合欧盟隐私标准）。仅在浏览模组或获取缺失封面时连接网络。"
]);

// 3. Hindi
def_lang!(STR_HI, [
    "यूनिवर्सल मॉड डाउनलोडर", "गेम्स", "गेम लाइब्रेरी", "सेटिंग्स",
    "खोजें", "मॉड नाम, फ़ाइल या संस्करण (1.20.1)", "गेम्स फ़िल्टर करें...", "पुनः स्कैन",
    "गेम्स स्कैन हो रहे हैं...", "कोई गेम नहीं मिला। गेम फ़ोल्डर जोड़ने के लिए सेटिंग्स खोलें।", "गेम्स मिले", "मॉड फ़ोल्डर",
    "मॉड फ़ोल्डर तैयार", "सेट नहीं है", "फ़ोल्डर चुनें...", "बदलें...",
    "इस गेम के मॉड्स का फ़ोल्डर चुनें। यह हर गेम के लिए याद रखा जाएगा।", "इंस्टॉल स्थान", "प्रदाता — सर्वाधिक मॉड्स पहले", "मॉड्स",
    "डाउनलोड्स", "लोकप्रिय:", "परिणाम:", "कोई मॉड नहीं मिला।",
    "पेज खोलें", "मॉड फ़ोल्डर में डाउनलोड करें", "डाउनलोड हो रहा है", "सहेजा गया",
    "डाउनलोड विफल", "त्रुटि", "Windows के साथ शुरू करें", "भाषा",
    "50 भाषाएँ खोजें...", "API कुंजियाँ (केवल स्थानीय रूप से सहेजी गईं)", "कुंजियाँ सहेजें", "ऑफ़लाइन गेम फ़ोल्डर",
    "गेम्स फ़ोल्डर जोड़ें...", "एकल गेम फ़ोल्डर जोड़ें...", "हटाएँ", "कवर कैश साफ़ करें",
    "कवर कैश साफ़ हुआ", "कोई टेलीमेट्री नहीं। नेटवर्क कॉल केवल मॉड ब्राउज़ करते समय होती हैं।"
]);

// 4. Spanish
def_lang!(STR_ES, [
    "Universal Mod Downloader", "Juegos", "Biblioteca de Juegos", "Ajustes",
    "Buscar", "Nombre, archivo o versión (1.20.1)", "Filtrar juegos...", "Reescanear",
    "Buscando juegos...", "No se encontraron juegos. Abre Ajustes para añadir una carpeta.", "juegos encontrados", "Carpeta de mods",
    "Carpeta lista", "Sin configurar", "Seleccionar carpeta...", "Cambiar...",
    "Elige dónde guardar los mods de este juego. Se recuerda por juego.", "Instalado en", "Proveedores — Más mods primero", "mods",
    "descargas", "Popular en", "Resultados para", "No se encontraron mods.",
    "Abrir página", "Descargar a carpeta", "Descargando", "Guardado",
    "Error de descarga", "Error", "Iniciar con Windows", "Idioma",
    "Buscar entre 50 idiomas...", "Claves API (solo en este PC)", "Guardar claves", "Carpetas de juegos sin conexión",
    "Añadir carpeta de juegos...", "Añadir carpeta de un juego...", "Eliminar", "Borrar caché de portadas",
    "Caché de portadas borrada", "Sin telemetría (privacidad UE). La red solo se usa al navegar mods o cargar portadas."
]);

// 5. French
def_lang!(STR_FR, [
    "Universal Mod Downloader", "Jeux", "Bibliothèque de Jeux", "Paramètres",
    "Rechercher", "Nom, fichier ou version (1.20.1)", "Filtrer les jeux...", "Rescanner",
    "Recherche des jeux...", "Aucun jeu trouvé. Ouvrez les Paramètres pour ajouter un dossier.", "jeux trouvés", "Dossier de mods",
    "Dossier configuré", "Non configuré", "Choisir un dossier...", "Modifier...",
    "Choisissez le dossier de mods de ce jeu. Mémorisé par jeu.", "Installé dans", "Sources — Plus de mods en premier", "mods",
    "téléchargements", "Populaire sur", "Résultats pour", "Aucun mod trouvé.",
    "Ouvrir la page", "Télécharger le mod", "Téléchargement", "Enregistré",
    "Échec du téléchargement", "Erreur", "Lancer avec Windows", "Langue",
    "Rechercher 50 langues...", "Clés API (stockées localement)", "Enregistrer les clés", "Dossiers de jeux hors ligne",
    "Ajouter un dossier de jeux...", "Ajouter un dossier de jeu...", "Retirer", "Vider le cache des jaquettes",
    "Cache des jaquettes vidé", "Aucune télémétrie (conforme RGPD). Connexions uniquement à la demande."
]);

// 6. Modern Standard Arabic
def_lang!(STR_AR, [
    "محمل التعديلات الشامل", "الألعاب", "مكتبة الألعاب", "الإعدادات",
    "بحث", "اسم التعديل أو الإصدار (1.20.1)", "تصفية الألعاب...", "إعادة الفحص",
    "جارٍ فحص الألعاب...", "لم يتم العثور على ألعاب. افتح الإعدادات لإضافة مجلد.", "ألعاب مكتشفة", "مجلد التعديلات",
    "المجلد جاهز", "غير مضبوط", "اختر مجلداً...", "تغيير...",
    "اختر مجلد التعديلات لهذه اللعبة. يُحفظ لكل لعبة.", "مسار التثبيت", "المزودون — الأكثر تعديلات أولاً", "تعديلات",
    "تنزيلات", "الأكثر شيوعاً في", "نتائج البحث عن", "لا توجد تعديلات مطابقة.",
    "فتح الصفحة", "تنزيل إلى المجلد", "جارٍ التنزيل", "تم الحفظ",
    "فشل التنزيل", "خطأ", "التشغيل مع Windows", "اللغة",
    "ابحث في 50 لغة...", "مفاتيح API (محفوظة محلياً فقط)", "حفظ المفاتيح", "مجلدات الألعاب المحلية",
    "إضافة مجلد ألعاب...", "إضافة مجلد لعبة واحدة...", "إزالة", "مسح ذاكرة الأغلفة",
    "تم مسح ذاكرة الأغلفة", "بدون تتبع أو إحصائيات. يتم الاتصال بالإنترنت عند الاستخدام فقط."
]);

// 7. Bengali
def_lang!(STR_BN, [
    "ইউনিভার্সাল মড ডাউনলোডার", "গেমস", "গেম লাইব্রেরি", "সেটিংস",
    "খুঁজুন", "মডের নাম, ফাইল বা ভার্সন (1.20.1)", "গেম খুঁজুন...", "পুনরায় স্ক্যান",
    "গেম স্ক্যান হচ্ছে...", "কোনো গেম পাওয়া যায়নি। সেটিংস থেকে ফোল্ডার যোগ করুন।", "টি গেম পাওয়া গেছে", "মড ফোল্ডার",
    "মড ফোল্ডার প্রস্তুত", "সেট করা হয়নি", "ফোল্ডার নির্বাচন...", "পরিবর্তন...",
    "এই গেমের মড রাখার ফোল্ডার নির্বাচন করুন।", "ইনস্টল পথ", "প্রোভাইডার — সর্বাধিক মড প্রথমে", "মড",
    "ডাউনলোড", "জনপ্রিয়:", "ফলাফল:", "কোনো মড মেলেনি।",
    "পৃষ্ঠা খুলুন", "ফোল্ডারে ডাউনলোড", "ডাউনলোড হচ্ছে", "সংরক্ষিত",
    "ডাউনলোড ব্যর্থ", "ত্রুটি", "Windows এর সাথে চালু করুন", "ভাষা",
    "৫০টি ভাষা খুঁজুন...", "API কী (শুধুমাত্র লোকালি সংরক্ষিত)", "কী সংরক্ষণ", "অফলাইন গেম ফোল্ডার",
    "গেমস ফোল্ডার যোগ করুন...", "একটি গেম ফোল্ডার যোগ করুন...", "সরান", "কভার ক্যাশ মুছুন",
    "কভার ক্যাশ মুছে ফেলা হয়েছে", "কোনো টেলিমেট্রি নেই। শুধুমাত্র ব্যবহারের সময় নেটওয়ার্ক ব্যবহৃত হয়।"
]);

// 8. Portuguese
def_lang!(STR_PT, [
    "Universal Mod Downloader", "Jogos", "Biblioteca de Jogos", "Configurações",
    "Pesquisar", "Nome, arquivo ou versão (1.20.1)", "Filtrar jogos...", "Reescanear",
    "Procurando jogos...", "Nenhum jogo encontrado. Abra Configurações para adicionar uma pasta.", "jogos encontrados", "Pasta de mods",
    "Pasta configurada", "Não configurada", "Selecionar pasta...", "Alterar...",
    "Escolha onde os mods deste jogo serão salvos.", "Instalado em", "Provedores — Mais mods primeiro", "mods",
    "downloads", "Popular em", "Resultados para", "Nenhum mod encontrado.",
    "Abrir página", "Baixar para pasta", "Baixando", "Salvo",
    "Falha no download", "Erro", "Iniciar com o Windows", "Idioma",
    "Pesquisar 50 idiomas...", "Chaves de API (salvas apenas localmente)", "Salvar chaves", "Pastas de jogos offline",
    "Adicionar pasta de jogos...", "Adicionar pasta de um jogo...", "Remover", "Limpar cache de capas",
    "Cache de capas limpo", "Sem telemetria (privacidade UE). Acesso à rede apenas quando solicitado."
]);

// 9. Russian
def_lang!(STR_RU, [
    "Universal Mod Downloader", "Игры", "Библиотека игр", "Настройки",
    "Поиск", "Название, файл или версия (1.20.1)", "Фильтр игр...", "Обновить",
    "Поиск игр...", "Игры не найдены. Откройте Настройки, чтобы добавить папку.", "игр найдено", "Папка модов",
    "Папка настроена", "Не указана", "Выбрать папку...", "Изменить...",
    "Выберите папку для модов этой игры. Настройка сохраняется отдельно.", "Установлено в", "Источники — по числу модов", "модов",
    "загрузок", "Популярное на", "Результаты для", "Моды не найдены.",
    "Открыть страницу", "Скачать в папку", "Загрузка", "Сохранено",
    "Ошибка загрузки", "Ошибка", "Запускать с Windows", "Язык",
    "Поиск среди 50 языков...", "API-ключи (хранятся локально)", "Сохранить ключи", "Локальные папки с играми",
    "Добавить папку с играми...", "Добавить папку одной игры...", "Удалить", "Очистить кэш обложек",
    "Кэш обложек очищен", "Без телеметрии. Сетевые запросы выполняются только по вашему действию."
]);

// 10. Urdu
def_lang!(STR_UR, [
    "یونیورسل موڈ ڈاؤنلوڈر", "گیمز", "گیم لائبریری", "ترتیبات",
    "تلاش کریں", "موڈ کا نام، فائل یا ورژن (1.20.1)", "گیمز فلٹر کریں...", "دوبارہ اسکین",
    "گیمز تلاش ہو رہی ہیں...", "کوئی گیم نہیں ملی۔ فولڈر شامل کرنے کے لیے ترتیبات کھولیں۔", "گیمز ملیں", "موڈ فولڈر",
    "فولڈر تیار ہے", "مقرر نہیں", "فولڈر منتخب کریں...", "تبدیل کریں...",
    "اس گیم کے موڈز کے لیے فولڈر منتخب کریں۔", "انسٹالیشن مقام", "فراہم کنندگان — زیادہ موڈز پہلے", "موڈز",
    "ڈاؤن لوڈز", "مقبول پر", "نتائج برائے", "کوئی موڈ نہیں ملا۔",
    "صفحہ کھولیں", "فولڈر میں ڈاؤن لوڈ کریں", "ڈاؤن لوڈ ہو رہا ہے", "محفوظ ہو گیا",
    "ڈاؤن لوڈ ناکام", "خرابی", "Windows کے ساتھ شروع کریں", "زبان",
    "50 زبانیں تلاش کریں...", "API کلیدیں (صرف مقامی طور پر محفوظ)", "کلیدیں محفوظ کریں", "آف لائن گیم فولڈرز",
    "گیمز فولڈر شامل کریں...", "ایک گیم فولڈر شامل کریں...", "ہٹائیں", "کور کیش صاف کریں",
    "کور کیش صاف ہو گیا", "کوئی ٹیلی میٹری نہیں۔ انٹرنیٹ صرف استعمال کے وقت استعمال ہوتا ہے۔"
]);

// 11. Indonesian
def_lang!(STR_ID, [
    "Universal Mod Downloader", "Game", "Pustaka Game", "Pengaturan",
    "Cari", "Nama mod, file atau versi (1.20.1)", "Filter game...", "Pindai ulang",
    "Memindai game...", "Game tidak ditemukan. Buka Pengaturan untuk menambah folder.", "game ditemukan", "Folder mod",
    "Folder siap", "Belum diatur", "Pilih folder...", "Ubah...",
    "Pilih folder mod untuk game ini. Disimpan per game.", "Terpasang di", "Penyedia — Mod terbanyak dahulu", "mod",
    "unduhan", "Populer di", "Hasil untuk", "Tidak ada mod yang cocok.",
    "Buka halaman", "Unduh ke folder", "Mengunduh", "Tersimpan",
    "Unduhan gagal", "Kesalahan", "Mulai bersama Windows", "Bahasa",
    "Cari 50 bahasa...", "Kunci API (disimpan lokal)", "Simpan kunci", "Folder Game Offline",
    "Tambah folder game...", "Tambah satu folder game...", "Hapus", "Bersihkan cache sampul",
    "Cache sampul dibersihkan", "Tanpa telemetri. Koneksi jaringan hanya saat digunakan."
]);

// 12. German
def_lang!(STR_DE, [
    "Universal Mod Downloader", "Spiele", "Spielebibliothek", "Einstellungen",
    "Suchen", "Mod-Name, Datei oder Version (1.20.1)", "Spiele filtern...", "Neu scannen",
    "Suche nach Spielen...", "Keine Spiele gefunden. Öffne Einstellungen, um Ordner hinzuzufügen.", "Spiele gefunden", "Mod-Ordner",
    "Mod-Ordner bereit", "Nicht festgelegt", "Ordner wählen...", "Ändern...",
    "Wähle den Mod-Ordner für dieses Spiel. Wird pro Spiel gespeichert.", "Installiert in", "Anbieter — Meiste Mods zuerst", "Mods",
    "Downloads", "Beliebt auf", "Ergebnisse für", "Keine Mods gefunden.",
    "Seite öffnen", "In Mod-Ordner laden", "Herunterladen", "Gespeichert",
    "Download fehlgeschlagen", "Fehler", "Mit Windows starten", "Sprache",
    "50 Sprachen durchsuchen...", "API-Schlüssel (nur lokal gespeichert)", "Schlüssel speichern", "Offline-Spieleordner",
    "Spieleordner hinzufügen...", "Einzelnen Spielordner hinzufügen...", "Entfernen", "Cover-Cache leeren",
    "Cover-Cache geleert", "Keine Telemetrie (DSGVO-konform). Netzwerkzugriffe nur bei Nutzung."
]);

// 13. Japanese
def_lang!(STR_JA, [
    "Universal Mod Downloader", "ゲーム", "ゲームライブラリ", "設定",
    "検索", "MOD名・ファイル・バージョン (1.20.1)", "ゲームを絞り込み...", "再スキャン",
    "ゲームをスキャン中...", "ゲームが見つかりません。設定からフォルダを追加してください。", "本のゲーム", "MODフォルダ",
    "設定済み", "未設定", "フォルダを選択...", "変更...",
    "このゲームのMOD保存先フォルダを選択してください。", "インストール先", "提供元 — MOD数順", "MOD",
    "ダウンロード", "人気MOD：", "検索結果：", "一致するMODがありません。",
    "ページを開く", "フォルダへダウンロード", "ダウンロード中", "保存完了",
    "ダウンロード失敗", "エラー", "Windows起動時に開始", "言語",
    "50言語を検索...", "APIキー（ローカル保存のみ）", "キーを保存", "オフラインゲームフォルダ",
    "ゲーム親フォルダを追加...", "個別ゲームフォルダを追加...", "削除", "カバーキャッシュを削除",
    "カバーキャッシュを削除しました", "テレメトリなし。通信はMOD閲覧・カバー取得時のみ行われます。"
]);

// 14. Nigerian Pidgin
def_lang!(STR_PCM, [
    "Universal Mod Downloader", "Games", "Game Library", "Settings",
    "Find", "Mod name, file or version (1.20.1)", "Filter games...", "Scan again",
    "Dey scan for games...", "No game dey. Open Settings make you add game folder.", "games found", "Mod folder",
    "Mod folder ready", "Never set", "Pick folder...", "Change...",
    "Pick where dis game mods go stay. App go remember am.", "Install place", "Sites — Plenty mods first", "mods",
    "downloads", "Popular for", "Results for", "No mod match your search.",
    "Open page", "Download enter folder", "Dey download", "Don save",
    "Download fail", "Problem", "Start with Windows", "Language",
    "Find inside 50 languages...", "API Keys (na only for your PC)", "Save keys", "Offline Game Folders",
    "Add folder with games...", "Add one game folder...", "Comot", "Clear cover cache",
    "Cover cache don clear", "No tracking at all. Network na only when you browse mods."
]);

// 15. Marathi
def_lang!(STR_MR, [
    "युनिव्हर्सल मॉड डाउनलोडर", "गेम्स", "गेम लायब्ररी", "सेटिंग्ज",
    "शोधा", "मॉड नाव, फाइल किंवा आवृत्ती (1.20.1)", "गेम्स फिल्टर करा...", "पुन्हा स्कॅन",
    "गेम्स स्कॅन होत आहेत...", "गेम सापडला नाही. फोल्डर जोडण्यासाठी सेटिंग्ज उघडा.", "गेम्स सापडले", "मॉड फोल्डर",
    "फोल्डर तयार", "सेट नाही", "फोल्डर निवडा...", "बदला...",
    "या गेमच्या मॉड्ससाठी फोल्डर निवडा.", "इंस्टॉल ठिकाण", "प्रदाते — सर्वाधिक मॉड्स आधी", "मॉड्स",
    "डाउनलोड्स", "लोकप्रिय:", "परिणाम:", "कोणताही मॉड सापडला नाही.",
    "पृष्ठ उघडा", "फोल्डरमध्ये डाउनलोड करा", "डाउनलोड होत आहे", "जतन केले",
    "डाउनलोड अयशस्वी", "त्रुटी", "Windows सोबत सुरू करा", "भाषा",
    "50 भाषा शोधा...", "API की (केवळ स्थानिक सेव्ह)", "की जतन करा", "ऑफलाइन गेम फोल्डर्स",
    "गेम्स फोल्डर जोडा...", "एक गेम फोल्डर जोडा...", "काढा", "कव्हर कॅशे साफ करा",
    "कव्हर कॅशे साफ झाला", "टेलीमेट्री नाही. नेटवर्क फक्त वापरावेळी वापरले जाते."
]);

// 16. Telugu
def_lang!(STR_TE, [
    "యూనివర్సల్ మోడ్ డౌన్‌లోడర్", "గేమ్స్", "గేమ్ లైబ్రరీ", "సెట్టింగ్స్",
    "వెతకండి", "మోడ్ పేరు, ఫైల్ లేదా వెర్షన్ (1.20.1)", "గేమ్స్ ఫిల్టర్...", "మళ్లీ స్కాన్",
    "గేమ్స్ స్కాన్ అవుతున్నాయి...", "గేమ్స్ దొరకలేదు. ఫోల్డర్ జోడించడానికి సెట్టింగ్స్ తెరవండి.", "గేమ్స్ దొరికాయి", "మోడ్ ఫోల్డర్",
    "ఫోల్డర్ సిద్ధం", "సెట్ చేయలేదు", "ఫోల్డర్ ఎంచుకోండి...", "మార్చండి...",
    "ఈ గేమ్ మోడ్స్ కోసం ఫోల్డర్ ఎంచుకోండి.", "ఇన్‌స్టాల్ స్థానం", "ప్రొవైడర్లు — ఎక్కువ మోడ్స్ ముందు", "మోడ్స్",
    "డౌన్‌లోడ్లు", "ప్రసిద్ధమైనవి:", "ఫలితాలు:", "మోడ్స్ కనబడలేదు.",
    "పేజీ తెరవండి", "ఫోల్డర్‌లో డౌన్‌లోడ్", "డౌన్‌లోడ్ అవుతోంది", "సేవ్ చేయబడింది",
    "డౌన్‌లోడ్ విఫలం", "లోపం", "Windows తో ప్రారంభించు", "భాష",
    "50 భాషలలో వెతకండి...", "API కీలు (స్థానికంగా మాత్రమే)", "కీలు సేవ్ చేయి", "ఆఫ్‌లైన్ గేమ్ ఫోల్డర్లు",
    "గేమ్స్ ఫోల్డర్ జోడించు...", "ఒక గేమ్ ఫోల్డర్ జోడించు...", "తొలగించు", "కవర్ క్యాష్ క్లియర్",
    "కవర్ క్యాష్ క్లియర్ అయింది", "టెలిమెట్రీ లేదు. ఉపయోగించినప్పుడు మాత్రమే నెట్‌వర్క్ వాడబడుతుంది."
]);

// 17. Turkish
def_lang!(STR_TR, [
    "Universal Mod Downloader", "Oyunlar", "Oyun Kütüphanesi", "Ayarlar",
    "Ara", "Mod adı, dosya veya sürüm (1.20.1)", "Oyunları filtrele...", "Yeniden tara",
    "Oyunlar taranıyor...", "Oyun bulunamadı. Klasör eklemek için Ayarlar'ı açın.", "oyun bulundu", "Mod klasörü",
    "Klasör hazır", "Ayarlanmadı", "Klasör seç...", "Değiştir...",
    "Bu oyunun mod klasörünü seçin. Her oyun için hatırlanır.", "Kurulu konum", "Sağlayıcılar — En çok mod önce", "mod",
    "indirme", "Popüler:", "Sonuçlar:", "Eşleşen mod bulunamadı.",
    "Sayfayı aç", "Klasöre indir", "İndiriliyor", "Kaydedildi",
    "İndirme başarısız", "Hata", "Windows ile başlat", "Dil",
    "50 dilde ara...", "API Anahtarları (yalnızca yerel)", "Anahtarları kaydet", "Çevrimdışı Oyun Klasörleri",
    "Oyun klasörü ekle...", "Tek oyun klasörü ekle...", "Kaldır", "Kapak önbelleğini temizle",
    "Kapak önbelleği temizlendi", "Telemetri yok. Ağ yalnızca mod ve kapak yüklerken kullanılır."
]);

// 18. Tamil
def_lang!(STR_TA, [
    "யுனிவர்சல் மோட் டவுன்லோடர்", "விளையாட்டுகள்", "விளையாட்டு நூலகம்", "அமைப்புகள்",
    "தேடு", "மோட் பெயர், கோப்பு அல்லது பதிப்பு (1.20.1)", "விளையாட்டு வடிகட்டி...", "மீண்டும் ஸ்கேன்",
    "விளையாட்டுகள் தேடப்படுகின்றன...", "விளையாட்டு இல்லை. அமைப்புகளில் கோப்புறையைச் சேர்க்கவும்.", "விளையாட்டுகள்", "மோட் கோப்புறை",
    "கோப்புறை தயார்", "அமைக்கப்படவில்லை", "கோப்புறையைத் தேர்ந்தெடு...", "மாற்று...",
    "இந்த விளையாட்டின் மோட் கோப்புறையைத் தேர்ந்தெடுக்கவும்.", "நிறுவிய இடம்", "வழங்குநர்கள் — அதிக மோட்கள் முதலில்", "மோட்கள்",
    "பதிவிறக்கங்கள்", "பிரபலமானவை:", "முடிவுகள்:", "பொருந்தும் மோட் இல்லை.",
    "பக்கத்தைத் திற", "கோப்புறையில் பதிவிறக்கு", "பதிவிறக்குகிறது", "சேமிக்கப்பட்டது",
    "பதிவிறக்கம் தோல்வி", "பிழை", "Windows உடன் தொடங்கு", "மொழி",
    "50 மொழிகளில் தேடு...", "API விசைகள் (உள்ளூரில் மட்டும்)", "விசைகளைச் சேமி", "ஆஃப்லைன் விளையாட்டு கோப்புறைகள்",
    "விளையாட்டு கோப்புறை சேர்...", "ஒற்றை விளையாட்டு கோப்புறை சேர்...", "நீக்கு", "அட்டை கேச் அழி",
    "அட்டை கேச் அழிக்கப்பட்டது", "டெலிமெட்ரி இல்லை. பயன்படுத்தும்போது மட்டுமே இணையம்."
]);

// 19. Yue Chinese (Cantonese)
def_lang!(STR_YUE, [
    "通用模組下載器", "遊戲", "遊戲庫", "設定",
    "搜尋", "模組名、檔案或版本 (1.20.1)", "篩選遊戲...", "重新掃描",
    "掃描緊遊戲...", "搵唔到遊戲。請開設定加遊戲資料夾。", "隻遊戲", "模組資料夾",
    "資料夾已設好", "未設定", "揀資料夾...", "更改...",
    "揀呢隻遊戲嘅模組資料夾，程式會記住。", "安裝位置", "來源 — 最多模組排先", "個模組",
    "次下載", "熱門模組：", "搜尋結果：", "搵唔到符合嘅模組。",
    "開網頁", "下載落資料夾", "下載緊", "已儲存",
    "下載失敗", "錯誤", "跟 Windows 啟動", "語言",
    "搜尋 50 種語言...", "API 密鑰（只存本機）", "儲存密鑰", "離線遊戲資料夾",
    "加遊戲總資料夾...", "加單一遊戲資料夾...", "移除", "清除封面快取",
    "封面快取已清除", "無追蹤遙測。只會喺你瀏覽模組或攞封面時連線。"
]);

// 20. Vietnamese
def_lang!(STR_VI, [
    "Universal Mod Downloader", "Trò chơi", "Thư viện Trò chơi", "Cài đặt",
    "Tìm kiếm", "Tên mod, tệp hoặc phiên bản (1.20.1)", "Lọc trò chơi...", "Quét lại",
    "Đang quét trò chơi...", "Không tìm thấy trò chơi. Mở Cài đặt để thêm thư mục.", "trò chơi", "Thư mục mod",
    "Đã cấu hình", "Chưa thiết lập", "Chọn thư mục...", "Thay đổi...",
    "Chọn thư mục lưu mod cho trò chơi này.", "Cài đặt tại", "Nguồn — Nhiều mod nhất trước", "mod",
    "lượt tải", "Phổ biến trên", "Kết quả cho", "Không tìm thấy mod phù hợp.",
    "Mở trang", "Tải vào thư mục", "Đang tải", "Đã lưu",
    "Tải thất bại", "Lỗi", "Khởi động cùng Windows", "Ngôn ngữ",
    "Tìm 50 ngôn ngữ...", "Khóa API (chỉ lưu cục bộ)", "Lưu khóa", "Thư mục game ngoại tuyến",
    "Thêm thư mục chứa game...", "Thêm thư mục một game...", "Xóa", "Xóa bộ nhớ đệm ảnh bìa",
    "Đã xóa bộ nhớ đệm", "Không thu thập dữ liệu. Chỉ kết nối mạng khi bạn sử dụng."
]);

// 21. Tagalog
def_lang!(STR_TL, [
    "Universal Mod Downloader", "Mga Laro", "Aklatan ng Laro", "Mga Setting",
    "Hanapin", "Pangalan ng mod, file o bersyon (1.20.1)", "Salain ang mga laro...", "I-scan muli",
    "Nagsa-scan ng mga laro...", "Walang nahanap na laro. Buksan ang Mga Setting para magdagdag.", "mga laro", "Folder ng mod",
    "Handa na ang folder", "Hindi nakatakda", "Pumili ng folder...", "Palitan...",
    "Piliin ang folder ng mod para sa larong ito.", "Naka-install sa", "Mga Provider — Pinakamaraming mod", "mods",
    "downloads", "Sikat sa", "Mga resulta para sa", "Walang tugmang mod.",
    "Buksan ang pahina", "I-download sa folder", "Nagda-download", "Nai-save",
    "Nabigo ang download", "Error", "Simulan kasama ang Windows", "Wika",
    "Maghanap sa 50 wika...", "Mga API Key (lokal lang nakaimbak)", "I-save ang mga key", "Offline na Folder ng Laro",
    "Magdagdag ng folder ng mga laro...", "Magdagdag ng isang folder ng laro...", "Alisin", "I-clear ang cover cache",
    "Na-clear ang cover cache", "Walang telemetry. Kumokonekta lang sa internet kapag ginagamit."
]);

// 22. Wu Chinese
def_lang!(STR_WUU, [
    "通用模组下载器", "游戏", "游戏库", "设置",
    "寻", "模组名、文件或版本 (1.20.1)", "筛选游戏...", "重新扫描",
    "勒拉扫描游戏...", "寻弗着游戏。请开设置加游戏文件夹。", "只游戏", "模组文件夹",
    "文件夹已设好", "呒没设置", "选文件夹...", "改...",
    "选只游戏个模组目录，软件会记住个。", "安装地址", "来源 — 模组多排前头", "个模组",
    "趟下载", "热门模组：", "寻着结果：", "呒没符合个模组。",
    "打开网页", "下载到文件夹", "勒拉下载", "已保存",
    "下载失败", "错误", "跟 Windows 启动", "语言",
    "寻 50 种语言...", "API 密钥（仅存本地）", "保存密钥", "离线游戏文件夹",
    "加游戏总文件夹...", "加单个游戏文件夹...", "移脱", "清脱封面缓存",
    "封面缓存清脱哉", "呒没遥测。只勒你用个辰光联网。"
]);

// 23. Korean
def_lang!(STR_KO, [
    "Universal Mod Downloader", "게임", "게임 라이브러리", "설정",
    "검색", "모드 이름, 파일 또는 버전 (1.20.1)", "게임 필터...", "다시 스캔",
    "게임 스캔 중...", "게임을 찾지 못했습니다. 설정에서 폴더를 추가하세요.", "개 게임 발견", "모드 폴더",
    "폴더 준비됨", "미설정", "폴더 선택...", "변경...",
    "이 게임의 모드 폴더를 선택하세요. 게임별로 저장됩니다.", "설치 경로", "제공처 — 모드 수 순", "모드",
    "다운로드", "인기 모드:", "검색 결과:", "일치하는 모드가 없습니다.",
    "페이지 열기", "폴더로 다운로드", "다운로드 중", "저장됨",
    "다운로드 실패", "오류", "Windows 시작 시 실행", "언어",
    "50개 언어 검색...", "API 키 (로컬에만 저장)", "키 저장", "오프라인 게임 폴더",
    "게임 폴더 추가...", "단일 게임 폴더 추가...", "제거", "표지 캐시 지우기",
    "표지 캐시 삭제됨", "원격 측정 없음. 모드 탐색 또는 표지 로드 시에만 네트워크 사용."
]);

// 24. Iranian Persian
def_lang!(STR_FA, [
    "دانلودر جامع ماد", "بازی‌ها", "کتابخانه بازی‌ها", "تنظیمات",
    "جستجو", "نام ماد، فایل یا نسخه (1.20.1)", "فیلتر بازی‌ها...", "اسکن مجدد",
    "در حال جستجوی بازی‌ها...", "بازی‌ای یافت نشد. از تنظیمات پوشه اضافه کنید.", "بازی یافت شد", "پوشه ماد",
    "پوشه آماده است", "تنظیم نشده", "انتخاب پوشه...", "تغییر...",
    "پوشه ماد این بازی را انتخاب کنید.", "مسیر نصب", "منابع — بیشترین ماد اول", "ماد",
    "دانلود", "محبوب در", "نتایج برای", "مادی یافت نشد.",
    "باز کردن صفحه", "دانلود در پوشه", "در حال دانلود", "ذخیره شد",
    "دانلود ناموفق", "خطا", "اجرا با Windows", "زبان",
    "جستجو در 50 زبان...", "کلیدهای API (فقط ذخیره محلی)", "ذخیره کلیدها", "پوشه‌های بازی آفلاین",
    "افزودن پوشه بازی‌ها...", "افزودن پوشه یک بازی...", "حذف", "پاک کردن کش کاورها",
    "کش کاورها پاک شد", "بدون تله‌متری. اتصال اینترنت فقط هنگام استفاده انجام می‌شود."
]);

// 25. Hausa
def_lang!(STR_HA, [
    "Universal Mod Downloader", "Wasanni", "Laburaren Wasanni", "Saituna",
    "Bincika", "Sunan mod, fayil ko sigar (1.20.1)", "Tace wasanni...", "Sake bincike",
    "Ana neman wasanni...", "Ba a sami wasa ba. Bude Saituna don ƙara babban fayil.", "wasanni an samu", "Fayil ɗin mod",
    "Fayil a shirye", "Ba a saita ba", "Zaɓi fayil...", "Canza...",
    "Zaɓi inda za a adana mods na wannan wasan.", "Wurin shigarwa", "Masu bayarwa — Mafi yawan mods", "mods",
    "zazzagewa", "Shahararre a", "Sakamakon", "Ba a sami mod ba.",
    "Buɗe shafi", "Zazzage zuwa fayil", "Ana zazzagewa", "An adana",
    "Zazzagewa ta gaza", "Kuskure", "Fara tare da Windows", "Harshe",
    "Bincika harsuna 50...", "Maɓallan API (a kan wannan PC kaɗai)", "Adana maɓallai", "Fayilolin Wasannin Offline",
    "Ƙara babban fayil na wasanni...", "Ƙara fayil na wasa ɗaya...", "Cire", "Share cache na murfi",
    "An share cache na murfi", "Babu bin diddigi. Intanet ana amfani da shi ne kawai lokacin bincike."
]);

// 26. Egyptian Arabic
def_lang!(STR_ARZ, [
    "محمل المودات الشامل", "الألعاب", "مكتبة الألعاب", "الإعدادات",
    "دوّر", "اسم المود أو الإصدار (1.20.1)", "فلتر الألعاب...", "فحص تاني",
    "بيدور على الألعاب...", "مفيش ألعاب. افتح الإعدادات وضيف فولدر ألعاب.", "ألعاب لقيناها", "فولدر المودات",
    "الفولدر جاهز", "مش متظبط", "اختار فولدر...", "غيّر...",
    "اختار فولدر المودات للعبة دي. هيتحفظ لكل لعبة.", "مكان التسطيب", "المصادر — أكتر مودات الأول", "مودات",
    "تحميلات", "الأشهر على", "نتايج", "مفيش مودات مطابقة.",
    "افتح الصفحة", "نزّل في الفولدر", "جاري التحميل", "اتحفظ",
    "التحميل فشل", "غلط", "اشتغل مع Windows", "اللغة",
    "دور في 50 لغة...", "مفاتيح API (محفوظة على جهازك بس)", "احفظ المفاتيح", "فولدرات الألعاب الأوفلاين",
    "ضيف فولدر ألعاب...", "ضيف فولدر لعبة واحدة...", "امسح", "امسح كاش الأغلفة",
    "كاش الأغلفة اتمسح", "مفيش تتبع. النت بيتستخدم وقت التصفح بس."
]);

// 27. Swahili
def_lang!(STR_SW, [
    "Universal Mod Downloader", "Michezo", "Maktaba ya Michezo", "Mipangilio",
    "Tafuta", "Jina la mod, faili au toleo (1.20.1)", "Chuja michezo...", "Changanua tena",
    "Inatafuta michezo...", "Hakuna michezo. Fungua Mipangilio kuongeza folda.", "michezo imepatikana", "Folda ya mod",
    "Folda tayari", "Haijawekwa", "Chagua folda...", "Badilisha...",
    "Chagua folda ya mod kwa mchezo huu.", "Imewekwa katika", "Watoa huduma — Mod nyingi kwanza", "mods",
    "vipakuliwa", "Maarufu kwenye", "Matokeo ya", "Hakuna mod iliyolingana.",
    "Fungua ukurasa", "Pakua kwenye folda", "Inapakua", "Imehifadhiwa",
    "Upakuaji umeshindwa", "Hitilafu", "Anza na Windows", "Lugha",
    "Tafuta lugha 50...", "Funguo za API (huhifadhiwa hapa tu)", "Hifadhi funguo", "Folda za Michezo Nje ya Mtandao",
    "Ongeza folda ya michezo...", "Ongeza folda ya mchezo mmoja...", "Ondoa", "Futa kashe ya picha",
    "Kashe ya picha imefutwa", "Hakuna ufuatiliaji. Mtandao hutumika unapotafuta tu."
]);

// 28. Javanese
def_lang!(STR_JV, [
    "Universal Mod Downloader", "Dolanan", "Pustaka Dolanan", "Setelan",
    "Golek", "Jeneng mod, berkas utawa versi (1.20.1)", "Saring dolanan...", "Pindai maneh",
    "Nggoleki dolanan...", "Ora ana dolanan. Bukak Setelan kanggo nambah folder.", "dolanan ketemu", "Folder mod",
    "Folder wis siap", "Durung disetel", "Pilih folder...", "Ganti...",
    "Pilih folder mod kanggo dolanan iki.", "Dipasang ing", "Panyedhiya — Mod paling akeh", "mod",
    "undhuhan", "Populer ing", "Asil kanggo", "Ora ana mod sing cocok.",
    "Bukak kaca", "Undhuh menyang folder", "Lagi ngundhuh", "Kasimpen",
    "Gagal ngundhuh", "Kalepatan", "Wiwiti bareng Windows", "Basa",
    "Golek 50 basa...", "Kunci API (disimpen lokal wae)", "Simpen kunci", "Folder Dolanan Offline",
    "Tambah folder dolanan...", "Tambah siji folder dolanan...", "Busak", "Resiki cache sampul",
    "Cache sampul wis resik", "Tanpa telemetri. Internet mung dienggo nalika digunakake."
]);

// 29. Italian
def_lang!(STR_IT, [
    "Universal Mod Downloader", "Giochi", "Libreria Giochi", "Impostazioni",
    "Cerca", "Nome mod, file o versione (1.20.1)", "Filtra giochi...", "Riscansiona",
    "Scansione giochi...", "Nessun gioco trovato. Apri Impostazioni per aggiungere una cartella.", "giochi trovati", "Cartella mod",
    "Cartella pronta", "Non configurata", "Seleziona cartella...", "Cambia...",
    "Scegli dove salvare le mod di questo gioco. Memorizzata per gioco.", "Installato in", "Sorgenti — Più mod prima", "mod",
    "download", "Popolari su", "Risultati per", "Nessuna mod trovata.",
    "Apri pagina", "Scarica nella cartella", "Download in corso", "Salvato",
    "Download fallito", "Errore", "Avvia con Windows", "Lingua",
    "Cerca tra 50 lingue...", "Chiavi API (salvate solo in locale)", "Salva chiavi", "Cartelle Giochi Offline",
    "Aggiungi cartella giochi...", "Aggiungi cartella singolo gioco...", "Rimuovi", "Svuota cache copertine",
    "Cache copertine svuotata", "Nessuna telemetria (conforme privacy UE). Rete usata solo su richiesta."
]);

// 30. Western Punjabi
def_lang!(STR_PNB, [
    "یونیورسل موڈ ڈاؤنلوڈر", "گیمز", "گیم لائبریری", "سیٹنگز",
    "لبھو", "موڈ دا ناں، فائل یا ورژن (1.20.1)", "گیمز فلٹر کرو...", "دوبارہ سکین",
    "گیمز لبھ رہیاں نیں...", "کوئی گیم نئیں لبھی۔ سیٹنگز چ فولڈر پاؤ۔", "گیمز لبھیاں", "موڈ فولڈر",
    "فولڈر تیار اے", "سیٹ نئیں", "فولڈر چنو...", "بدلو...",
    "اس گیم دے موڈز لئی فولڈر چنو۔", "انسٹال تھاں", "فراہم کرن والے — ودھ موڈز پہلے", "موڈز",
    "ڈاؤن لوڈز", "مشہور اتے", "نتیجے برائے", "کوئی موڈ نئیں لبھیا۔",
    "صفحہ کھولو", "فولڈر چ ڈاؤن لوڈ", "ڈاؤن لوڈ ہو رہیا", "محفوظ ہو گیا",
    "ڈاؤن لوڈ فیل", "غلطی", "Windows نال چلاؤ", "بولی",
    "50 بولیاں لبھو...", "API کیز (صرف لوکل محفوظ)", "کیز محفوظ کرو", "آف لائن گیم فولڈرز",
    "گیمز فولڈر پاؤ...", "اک گیم فولڈر پاؤ...", "ہٹاؤ", "کور کیش صاف کرو",
    "کور کیش صاف ہو گیا", "کوئی ٹریکنگ نئیں۔ انٹرنیٹ صرف ورتن ویلے چلدا اے۔"
]);

// 31. Kannada
def_lang!(STR_KN, [
    "ಯೂನಿವರ್ಸಲ್ ಮಾಡ್ ಡೌನ್‌ಲೋಡರ್", "ಗೇಮ್‌ಗಳು", "ಗೇಮ್ ಲೈಬ್ರರಿ", "ಸೆಟ್ಟಿಂಗ್‌ಗಳು",
    "ಹುಡುಕಿ", "ಮಾಡ್ ಹೆಸರು, ಫೈಲ್ ಅಥವಾ ಆವೃತ್ತಿ (1.20.1)", "ಗೇಮ್ ಫಿಲ್ಟರ್...", "ಮರು ಸ್ಕ್ಯಾನ್",
    "ಗೇಮ್‌ಗಳನ್ನು ಸ್ಕ್ಯಾನ್ ಮಾಡುತ್ತಿದೆ...", "ಗೇಮ್ ಕಂಡುಬಂದಿಲ್ಲ. ಫೋಲ್ಡರ್ ಸೇರಿಸಲು ಸೆಟ್ಟಿಂಗ್‌ಗಳನ್ನು ತೆರೆಯಿರಿ.", "ಗೇಮ್‌ಗಳು", "ಮಾಡ್ ಫೋಲ್ಡರ್",
    "ಫೋಲ್ಡರ್ ಸಿದ್ಧ", "ಸೆಟ್ ಆಗಿಲ್ಲ", "ಫೋಲ್ಡರ್ ಆಯ್ಕೆಮಾಡಿ...", "ಬದಲಿಸಿ...",
    "ಈ ಗೇಮ್‌ನ ಮಾಡ್ ಫೋಲ್ಡರ್ ಆಯ್ಕೆಮಾಡಿ.", "ಸ್ಥಾಪಿಸಿದ ಸ್ಥಳ", "ಪೂರೈಕೆದಾರರು — ಹೆಚ್ಚು ಮಾಡ್‌ಗಳು ಮೊದಲು", "ಮಾಡ್‌ಗಳು",
    "ಡೌನ್‌ಲೋಡ್‌ಗಳು", "ಜನಪ್ರಿಯ:", "ಫಲಿತಾಂಶಗಳು:", "ಯಾವುದೇ ಮಾಡ್ ಸಿಗಲಿಲ್ಲ.",
    "ಪುಟ ತೆರೆಯಿರಿ", "ಫೋಲ್ಡರ್‌ಗೆ ಡೌನ್‌ಲೋಡ್", "ಡೌನ್‌ಲೋಡ್ ಆಗುತ್ತಿದೆ", "ಉಳಿಸಲಾಗಿದೆ",
    "ಡೌನ್‌ಲೋಡ್ ವಿಫಲ", "ದೋಷ", "Windows ಜೊತೆ ಪ್ರಾರಂಭಿಸಿ", "ಭಾಷೆ",
    "50 ಭಾಷೆಗಳನ್ನು ಹುಡುಕಿ...", "API ಕೀಗಳು (ಸ್ಥಳೀಯವಾಗಿ ಮಾತ್ರ)", "ಕೀ ಉಳಿಸಿ", "ಆಫ್‌ಲೈನ್ ಗೇಮ್ ಫೋಲ್ಡರ್‌ಗಳು",
    "ಗೇಮ್ಸ್ ಫೋಲ್ಡರ್ ಸೇರಿಸಿ...", "ಒಂದು ಗೇಮ್ ಫೋಲ್ಡರ್ ಸೇರಿಸಿ...", "ತೆಗೆಯಿರಿ", "ಕವರ್ ಕ್ಯಾಶ್ ತೆರವು",
    "ಕವರ್ ಕ್ಯಾಶ್ ತೆರವುಗೊಂಡಿದೆ", "ಟೆಲಿಮೆಟ್ರಿ ಇಲ್ಲ. ಬಳಸುವಾಗ ಮಾತ್ರ ನೆಟ್‌ವರ್ಕ್ ಬಳಕೆಯಾಗುತ್ತದೆ."
]);

// 32. Gujarati
def_lang!(STR_GU, [
    "યુનિવર્સલ મોડ ડાઉનલોડર", "ગેમ્સ", "ગેમ લાઇબ્રેરી", "સેટિંગ્સ",
    "શોધો", "મોડનું નામ, ફાઇલ કે વર્ઝન (1.20.1)", "ગેમ્સ ફિલ્ટર કરો...", "ફરી સ્કેન",
    "ગેમ્સ સ્કેન થઈ રહી છે...", "કોઈ ગેમ મળી નથી. ફોલ્ડર ઉમેરવા સેટિંગ્સ ખોલો.", "ગેમ્સ મળી", "મોડ ફોલ્ડર",
    "ફોલ્ડર તૈયાર", "સેટ નથી", "ફોલ્ડર પસંદ કરો...", "બદલો...",
    "આ ગેમના મોડ્સ માટે ફોલ્ડર પસંદ કરો.", "ઇન્સ્ટોલ સ્થાન", "પ્રદાતાઓ — વધુ મોડ્સ પહેલા", "મોડ્સ",
    "ડાઉનલોડ્સ", "લોકપ્રિય:", "પરિણામો:", "કોઈ મોડ મળ્યો નથી.",
    "પેજ ખોલો", "ફોલ્ડરમાં ડાઉનલોડ", "ડાઉનલોડ થઈ રહ્યું છે", "સાચવ્યું",
    "ડાઉનલોડ નિષ્ફળ", "ભૂલ", "Windows સાથે શરૂ કરો", "ભાષા",
    "50 ભાષાઓ શોધો...", "API કી (ફક્ત સ્થાનિક સ્ટોર)", "કી સાચવો", "ઓફલાઇન ગેમ ફોલ્ડર્સ",
    "ગેમ્સ ફોલ્ડર ઉમેરો...", "એક ગેમ ફોલ્ડર ઉમેરો...", "દૂર કરો", "કવર કેશ સાફ કરો",
    "કવર કેશ સાફ થયો", "કોઈ ટેલિમેટ્રી નથી. ઉપયોગ સમયે જ નેટવર્ક વપરાય છે."
]);

// 33. Thai
def_lang!(STR_TH, [
    "Universal Mod Downloader", "เกม", "คลังเกม", "การตั้งค่า",
    "ค้นหา", "ชื่อม็อด ไฟล์ หรือเวอร์ชัน (1.20.1)", "กรองเกม...", "สแกนใหม่",
    "กำลังสแกนเกม...", "ไม่พบเกม เปิดการตั้งค่าเพื่อเพิ่มโฟลเดอร์เกม", "เกมที่พบ", "โฟลเดอร์ม็อด",
    "โฟลเดอร์พร้อมใช้งาน", "ยังไม่ได้ตั้งค่า", "เลือกโฟลเดอร์...", "เปลี่ยน...",
    "เลือกโฟลเดอร์สำหรับเก็บม็อดของเกมนี้", "ติดตั้งอยู่ที่", "แหล่งม็อด — เรียงตามจำนวนม็อด", "ม็อด",
    "ดาวน์โหลด", "ยอดนิยมบน", "ผลลัพธ์สำหรับ", "ไม่พบม็อดที่ตรงกัน",
    "เปิดหน้าเว็บ", "ดาวน์โหลดลงโฟลเดอร์", "กำลังดาวน์โหลด", "บันทึกแล้ว",
    "ดาวน์โหลดล้มเหลว", "ข้อผิดพลาด", "เริ่มพร้อม Windows", "ภาษา",
    "ค้นหา 50 ภาษา...", "คีย์ API (เก็บไว้ในเครื่องเท่านั้น)", "บันทึกคีย์", "โฟลเดอร์เกมออฟไลน์",
    "เพิ่มโฟลเดอร์รวมเกม...", "เพิ่มโฟลเดอร์เกมเดี่ยว...", "ลบออก", "ล้างแคชภาพปก",
    "ล้างแคชภาพปกแล้ว", "ไม่มีการเก็บข้อมูลผู้ใช้ เชื่อมต่อเครือข่ายเมื่อใช้งานเท่านั้น"
]);

// 34. Amharic
def_lang!(STR_AM, [
    "Universal Mod Downloader", "ጨዋታዎች", "የጨዋታ ቤተ-መጻሕፍት", "ቅንብሮች",
    "ፈልግ", "የሞድ ስም ወይም ሥሪት (1.20.1)", "ጨዋታዎችን አጣራ...", "እንደገና ቃኝ",
    "ጨዋታዎችን በመቃኘት ላይ...", "ምንም ጨዋታ አልተገኘም። አቃፊ ለማከል ቅንብሮችን ይክፈቱ።", "ጨዋታዎች ተገኝተዋል", "የሞድ አቃፊ",
    "አቃፊ ዝግጁ ነው", "አልተዘጋጀም", "አቃፊ ምረጥ...", "ቀይር...",
    "ለዚህ ጨዋታ የሞድ አቃፊ ይምረጡ።", "የተጫነበት", "አቅራቢዎች — ብዙ ሞዶች ቀድመው", "ሞዶች",
    "ውርዶች", "ታዋቂ በ", "ውጤቶች ለ", "ምንም ሞድ አልተገኘም።",
    "ገጽ ክፈት", "ወደ አቃፊ አውርድ", "በማውረድ ላይ", "ተቀምጧል",
    "ማውረድ አልተሳካም", "ስህተት", "ከWindows ጋር ጀምር", "ቋንቋ",
    "50 ቋንቋዎችን ፈልግ...", "API ቁልፎች (በዚህ ኮምፒውተር ብቻ)", "ቁልፎችን አስቀምጥ", "ከመስመር ውጭ የጨዋታ አቃፊዎች",
    "የጨዋታዎች አቃፊ አክል...", "የአንድ ጨዋታ አቃፊ አክል...", "አስወግድ", "የሽፋን መሸጎጫ አጽዳ",
    "መሸጎጫ ጸድቷል", "ምንም ክትትል የለም። ኢንተርኔት የሚጠቀመው ሲጠቀሙ ብቻ ነው።"
]);

// 35. Bhojpuri
def_lang!(STR_BHO, [
    "यूनिवर्सल मॉड डाउनलोडर", "गेम", "गेम लाइब्रेरी", "सेटिंग",
    "खोजीं", "मॉड नाम, फाइल या वर्जन (1.20.1)", "गेम छांटीं...", "फेर स्कैन",
    "गेम खोजाता...", "कवनो गेम ना मिलल। सेटिंग से फोल्डर जोड़ीं।", "गेम मिलल", "मॉड फोल्डर",
    "फोल्डर तइयार बा", "सेट नइखे", "फोल्डर चुनीं...", "बदलीं...",
    "ई गेम के मॉड खातिर फोल्डर चुनीं।", "इंस्टॉल जगह", "प्रदाता — सबसे जादा मॉड पहिले", "मॉड",
    "डाउनलोड", "लोकप्रिय:", "नतीजा:", "कवनो मॉड ना मिलल।",
    "पेज खोलीं", "फोल्डर में डाउनलोड", "डाउनलोड होता", "सेव भइल",
    "डाउनलोड फेल", "गलती", "Windows संगे शुरू करीं", "भाषा",
    "50 भाषा खोजीं...", "API चाबी (खाली एही पीसी में)", "चाबी सेव करीं", "ऑफलाइन गेम फोल्डर",
    "गेम फोल्डर जोड़ीं...", "एक गेम फोल्डर जोड़ीं...", "हटाईं", "कवर कैश साफ करीं",
    "कवर कैश साफ भइल", "कवनो ट्रैकिंग नइखे। नेट खाली इस्तेमाल के समय लागेला।"
]);

// 36. Eastern Punjabi
def_lang!(STR_PA, [
    "ਯੂਨੀਵਰਸਲ ਮੋਡ ਡਾਊਨਲੋਡਰ", "ਗੇਮਾਂ", "ਗੇਮ ਲਾਇਬ੍ਰੇਰੀ", "ਸੈਟਿੰਗਾਂ",
    "ਖੋਜੋ", "ਮੋਡ ਨਾਮ, ਫਾਈਲ ਜਾਂ ਵਰਜ਼ਨ (1.20.1)", "ਗੇਮਾਂ ਫਿਲਟਰ ਕਰੋ...", "ਮੁੜ ਸਕੈਨ",
    "ਗੇਮਾਂ ਸਕੈਨ ਹੋ ਰਹੀਆਂ ਹਨ...", "ਕੋਈ ਗੇਮ ਨਹੀਂ ਮਿਲੀ। ਫੋਲਡਰ ਜੋੜਨ ਲਈ ਸੈਟਿੰਗਾਂ ਖੋਲ੍ਹੋ।", "ਗੇਮਾਂ ਮਿਲੀਆਂ", "ਮੋਡ ਫੋਲਡਰ",
    "ਫੋਲਡਰ ਤਿਆਰ", "ਸੈੱਟ ਨਹੀਂ", "ਫੋਲਡਰ ਚੁਣੋ...", "ਬਦਲੋ...",
    "ਇਸ ਗੇਮ ਦੇ ਮੋਡਾਂ ਲਈ ਫੋਲਡਰ ਚੁਣੋ।", "ਇੰਸਟਾਲ ਟਿਕਾਣਾ", "ਪ੍ਰਦਾਤਾ — ਵੱਧ ਮੋਡ ਪਹਿਲਾਂ", "ਮੋਡ",
    "ਡਾਊਨਲੋਡ", "ਪ੍ਰਸਿੱਧ:", "ਨਤੀਜੇ:", "ਕੋਈ ਮੋਡ ਨਹੀਂ ਮਿਲਿਆ।",
    "ਪੰਨਾ ਖੋਲ੍ਹੋ", "ਫੋਲਡਰ ਵਿੱਚ ਡਾਊਨਲੋਡ", "ਡਾਊਨਲੋਡ ਹੋ ਰਿਹਾ ਹੈ", "ਸੰਭਾਲਿਆ ਗਿਆ",
    "ਡਾਊਨਲੋਡ ਅਸਫਲ", "ਗਲਤੀ", "Windows ਨਾਲ ਸ਼ੁਰੂ ਕਰੋ", "ਭਾਸ਼ਾ",
    "50 ਭਾਸ਼ਾਵਾਂ ਖੋਜੋ...", "API ਕੁੰਜੀਆਂ (ਸਿਰਫ਼ ਲੋਕਲ)", "ਕੁੰਜੀਆਂ ਸੰਭਾਲੋ", "ਆਫਲਾਈਨ ਗੇਮ ਫੋਲਡਰ",
    "ਗੇਮਾਂ ਫੋਲਡਰ ਜੋੜੋ...", "ਇੱਕ ਗੇਮ ਫੋਲਡਰ ਜੋੜੋ...", "ਹਟਾਓ", "ਕਵਰ ਕੈਸ਼ ਸਾਫ਼ ਕਰੋ",
    "ਕਵਰ ਕੈਸ਼ ਸਾਫ਼ ਹੋ ਗਿਆ", "ਕੋਈ ਟੈਲੀਮੈਟਰੀ ਨਹੀਂ। ਨੈੱਟਵਰਕ ਸਿਰਫ਼ ਵਰਤੋਂ ਵੇਲੇ ਚੱਲਦਾ ਹੈ।"
]);

// 37. Min Nan Chinese
def_lang!(STR_NAN, [
    "通用模組下載器", "遊戲", "遊戲庫", "設定",
    "揣", "模組名、檔案抑版本 (1.20.1)", "篩選遊戲...", "重掃描",
    "當咧掃描遊戲...", "揣無遊戲。請開設定加遊戲資料夾。", "款遊戲", "模組資料夾",
    "資料夾設定好矣", "未設定", "揀資料夾...", "換...",
    "揀這个遊戲的模組資料夾，系統會記起來。", "安裝所在", "來源 — 上濟模組排頭前", "个模組",
    "擺下載", "熱門模組：", "結果：", "揣無相合的模組。",
    "開網頁", "下載到資料夾", "當咧下載", "存好矣",
    "下載失敗", "錯誤", "綴 Windows 啟動", "語言",
    "揣 50 種語言...", "API 鎖匙（干焦存本機）", "存鎖匙", "離線遊戲資料夾",
    "加遊戲總資料夾...", "加單一遊戲資料夾...", "提掉", "清掉封面快取",
    "封面快取清好矣", "無追蹤遙測。干焦你用的時才連線。"
]);

// 38. Jin Chinese
def_lang!(STR_CJY, [
    "通用模组下载器", "游戏", "游戏库", "设置",
    "寻", "模组名、文件或版本 (1.20.1)", "筛选游戏...", "重新扫描",
    "正扫描游戏哩...", "寻不见游戏。开设置加个游戏文件夹。", "个游戏", "模组文件夹",
    "文件夹弄好咧", "没设置", "选文件夹...", "改...",
    "选这游戏的模组目录，软件给记着。", "安装位置", "来源 — 模组多在前", "个模组",
    "回下载", "热门模组：", "结果：", "寻不见合意的模组。",
    "开网页", "下载到文件夹", "正下载哩", "存住咧",
    "下载失败", "出错", "跟 Windows 启动", "语言",
    "寻 50 种语言...", "API 密钥（只存本机）", "保存密钥", "离线游戏文件夹",
    "加游戏总文件夹...", "加单个游戏文件夹...", "删掉", "清封面缓存",
    "封面缓存清咧", "没遥测。只用的时候才联网。"
]);

// 39. Yoruba
def_lang!(STR_YO, [
    "Universal Mod Downloader", "Àwọn Eré", "Àkójọ Eré", "Ètò",
    "Wá", "Orúkọ mod, fáìlì tàbí ẹ̀yà (1.20.1)", "Ṣẹ́ àwọn eré...", "Àtúnwá",
    "Ń wá àwọn eré...", "Kò sí eré. Ṣí Ètò láti fi fọ́ldà kún un.", "àwọn eré tí a rí", "Fọ́ldà mod",
    "Fọ́ldà ti ṣetán", "Kò tíì ṣètò", "Yan fọ́ldà...", "Yí padà...",
    "Yan ibi tí àwọn mod eré yìí yóò wà.", "Ibi ìfisílẹ̀", "Àwọn olùpèsè — Mod púpọ̀ jù", "mods",
    "ìgbàsílẹ̀", "Gbajúmọ̀ lórí", "Èsì fún", "Kò sí mod tó bá a mu.",
    "Ṣí ojú-ewé", "Gbà sí fọ́ldà", "Ń gba sílẹ̀", "Ti fipamọ́",
    "Ìgbàsílẹ̀ kùnà", "Àṣìṣe", "Bẹ̀rẹ̀ pẹ̀lú Windows", "Èdè",
    "Wá nínú èdè 50...", "Kọ́kọ́rọ́ API (fipamọ́ lórí ẹ̀rọ nìkan)", "Fi kọ́kọ́rọ́ pamọ́", "Fọ́ldà Eré Àìní-íńtánẹ́ẹ̀tì",
    "Fi fọ́ldà eré kún un...", "Fi fọ́ldà eré kan kún un...", "Yọ kúrò", "Pa àkójọ ìbòrí rẹ́",
    "Àkójọ ìbòrí ti parẹ́", "Kò sí ìtọpinpin. Nẹ́tíwọ́ọ̀kì ń ṣiṣẹ́ nígbà tí o bá lò ó nìkan."
]);

// 40. Hakka Chinese
def_lang!(STR_HAK, [
    "通用模組下載器", "遊戲", "遊戲庫", "設定",
    "尋", "模組名、檔案抑版本 (1.20.1)", "篩選遊戲...", "重新掃描",
    "當在掃描遊戲...", "尋毋著遊戲。請開設定加遊戲資料夾。", "隻遊戲", "模組資料夾",
    "資料夾設好咧", "吂設定", "選資料夾...", "改...",
    "選這隻遊戲个模組資料夾，程式會記下來。", "安裝位所", "來源 — 最多模組排頭前", "個模組",
    "擺下載", "熱門模組：", "結果：", "尋毋著合用个模組。",
    "開網頁", "下載到資料夾", "當在下載", "存好咧",
    "下載失敗", "錯誤", "跈 Windows 啟動", "語言",
    "尋 50 種語言...", "API 鎖匙（單淨存本機）", "存鎖匙", "離線遊戲資料夾",
    "加遊戲總資料夾...", "加單隻遊戲資料夾...", "移走", "清掉封面快取",
    "封面快取清好咧", "無遙測。單淨在你用个時節正連線。"
]);

// 41. Burmese
def_lang!(STR_MY, [
    "Universal Mod Downloader", "ဂိမ်းများ", "ဂိမ်းစာကြည့်တိုက်", "ဆက်တင်များ",
    "ရှာဖွေရန်", "Mod အမည်၊ ဖိုင် သို့မဟုတ် ဗားရှင်း (1.20.1)", "ဂိမ်းစစ်ထုတ်ရန်...", "ပြန်စကန်ဖတ်",
    "ဂိမ်းများ ရှာဖွေနေသည်...", "ဂိမ်းမတွေ့ပါ။ ဖိုဒါထည့်ရန် ဆက်တင်ဖွင့်ပါ။", "ဂိမ်းတွေ့ရှိ", "Mod ဖိုဒါ",
    "ဖိုဒါ အသင့်ဖြစ်", "မသတ်မှတ်ရသေး", "ဖိုဒါရွေးပါ...", "ပြောင်းရန်...",
    "ဤဂိမ်း၏ Mod ဖိုဒါကို ရွေးချယ်ပါ။", "ထည့်သွင်းထားရာ", "ဝန်ဆောင်မှုများ — Mod အများဆုံးဦးစားပေး", "mods",
    "ဒေါင်းလုဒ်", "လူကြိုက်များသော", "ရလဒ်များ", "ကိုက်ညီသော Mod မတွေ့ပါ။",
    "စာမျက်နှာဖွင့်", "ဖိုဒါသို့ ဒေါင်းလုဒ်", "ဒေါင်းလုဒ်လုပ်နေသည်", "သိမ်းဆည်းပြီး",
    "ဒေါင်းလုဒ်မအောင်မြင်", "အမှား", "Windows နှင့်အတူ စတင်", "ဘာသာစကား",
    "ဘာသာစကား 50 ရှာရန်...", "API ကီးများ (စက်တွင်းသာ သိမ်းသည်)", "ကီးသိမ်းရန်", "အော့ဖ်လိုင်း ဂိမ်းဖိုဒါများ",
    "ဂိမ်းဖိုဒါ ထည့်ရန်...", "ဂိမ်းတစ်ခု ဖိုဒါထည့်ရန်...", "ဖယ်ရှား", "ကာဗာကက်ရှ် ရှင်းရန်",
    "ကာဗာကက်ရှ် ရှင်းပြီး", "ခြေရာခံမှု မရှိပါ။ အသုံးပြုချိန်တွင်သာ အင်တာနက်ချိတ်ဆက်သည်။"
]);

// 42. Sudanese Arabic
def_lang!(STR_APD, [
    "محمل المودات الشامل", "الألعاب", "مكتبة الألعاب", "الإعدادات",
    "فتّش", "اسم المود أو الإصدار (1.20.1)", "فرز الألعاب...", "فحص تاني",
    "بفتّش في الألعاب...", "ما في ألعاب. افتح الإعدادات وضيف مجلد ألعاب.", "ألعاب لقيناها", "مجلد المودات",
    "المجلد جاهز", "ما مضبوط", "اختار مجلد...", "غيّر...",
    "اختار مجلد المودات للعبة دي.", "مكان التثبيت", "المصادر — أكتر مودات أول", "مودات",
    "تنزيلات", "المشهور في", "نتائج", "ما في مودات مطابقة.",
    "افتح الصفحة", "نزّل في المجلد", "جاري التنزيل", "اتحفظ",
    "التنزيل فشل", "خطأ", "شغّل مع Windows", "اللغة",
    "فتّش في 50 لغة...", "مفاتيح API (محفوظة محلياً بس)", "احفظ المفاتيح", "مجلدات الألعاب الأوفلاين",
    "ضيف مجلد ألعاب...", "ضيف مجلد لعبة واحدة...", "امسح", "امسح كاش الأغلفة",
    "كاش الأغلفة اتمسح", "ما في تتبع. الشبكة بتشتغل وقت الاستخدام بس."
]);

// 43. Polish
def_lang!(STR_PL, [
    "Universal Mod Downloader", "Gry", "Biblioteka Gier", "Ustawienia",
    "Szukaj", "Nazwa moda, plik lub wersja (1.20.1)", "Filtruj gry...", "Skanuj ponownie",
    "Skanowanie gier...", "Nie znaleziono gier. Otwórz Ustawienia, aby dodać folder.", "znalezionych gier", "Folder modów",
    "Folder gotowy", "Nie ustawiono", "Wybierz folder...", "Zmień...",
    "Wybierz folder na mody tej gry. Zapisywany osobno.", "Zainstalowano w", "Źródła — Najwięcej modów", "modów",
    "pobrań", "Popularne na", "Wyniki dla", "Nie znaleziono modów.",
    "Otwórz stronę", "Pobierz do folderu", "Pobieranie", "Zapisano",
    "Błąd pobierania", "Błąd", "Uruchamiaj z Windows", "Język",
    "Szukaj wśród 50 języków...", "Klucze API (zapisane lokalnie)", "Zapisz klucze", "Foldery gier offline",
    "Dodaj folder z grami...", "Dodaj folder jednej gry...", "Usuń", "Wyczyść pamięć okładek",
    "Pamięć okładek wyczyszczona", "Brak telemetrii (zgodność z RODO). Sieć używana tylko na żądanie."
]);

// 44. Algerian Arabic
def_lang!(STR_ARQ, [
    "محمل المودات الشامل", "الألعاب", "مكتبة الألعاب", "الإعدادات",
    "حوّس", "اسم المود ولا النسخة (1.20.1)", "صفّي الألعاب...", "عاود افحص",
    "راه يحوّس على الألعاب...", "ما كانش ألعاب. حل الإعدادات وزيد دوسيي.", "ألعاب لقيناهم", "دوسيي المودات",
    "الدوسيي واجد", "ماشي مريقل", "خير دوسيي...", "بدّل...",
    "خير دوسيي المودات تاع هاد اللعبة.", "بلاصة التثبيت", "المصادر — بزاف مودات اللول", "مودات",
    "تيليشارجمون", "المعروف في", "نتائج", "ما كانش مودات موافقة.",
    "حل الصفحة", "تيليشارجي للدوسيي", "راه يتيليشارجي", "تسجل",
    "فشل التحميل", "غلط", "خدم مع Windows", "اللغة",
    "حوّس في 50 لغة...", "مفاتيح API (محفوظة عندك برك)", "سجّل المفاتيح", "دوسييات الألعاب أوفلاين",
    "زيد دوسيي ألعاب...", "زيد دوسيي لعبة وحدة...", "نحّي", "امسح كاش الغلافات",
    "كاش الغلافات تمسح", "ما كانش تتبع. الانترنت تخدم غير كي تستعملها."
]);

// 45. Lingala
def_lang!(STR_LN, [
    "Universal Mod Downloader", "Masano", "Ndako ya Masano", "Mibeko",
    "Luka", "Nkombo ya mod, fisyé to vɛrsio (1.20.1)", "Pona masano...", "Tala lisusu",
    "Koluka masano...", "Lisano moko te. Fungola Mibeko mpo na kobakisa dosye.", "masano emonani", "Dosye ya mod",
    "Dosye ebongisami", "Ebongisami te", "Pona dosye...", "Bongola...",
    "Pona dosye ya mod mpo na lisano oyo.", "Esika etyami", "Bisika — Mod mingi liboso", "mods",
    "ba-téléchargement", "Eyebani mingi na", "Mbuma mpo na", "Mod moko te emonani.",
    "Fungola lokasa", "Zwa na dosye", "Kozwa", "Ebombami",
    "Kozwa elongi te", "Libunga", "Banda na Windows", "Lokota",
    "Luka na nkóta 50...", "Bafungola API (ebombami awa kaka)", "Bomba bafungola", "Badosye ya Masano Offline",
    "Bakisa dosye ya masano...", "Bakisa dosye ya lisano moko...", "Longola", "Pɛtola kashe ya bililingi",
    "Kashe epɛtolami", "Kolanda te. Internet esalelamaka kaka ntango osali boluki."
]);

// 46. Uzbek
def_lang!(STR_UZ, [
    "Universal Mod Downloader", "Oʻyinlar", "Oʻyinlar Kutubxonasi", "Sozlamalar",
    "Qidirish", "Mod nomi, fayl yoki versiya (1.20.1)", "Oʻyinlarni filtrlash...", "Qayta skanerlash",
    "Oʻyinlar qidirilmoqda...", "Oʻyin topilmadi. Papka qoʻshish uchun Sozlamalarni oching.", "oʻyin topildi", "Mod papkasi",
    "Papka tayyor", "Sozlanmagan", "Papka tanlash...", "Oʻzgartirish...",
    "Ushbu oʻyin modlari uchun papkani tanlang.", "Oʻrnatilgan joy", "Manbalar — Eng koʻp modlar avval", "mod",
    "yuklab olish", "Ommabop:", "Natijalar:", "Mos mod topilmadi.",
    "Sahifani ochish", "Papkaga yuklash", "Yuklanmoqda", "Saqlandi",
    "Yuklash xatosi", "Xato", "Windows bilan ishga tushirish", "Til",
    "50 tildan qidirish...", "API kalitlari (faqat lokal saqlanadi)", "Kalitlarni saqlash", "Oflayn oʻyin papkalari",
    "Oʻyinlar papkasini qoʻshish...", "Bitta oʻyin papkasini qoʻshish...", "Oʻchirish", "Muqova keshini tozalash",
    "Muqova keshi tozalandi", "Telemetriya yoʻq. Tarmoq faqat foydalanilganda ishlaydi."
]);

// 47. Malayalam
def_lang!(STR_ML, [
    "യൂണിവേഴ്സൽ മോഡ് ഡൗൺലോഡർ", "ഗെയിമുകൾ", "ഗെയിം ലൈബ്രറി", "ക്രമീകരണങ്ങൾ",
    "തിരയുക", "മോഡ് പേര്, ഫയൽ അല്ലെങ്കിൽ പതിപ്പ് (1.20.1)", "ഗെയിമുകൾ ഫിൽട്ടർ...", "വീണ്ടും സ്കാൻ",
    "ഗെയിമുകൾ സ്കാൻ ചെയ്യുന്നു...", "ഗെയിമുകൾ കണ്ടെത്തിയില്ല. ഫോൾഡർ ചേർക്കാൻ ക്രമീകരണങ്ങൾ തുറക്കുക.", "ഗെയിമുകൾ", "മോഡ് ഫോൾഡർ",
    "ഫോൾഡർ തയ്യാർ", "സജ്ജമാക്കിയില്ല", "ഫോൾഡർ തിരഞ്ഞെടുക്കുക...", "മാറ്റുക...",
    "ഈ ഗെയിമിനുള്ള മോഡ് ഫോൾഡർ തിരഞ്ഞെടുക്കുക.", "ഇൻസ്റ്റാൾ ചെയ്തത്", "ദാതാക്കൾ — കൂടുതൽ മോഡുകൾ ആദ്യം", "മോഡുകൾ",
    "ഡൗൺലോഡുകൾ", "ജനപ്രിയം:", "ഫലങ്ങൾ:", "മോഡുകൾ ഒന്നും കണ്ടെത്തിയില്ല.",
    "പേജ് തുറക്കുക", "ഫോൾഡറിലേക്ക് ഡൗൺലോഡ്", "ഡൗൺലോഡ് ചെയ്യുന്നു", "സേവ് ചെയ്തു",
    "ഡൗൺലോഡ് പരാജയപ്പെട്ടു", "പിശക്", "Windows-നൊപ്പം ആരംഭിക്കുക", "ഭാഷ",
    "50 ഭാഷകൾ തിരയുക...", "API കീകൾ (ലോക്കലായി മാത്രം)", "കീകൾ സേവ് ചെയ്യുക", "ഓഫ്‌ലൈൻ ഗെയിം ഫോൾഡറുകൾ",
    "ഗെയിംസ് ഫോൾഡർ ചേർക്കുക...", "ഒരു ഗെയിം ഫോൾഡർ ചേർക്കുക...", "നീക്കം ചെയ്യുക", "കവർ കാഷ് മായ്ക്കുക",
    "കവർ കാഷ് മായ്ച്ചു", "ടെലിമെട്രി ഇല്ല. ഉപയോഗിക്കുമ്പോൾ മാത്രം നെറ്റ്‌വർക്ക് ഉപയോഗിക്കുന്നു."
]);

// 48. Oromo
def_lang!(STR_OM, [
    "Universal Mod Downloader", "Taphoota", "Kuusaa Taphootaa", "Qindaa'ina",
    "Barbaadi", "Maqaa mod, faayilii ykn gosa (1.20.1)", "Taphoota calali...", "Irra deebi'ii sakatta'i",
    "Taphoota sakatta'aa jira...", "Taphni hin argamne. Qindaa'ina banii galfata ida'i.", "taphoota argaman", "Galfata mod",
    "Galfatni qophaa'aa dha", "Hin qindaa'ine", "Galfata filadhu...", "Jijjiiri...",
    "Galfata mod tapha kanaaf filadhu.", "Bakka fe'ame", "Dhiyeessitoota — Mod baay'ee dura", "mods",
    "buufama", "Beekamaa irra", "Bu'aa", "Mod walsimu hin argamne.",
    "Fuula bani", "Galfatatti buusi", "Buusaa jira", "Olkaa'ameera",
    "Buusuun hin milkoofne", "Dogoggora", "Windows waliin jalqabi", "Afaan",
    "Afaanota 50 barbaadi...", "Furtuuwwan API (kompiitara kana qofa)", "Furtuu olkaa'i", "Galfata Taphoota Oflaayinii",
    "Galfata taphootaa ida'i...", "Galfata tapha tokkoo ida'i...", "Haqi", "Kuusaa uwwisaa qulqulleessi",
    "Kuusaan uwwisaa qulqullaa'eera", "Hordoffiin hin jiru. Neetworkiin yeroo fayyadamtu qofa hojjeta."
]);

// 49. Maithili
def_lang!(STR_MAI, [
    "यूनिवर्सल मॉड डाउनलोडर", "गेम", "गेम लाइब्रेरी", "सेटिंग्स",
    "खोजू", "मॉड नाम, फाइल वा संस्करण (1.20.1)", "गेम छांटू...", "पुनः स्कैन",
    "गेम स्कैन भऽ रहल अछि...", "कोनो गेम नहि भेटल। फोल्डर जोड़बाक लेल सेटिंग्स खोलू।", "गेम भेटल", "मॉड फोल्डर",
    "फोल्डर तैयार अछि", "सेट नहि अछि", "फोल्डर चुनू...", "बदलू...",
    "एहि गेम केर मॉड फोल्डर चुनू।", "इंस्टॉल स्थान", "प्रदाता — बेसी मॉड पहिने", "मॉड",
    "डाउनलोड", "लोकप्रिय:", "परिणाम:", "कोनो मॉड नहि भेटल।",
    "पृष्ठ खोलू", "फोल्डर मे डाउनलोड", "डाउनलोड भऽ रहल अछि", "सहेजल गेल",
    "डाउनलोड असफल", "त्रुटि", "Windows संग शुरू करू", "भाषा",
    "50 भाषा खोजू...", "API कुंजी (केवल स्थानीय संग्रह)", "कुंजी सहेजू", "ऑफलाइन गेम फोल्डर",
    "गेम फोल्डर जोड़ू...", "एक गेम फोल्डर जोड़ू...", "हटाउ", "कवर कैश साफ करू",
    "कवर कैश साफ भेल", "कोनो टेलीमेट्री नहि। उपयोग केर समय मात्र नेटवर्क प्रयुक्त होइत अछि।"
]);

// 50. Ukrainian
def_lang!(STR_UK, [
    "Universal Mod Downloader", "Ігри", "Бібліотека ігор", "Налаштування",
    "Пошук", "Назва мода, файл або версія (1.20.1)", "Фільтр ігор...", "Оновити",
    "Сканування ігор...", "Ігор не знайдено. Відкрийте Налаштування, щоб додати папку.", "ігор знайдено", "Папка модів",
    "Папка готова", "Не налаштовано", "Вибрати папку...", "Змінити...",
    "Виберіть папку для модів цієї гри. Зберігається окремо.", "Встановлено в", "Джерела — найбільше модів", "модів",
    "завантажень", "Популярне на", "Результати для", "Модів не знайдено.",
    "Відкрити сторінку", "Завантажити в папку", "Завантаження", "Збережено",
    "Помилка завантаження", "Помилка", "Запускати з Windows", "Мова",
    "Пошук серед 50 мов...", "API-ключі (зберігаються локально)", "Зберегти ключі", "Локальні папки ігор",
    "Додати папку з іграми...", "Додати папку однієї гри...", "Видалити", "Очистити кеш обкладинок",
    "Кеш обкладинок очищено", "Без телеметрії (приватність ЄС). Мережа використовується лише за запитом."
]);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn has_exact_50_unique_languages() {
        assert_eq!(ALL_LANGS.len(), 50);
        let mut codes = HashSet::new();
        for m in ALL_LANGS {
            assert!(codes.insert(m.code), "duplicate code {}", m.code);
            assert_eq!(Lang::from_code(m.code), m.lang);
            assert!(!m.lang.strings().app_title.is_empty());
        }
    }
}
