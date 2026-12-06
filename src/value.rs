
// usually keep unchanged
//
//
pub const ATOZ_STRING:              &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
pub const DEFAULT_MONO_STRING:      &str = "FOURSCEANDVYGBHIJKLMPQTWXZ"; // literally ''.fourscoreandsevenyearsago''
pub const ENTRANCE_MESSAGE:         &str = "XFMDPNF UP RLFZS!"; // WELCOME TO QKEYR
pub const QUITING_MESSAGE:          &str = "TFF ZPV MBUFS!"; // SEE YOU LATER

pub const ENV_STORE_FOLDER:         &str = "QKEYR_LAMBDA";
pub const PRESETS_DIR:              &str = "qkey_presets";
pub const PRESETS_FILE:             &str = "qkeyr_presets.jsonl";
pub const PRESETS_LOCK:             &str = "qkeyr_presets.lock";
//pub const MERGE_FILES: = ;1
pub const BACKUP_NAME:              &str = "lambda_presets_copy_";


pub const KAPPA_SCORE: f64 = 0.0667; // ''true'' english score
// Index of Coincidence table
//
//
pub const SCORE_AFFINITY: [(&str, f64); 48] = [
    ("ORACLE BONE SCRIPT/RONGO-RONGO", 0.010), ("HANZI/RONGO-RONGO", 0.012), ("HANZI/EGYPTIAN", 0.014), ("EGYPTIAN", 0.016),
    ("SUMERIAN/EGYPTIAN", 0.018), ("SUMERIAN", 0.020), ("SUMERIAN/AKKADIAN", 0.022), ("AKKADIAN/MAYAN", 0.024),
    ("MAYAN/HITTITE", 0.026), ("HITTITE", 0.028), ("BASE-64/LINEAR B", 0.030), ("TIBETAN/THAI", 0.032),
    ("AMHARIC/NEPALI", 0.034), ("SANSKRIT/MANCHU", 0.036), ("GUJARATI/PUNJABI", 0.038), ("KANJI/HINDI", 0.040),
    ("BENGALI/CREE", 0.042), ("INUKTUIT/YI", 0.044), ("TIFINAGH/CHEROKEE", 0.046), ("MONGOLIAN", 0.048),
    ("RUNIC/VIGESIMAL", 0.050), ("GOTHIC", 0.052), ("RUSSIAN/UKRAINIAN", 0.054), ("MAGYARSKOG", 0.056),
    ("KATAKANA/CZECH", 0.058), ("POLISH/HIRAGANA", 0.060), ("ROMAJI/LOJBAN", 0.062), ("SERBIAN/HANGUL", 0.064),
    ("ENGLISH/HEXADECIMAL", 0.066), ("GREEK/ESPERANTO", 0.068), ("LATIN/TURKIC", 0.070), ("NEO-LATIN/PINYIN", 0.072),
    ("ITALIAN/PORTUGUESE", 0.074), ("GERMAN/ARABIC", 0.076), ("SPANISH/HEBREW", 0.078), ("DUTCH/FLEMISH", 0.080),
    ("WELSH/IRISH", 0.082), ("MALAY/SCOTS", 0.084), ("SWAHILI/YORUBA", 0.086), ("HAUSA/IGBO", 0.088),
    ("BABY TALK/TOKI PONA", 0.090), ("BRAILLE/DECIMAL", 0.100), ("BRAILLE/PENTARY", 0.200), ("RNA?/QUATERNARY", 0.250),
    ("DNA/TERNARY", 0.333), ("BINARY/MORSE", 0.500), ("NOISE/ALIEN", 0.666), ("UNARY/BLANK", 1.000),
];




// can be freely changed
//
//
pub const VERSION_NAME:             &str = " 2026nov '' Myriad Amber ''  Λαμβδα ";



pub const MAX_STEP:                 usize = 32768;
pub const MAX_SPARE:                u32 = 48;

pub const MAX_LOG:                  usize = 4096;
pub const MAX_USE:                  usize = 256;
pub const MAX_BAR:                  usize = 20;
pub const MAX_PERIOD:               usize = 9;

pub const MIN_LETTERS_POOL:         usize = 10; // judge
pub const MIN_LETTERS_MATCH:        usize = 20; // language

pub const COPY_FILE_ON_EXIT:        bool = true;

pub const PAUSE_COUNTER_SHORT:      u64 = 2733;
pub const PAUSE_COUNTER_LONG:       u64 = 6111;

pub const UI_LEFT_PERCENT:          u16 = 63;
pub const UI_SCROLL_STEP:           usize = 10;
pub const UI_LIST_WIDTH:            usize = 30;




/*pub const: = ;
pub const: = ;
pub const: = ;*/
