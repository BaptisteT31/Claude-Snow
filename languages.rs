// IDs are stored in the user's Windows registry. Never renumber an existing entry.
// Labels follow the order used by the tray menu: storm, clear, pause, startup, language, quit.
pub struct Language {
    pub id: u32,
    pub name: &'static str,
    pub labels: [&'static str; 6],
}

pub const FIRST_LANGUAGE: usize = 6;

impl Language {
    pub fn from_id(id: u32) -> &'static Self {
        LANGUAGES.iter().find(|lang| lang.id == id).unwrap_or(&LANGUAGES[0])
    }

    pub fn command(&self) -> usize {
        FIRST_LANGUAGE + self.id as usize
    }

    pub fn from_command(command: usize) -> Option<&'static Self> {
        LANGUAGES.iter().find(|lang| lang.command() == command)
    }
}

// Use native names so the user can always find their way back.
pub static LANGUAGES: &[Language] = &[
    Language { id: 0, name: "English", labels: [
        "Start a storm", "Clear the ground", "Pause",
        "Start with Windows", "Language", "Quit",
    ] },
    Language { id: 1, name: "Français", labels: [
        "Déclencher une tempête", "Effacer la neige au sol", "Pause",
        "Lancer au démarrage de Windows", "Langue", "Quitter",
    ] },
    Language { id: 2, name: "Deutsch", labels: [
        "Schneesturm starten", "Schnee am Boden entfernen", "Pause",
        "Mit Windows starten", "Sprache", "Beenden",
    ] },
    Language { id: 3, name: "Español", labels: [
        "Iniciar una tormenta de nieve", "Quitar la nieve del suelo", "Pausar",
        "Iniciar con Windows", "Idioma", "Salir",
    ] },
    Language { id: 4, name: "Italiano", labels: [
        "Avvia una bufera di neve", "Rimuovi la neve dal suolo", "Pausa",
        "Avvia con Windows", "Lingua", "Esci",
    ] },
    Language { id: 5, name: "Português (Brasil)", labels: [
        "Iniciar uma nevasca", "Limpar a neve do chão", "Pausar",
        "Iniciar com o Windows", "Idioma", "Sair",
    ] },
    Language { id: 6, name: "Português (Portugal)", labels: [
        "Iniciar uma tempestade de neve", "Remover a neve do chão", "Pausa",
        "Iniciar com o Windows", "Idioma", "Sair",
    ] },
    Language { id: 7, name: "简体中文", labels: [
        "开启暴风雪", "清除地面积雪", "暂停",
        "随 Windows 启动", "语言", "退出",
    ] },
    Language { id: 8, name: "繁體中文", labels: [
        "啟動暴風雪", "清除地面積雪", "暫停",
        "隨 Windows 啟動", "語言", "結束",
    ] },
    Language { id: 9, name: "日本語", labels: [
        "吹雪を起こす", "地面の雪を消す", "一時停止",
        "Windows と同時に起動", "言語", "終了",
    ] },
    Language { id: 10, name: "한국어", labels: [
        "눈보라 시작", "쌓인 눈 지우기", "일시 정지",
        "Windows 시작 시 실행", "언어", "종료",
    ] },
    Language { id: 11, name: "Русский", labels: [
        "Начать метель", "Убрать снег с земли", "Пауза",
        "Запускать вместе с Windows", "Язык", "Выход",
    ] },
    Language { id: 12, name: "Українська", labels: [
        "Почати хуртовину", "Прибрати сніг із землі", "Пауза",
        "Запускати разом із Windows", "Мова", "Вийти",
    ] },
    Language { id: 13, name: "Polski", labels: [
        "Wywołaj zamieć", "Usuń śnieg z ziemi", "Wstrzymaj",
        "Uruchamiaj wraz z systemem Windows", "Język", "Zakończ",
    ] },
    Language { id: 14, name: "Nederlands", labels: [
        "Sneeuwstorm starten", "Sneeuw van de grond verwijderen", "Pauzeren",
        "Starten met Windows", "Taal", "Afsluiten",
    ] },
    Language { id: 15, name: "Türkçe", labels: [
        "Kar fırtınası başlat", "Yerdeki karı temizle", "Duraklat",
        "Windows ile başlat", "Dil", "Çıkış",
    ] },
    Language { id: 16, name: "العربية", labels: [
        "بدء عاصفة ثلجية", "إزالة الثلج عن الأرض", "إيقاف مؤقت",
        "التشغيل مع Windows", "اللغة", "خروج",
    ] },
    Language { id: 17, name: "فارسی", labels: [
        "شروع کولاک", "پاک کردن برف روی زمین", "مکث",
        "اجرا هنگام راه‌اندازی ویندوز", "زبان", "خروج",
    ] },
    Language { id: 18, name: "हिन्दी", labels: [
        "बर्फ़ीला तूफ़ान शुरू करें", "ज़मीन से बर्फ़ हटाएँ", "रोकें",
        "Windows के साथ शुरू करें", "भाषा", "बंद करें",
    ] },
    Language { id: 19, name: "বাংলা", labels: [
        "তুষারঝড় শুরু করুন", "মাটির বরফ সরান", "বিরতি",
        "Windows চালু হলে শুরু করুন", "ভাষা", "প্রস্থান",
    ] },
    Language { id: 20, name: "اردو", labels: [
        "برفانی طوفان شروع کریں", "زمین سے برف ہٹائیں", "وقفہ",
        "ونڈوز کے ساتھ شروع کریں", "زبان", "باہر نکلیں",
    ] },
    Language { id: 21, name: "Bahasa Indonesia", labels: [
        "Mulai badai salju", "Bersihkan salju di tanah", "Jeda",
        "Jalankan saat Windows dimulai", "Bahasa", "Keluar",
    ] },
    Language { id: 22, name: "Tiếng Việt", labels: [
        "Bắt đầu bão tuyết", "Dọn tuyết trên mặt đất", "Tạm dừng",
        "Khởi động cùng Windows", "Ngôn ngữ", "Thoát",
    ] },
    Language { id: 23, name: "ไทย", labels: [
        "เริ่มพายุหิมะ", "ล้างหิมะบนพื้น", "หยุดชั่วคราว",
        "เปิดพร้อม Windows", "ภาษา", "ออก",
    ] },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserve_preferences_and_fallback() {
        assert_eq!(Language::from_id(0).name, "English");
        assert_eq!(Language::from_id(1).name, "Français");
        assert_eq!(Language::from_id(u32::MAX).name, "English");
        assert!(Language::from_command(0).is_none());
        assert!(Language::from_command(5).is_none());
        assert!(Language::from_command(usize::MAX).is_none());
    }

    #[test]
    fn menu_and_settings_round_trip() {
        for lang in LANGUAGES {
            assert_eq!(Language::from_command(lang.command()).unwrap().name, lang.name);
            assert_eq!(Language::from_id(lang.id).name, lang.name);
            assert_eq!(LANGUAGES.iter().filter(|other| other.name == lang.name).count(), 1);
            for text in lang.labels.iter().chain([&lang.name]) {
                assert!(!text.trim().is_empty() && !text.contains(['\0', '\u{fffd}']));
            }
        }
    }
}
