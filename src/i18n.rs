//! Every text the user sees, in every language.
//!
//! To add a language: add it to [`Lang`] and [`Lang::ALL`], then follow the compiler.
//! In texts, `{}` is replaced with the device or error they are about.

use serde::{Deserialize, Serialize};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Lang {
    #[serde(rename = "en")]
    English,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "pt-BR")]
    Portuguese,
    #[serde(rename = "zh-CN")]
    Chinese,
    #[serde(rename = "ja")]
    Japanese,
    #[serde(rename = "ko")]
    Korean,
}

pub struct Texts {
    pub calm: &'static str,
    pub loud: &'static str,
    pub paused: &'static str,
    pub no_microphone: &'static str,
    pub silent_microphone: &'static str,
    pub limit: &'static str,
    pub limit_hint: &'static str,
    pub microphone: &'static str,
    pub output: &'static str,
    pub windows_default: &'static str,
    pub sound: &'static str,
    pub default_sound: &'static str,
    pub choose_sound: &'static str,
    pub audio_files: &'static str,
    pub volume: &'static str,
    pub test: &'static str,
    pub pause: &'static str,
    pub resume: &'static str,
    pub language: &'static str,
    pub same_as_windows: &'static str,
    pub close_hint: &'static str,
    pub open: &'static str,
    pub exit: &'static str,
    pub microphone_error: &'static str,
    pub output_fallback: &'static str,
    pub output_error: &'static str,
    pub sound_error: &'static str,
    pub save_error: &'static str,
    pub start_error: &'static str,
}

impl Lang {
    pub const ALL: [Lang; 8] = [
        Lang::English,
        Lang::German,
        Lang::Spanish,
        Lang::French,
        Lang::Portuguese,
        Lang::Chinese,
        Lang::Japanese,
        Lang::Korean,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Lang::English => "English",
            Lang::German => "Deutsch",
            Lang::Spanish => "Español",
            Lang::French => "Français",
            Lang::Portuguese => "Português (Brasil)",
            Lang::Chinese => "简体中文",
            Lang::Japanese => "日本語",
            Lang::Korean => "한국어",
        }
    }

    /// The tag fonts are looked up with: Chinese and Japanese write the same characters
    /// in different ways.
    pub fn font_locale(self) -> &'static str {
        match self {
            Lang::Chinese => "zh-Hans",
            Lang::Japanese => "ja",
            Lang::Korean => "ko",
            _ => "en",
        }
    }

    /// The language Windows itself is shown in, or English if there is no translation.
    pub fn of_windows() -> Lang {
        Lang::from_windows_id(unsafe { GetUserDefaultUILanguage() })
    }

    fn from_windows_id(id: u16) -> Lang {
        // The low ten bits are the language, the others the country.
        match id & 0x3ff {
            0x07 => Lang::German,
            0x0a => Lang::Spanish,
            0x0c => Lang::French,
            0x16 => Lang::Portuguese,
            0x04 => Lang::Chinese,
            0x11 => Lang::Japanese,
            0x12 => Lang::Korean,
            _ => Lang::English,
        }
    }

    pub fn texts(self) -> &'static Texts {
        match self {
            Lang::English => &EN,
            Lang::German => &DE,
            Lang::Spanish => &ES,
            Lang::French => &FR,
            Lang::Portuguese => &PT,
            Lang::Chinese => &ZH,
            Lang::Japanese => &JA,
            Lang::Korean => &KO,
        }
    }
}

static EN: Texts = Texts {
    calm: "Comfortable volume",
    loud: "You are speaking loudly",
    paused: "Paused",
    no_microphone: "No microphone",
    silent_microphone: "No sound coming in. Is the microphone muted or off?",
    limit: "Limit",
    limit_hint: "Speak normally and set the limit a little above the gray mark, which shows your recent peak.",
    microphone: "Microphone",
    output: "Play the alert on",
    windows_default: "Windows default",
    sound: "Alert sound",
    default_sound: "Default (two soft notes)",
    choose_sound: "Choose a file…",
    audio_files: "Audio files",
    volume: "Alert volume",
    test: "Test sound",
    pause: "Pause",
    resume: "Resume",
    language: "Language",
    same_as_windows: "Same as Windows",
    close_hint: "Closing this window keeps Lodab in the system tray. To quit, right-click its icon and pick Exit.",
    open: "Open",
    exit: "Exit",
    microphone_error: "Microphone not available: {}",
    output_fallback: "“{}” is not available, so the alert plays on the Windows default.",
    output_error: "Could not play the alert: {}",
    sound_error: "Could not use this sound, so the default one plays: {}",
    save_error: "Could not save the settings: {}",
    start_error: "Lodab could not start: {}",
};

static DE: Texts = Texts {
    calm: "Angenehme Lautstärke",
    loud: "Du sprichst laut",
    paused: "Pausiert",
    no_microphone: "Kein Mikrofon",
    silent_microphone: "Es kommt kein Ton an. Ist das Mikrofon stumm oder aus?",
    limit: "Grenze",
    limit_hint: "Sprich normal und stelle die Grenze etwas über die graue Markierung, die deinen letzten Spitzenwert zeigt.",
    microphone: "Mikrofon",
    output: "Hinweis abspielen auf",
    windows_default: "Windows-Standard",
    sound: "Hinweiston",
    default_sound: "Standard (zwei sanfte Töne)",
    choose_sound: "Datei auswählen…",
    audio_files: "Audiodateien",
    volume: "Lautstärke des Hinweises",
    test: "Ton testen",
    pause: "Pausieren",
    resume: "Fortsetzen",
    language: "Sprache",
    same_as_windows: "Wie Windows",
    close_hint: "Beim Schließen dieses Fensters bleibt Lodab im Infobereich. Zum Beenden mit der rechten Maustaste auf das Symbol klicken und „Beenden“ wählen.",
    open: "Öffnen",
    exit: "Beenden",
    microphone_error: "Mikrofon nicht verfügbar: {}",
    output_fallback: "„{}“ ist nicht verfügbar, daher wird der Windows-Standard verwendet.",
    output_error: "Der Hinweis konnte nicht abgespielt werden: {}",
    sound_error: "Dieser Ton ist nicht nutzbar, daher wird der Standardton gespielt: {}",
    save_error: "Die Einstellungen konnten nicht gespeichert werden: {}",
    start_error: "Lodab konnte nicht gestartet werden: {}",
};

static ES: Texts = Texts {
    calm: "Volumen tranquilo",
    loud: "Estás hablando alto",
    paused: "En pausa",
    no_microphone: "Sin micrófono",
    silent_microphone: "No llega ningún sonido. ¿El micrófono está silenciado o apagado?",
    limit: "Límite",
    limit_hint: "Habla con normalidad y pon el límite un poco por encima de la marca gris, que muestra tu pico reciente.",
    microphone: "Micrófono",
    output: "Reproducir el aviso en",
    windows_default: "Predeterminado de Windows",
    sound: "Sonido del aviso",
    default_sound: "Predeterminado (dos notas suaves)",
    choose_sound: "Elegir un archivo…",
    audio_files: "Archivos de audio",
    volume: "Volumen del aviso",
    test: "Probar sonido",
    pause: "Pausar",
    resume: "Reanudar",
    language: "Idioma",
    same_as_windows: "Igual que Windows",
    close_hint: "Al cerrar esta ventana, Lodab sigue en la bandeja del sistema. Para salir, haz clic derecho en su icono y elige Salir.",
    open: "Abrir",
    exit: "Salir",
    microphone_error: "Micrófono no disponible: {}",
    output_fallback: "«{}» no está disponible; el aviso suena en el predeterminado de Windows.",
    output_error: "No se pudo reproducir el aviso: {}",
    sound_error: "No se pudo usar este sonido; suena el predeterminado: {}",
    save_error: "No se pudieron guardar los ajustes: {}",
    start_error: "Lodab no pudo iniciarse: {}",
};

static FR: Texts = Texts {
    calm: "Volume agréable",
    loud: "Vous parlez fort",
    paused: "En pause",
    no_microphone: "Pas de microphone",
    silent_microphone: "Aucun son reçu. Le microphone est-il coupé ou éteint ?",
    limit: "Limite",
    limit_hint: "Parlez normalement et placez la limite un peu au-dessus du repère gris, qui indique votre pic récent.",
    microphone: "Microphone",
    output: "Jouer l’alerte sur",
    windows_default: "Par défaut de Windows",
    sound: "Son de l’alerte",
    default_sound: "Par défaut (deux notes douces)",
    choose_sound: "Choisir un fichier…",
    audio_files: "Fichiers audio",
    volume: "Volume de l’alerte",
    test: "Tester le son",
    pause: "Pause",
    resume: "Reprendre",
    language: "Langue",
    same_as_windows: "Comme Windows",
    close_hint: "Si vous fermez cette fenêtre, Lodab reste dans la zone de notification. Pour quitter, faites un clic droit sur son icône puis Quitter.",
    open: "Ouvrir",
    exit: "Quitter",
    microphone_error: "Microphone indisponible : {}",
    output_fallback: "« {} » est indisponible : l’alerte utilise la sortie par défaut de Windows.",
    output_error: "Impossible de jouer l’alerte : {}",
    sound_error: "Impossible d’utiliser ce son, le son par défaut est joué : {}",
    save_error: "Impossible d’enregistrer les réglages : {}",
    start_error: "Lodab n’a pas pu démarrer : {}",
};

static PT: Texts = Texts {
    calm: "Volume tranquilo",
    loud: "Você está falando alto",
    paused: "Pausado",
    no_microphone: "Sem microfone",
    silent_microphone: "Nenhum som chegando. O microfone está mudo ou desligado?",
    limit: "Limite",
    limit_hint: "Fale normalmente e deixe o limite um pouco acima do risco cinza, que mostra seu pico recente.",
    microphone: "Microfone",
    output: "Tocar o aviso em",
    windows_default: "Padrão do Windows",
    sound: "Som do aviso",
    default_sound: "Padrão (duas notas suaves)",
    choose_sound: "Escolher um arquivo…",
    audio_files: "Arquivos de áudio",
    volume: "Volume do aviso",
    test: "Testar som",
    pause: "Pausar",
    resume: "Retomar",
    language: "Idioma",
    same_as_windows: "Igual ao Windows",
    close_hint: "Fechar esta janela mantém o Lodab na bandeja do sistema. Para encerrar, clique no ícone com o botão direito e escolha Sair.",
    open: "Abrir",
    exit: "Sair",
    microphone_error: "Microfone indisponível: {}",
    output_fallback: "“{}” não está disponível; o aviso toca no padrão do Windows.",
    output_error: "Não foi possível tocar o aviso: {}",
    sound_error: "Não foi possível usar este som; o padrão toca no lugar: {}",
    save_error: "Não foi possível salvar as configurações: {}",
    start_error: "O Lodab não pôde iniciar: {}",
};

static ZH: Texts = Texts {
    calm: "音量适中",
    loud: "你说话声音偏大",
    paused: "已暂停",
    no_microphone: "没有麦克风",
    silent_microphone: "没有收到声音。麦克风是否已静音或关闭？",
    limit: "上限",
    limit_hint: "正常说话，并把上限设在灰色标记稍上方。灰色标记表示你最近的峰值。",
    microphone: "麦克风",
    output: "提示音播放设备",
    windows_default: "Windows 默认设备",
    sound: "提示音",
    default_sound: "默认（两个柔和的音符）",
    choose_sound: "选择文件…",
    audio_files: "音频文件",
    volume: "提示音音量",
    test: "试听",
    pause: "暂停",
    resume: "继续",
    language: "语言",
    same_as_windows: "与 Windows 相同",
    close_hint: "关闭此窗口后，Lodab 仍在系统托盘中运行。要退出，请右键点击图标并选择“退出”。",
    open: "打开",
    exit: "退出",
    microphone_error: "麦克风不可用：{}",
    output_fallback: "“{}”不可用，提示音改用 Windows 默认设备播放。",
    output_error: "无法播放提示音：{}",
    sound_error: "无法使用此声音，改为播放默认提示音：{}",
    save_error: "无法保存设置：{}",
    start_error: "Lodab 无法启动：{}",
};

static JA: Texts = Texts {
    calm: "ちょうどよい音量です",
    loud: "声が大きくなっています",
    paused: "一時停止中",
    no_microphone: "マイクがありません",
    silent_microphone: "音が届いていません。マイクがミュートか電源オフになっていませんか？",
    limit: "上限",
    limit_hint: "普段どおりに話し、最近のピークを示す灰色の印より少し上に上限を設定してください。",
    microphone: "マイク",
    output: "通知音の出力先",
    windows_default: "Windows の既定",
    sound: "通知音",
    default_sound: "既定（やさしい2音）",
    choose_sound: "ファイルを選択…",
    audio_files: "音声ファイル",
    volume: "通知音の音量",
    test: "音を試す",
    pause: "一時停止",
    resume: "再開",
    language: "言語",
    same_as_windows: "Windows と同じ",
    close_hint: "このウィンドウを閉じても、Lodab はシステムトレイで動き続けます。終了するには、アイコンを右クリックして「終了」を選んでください。",
    open: "開く",
    exit: "終了",
    microphone_error: "マイクを使用できません: {}",
    output_fallback: "「{}」を使用できないため、Windows の既定の出力先で鳴らします。",
    output_error: "通知音を再生できませんでした: {}",
    sound_error: "この音を使用できないため、既定の音を鳴らします: {}",
    save_error: "設定を保存できませんでした: {}",
    start_error: "Lodab を起動できませんでした: {}",
};

static KO: Texts = Texts {
    calm: "적당한 음량이에요",
    loud: "목소리가 커요",
    paused: "일시정지됨",
    no_microphone: "마이크 없음",
    silent_microphone: "들어오는 소리가 없어요. 마이크가 음소거되었거나 꺼져 있나요?",
    limit: "한계",
    limit_hint: "평소처럼 말하면서, 최근 최고치를 나타내는 회색 표시보다 조금 위로 한계를 설정하세요.",
    microphone: "마이크",
    output: "알림음 출력 장치",
    windows_default: "Windows 기본값",
    sound: "알림음",
    default_sound: "기본 (부드러운 두 음)",
    choose_sound: "파일 선택…",
    audio_files: "오디오 파일",
    volume: "알림음 음량",
    test: "소리 테스트",
    pause: "일시정지",
    resume: "다시 시작",
    language: "언어",
    same_as_windows: "Windows와 동일",
    close_hint: "이 창을 닫아도 Lodab은 시스템 트레이에서 계속 실행돼요. 끝내려면 아이콘을 마우스 오른쪽 버튼으로 클릭하고 ‘종료’를 선택하세요.",
    open: "열기",
    exit: "종료",
    microphone_error: "마이크를 사용할 수 없음: {}",
    output_fallback: "‘{}’을(를) 사용할 수 없어 Windows 기본 장치로 알림음을 재생해요.",
    output_error: "알림음을 재생할 수 없음: {}",
    sound_error: "이 소리를 사용할 수 없어 기본 알림음을 재생해요: {}",
    save_error: "설정을 저장할 수 없음: {}",
    start_error: "Lodab을 시작할 수 없음: {}",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_language_of_windows() {
        for (id, lang) in [
            (0x0416, Lang::Portuguese),
            (0x0816, Lang::Portuguese),
            (0x0407, Lang::German),
            (0x0c0a, Lang::Spanish),
            (0x0804, Lang::Chinese),
            (0x0409, Lang::English),
            (0x0415, Lang::English), // Polish: not translated
        ] {
            assert_eq!(Lang::from_windows_id(id), lang, "{id:#x}");
        }
    }

    #[test]
    fn texts_about_something_have_one_place_for_it() {
        for lang in Lang::ALL {
            let t = lang.texts();
            for text in [
                t.microphone_error,
                t.output_fallback,
                t.output_error,
                t.sound_error,
                t.save_error,
                t.start_error,
            ] {
                assert_eq!(text.matches("{}").count(), 1, "{lang:?}: {text}");
            }
        }
    }
}
