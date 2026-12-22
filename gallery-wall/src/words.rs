//! The words all seven apps share, in every language they ship.
//!
//! Notes, empty walls and Step back say the same thing the same way everywhere, so their words live
//! here rather than in seven sets of catalogues. Counts are written so that no language needs plural
//! rules ("Layers: 3"); English gets the friendlier sentence.
//!
//! Every translation was written for this crate from the plain meaning of the English. A language that
//! is not listed gets English.

/// Something the shared pieces say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Say {
    /// Take the last step back.
    Undo,
    /// Put it back.
    Redo,
    /// Stop what is running.
    Cancel,
    /// After a failure.
    TryAgain,
    /// A finished step, by the name the history gives it.
    Done,
    /// After Undo.
    Undid,
    /// After Redo.
    Redid,
    /// Undo at the start of the history.
    NothingToUndo,
    /// Redo at the end of the history.
    NothingToRedo,
    /// A command that takes something away, with nothing there to take.
    NothingToRemove,
    /// Layers removed from a document.
    Deleted,
    /// Layers merged or flattened.
    Joined,
    /// The title of an empty canvas.
    BareWall,
    /// What to do about an empty canvas.
    DropHere,
    /// Recent files.
    LeftOff,
    /// New document.
    HangNew,
    /// Open.
    OpenFile,
    /// The hint for Step back.
    StepBack,
    /// On the museum label, while there are unsaved changes.
    NotSaved,
    /// On the museum label.
    Layers,
    /// On the museum label.
    Pages,
    /// On the museum label.
    MadeIn,
}

impl Say {
    pub const ALL: [Say; 22] = [
        Say::Undo,
        Say::Redo,
        Say::Cancel,
        Say::TryAgain,
        Say::Done,
        Say::Undid,
        Say::Redid,
        Say::NothingToUndo,
        Say::NothingToRedo,
        Say::NothingToRemove,
        Say::Deleted,
        Say::Joined,
        Say::BareWall,
        Say::DropHere,
        Say::LeftOff,
        Say::HangNew,
        Say::OpenFile,
        Say::StepBack,
        Say::NotSaved,
        Say::Layers,
        Say::Pages,
        Say::MadeIn,
    ];

    fn row(self) -> &'static [&'static str; 15] {
        match self {
            Say::Undo => &[
                "Undo",
                "Zpět",
                "Rückgängig",
                "Αναίρεση",
                "Deshacer",
                "Annuler",
                "Urungkan",
                "Annulla",
                "取り消す",
                "실행 취소",
                "Cofnij",
                "Desfazer",
                "Отменить",
                "撤销",
                "復原",
            ],
            Say::Redo => &[
                "Redo",
                "Znovu",
                "Wiederholen",
                "Επανάληψη",
                "Rehacer",
                "Rétablir",
                "Ulangi",
                "Ripeti",
                "やり直す",
                "다시 실행",
                "Ponów",
                "Refazer",
                "Повторить",
                "重做",
                "重做",
            ],
            Say::Cancel => &[
                "Cancel",
                "Zrušit",
                "Abbrechen",
                "Ακύρωση",
                "Cancelar",
                "Annuler",
                "Batal",
                "Annulla",
                "キャンセル",
                "취소",
                "Anuluj",
                "Cancelar",
                "Отмена",
                "取消",
                "取消",
            ],
            Say::TryAgain => &[
                "Try again",
                "Zkusit znovu",
                "Erneut versuchen",
                "Δοκιμή ξανά",
                "Reintentar",
                "Réessayer",
                "Coba lagi",
                "Riprova",
                "再試行",
                "다시 시도",
                "Spróbuj ponownie",
                "Tentar de novo",
                "Повторить попытку",
                "重试",
                "再試一次",
            ],
            Say::Done => &[
                "Done: {step}.",
                "Hotovo: {step}.",
                "Fertig: {step}.",
                "Ολοκληρώθηκε: {step}.",
                "Hecho: {step}.",
                "Terminé : {step}.",
                "Selesai: {step}.",
                "Fatto: {step}.",
                "完了：{step}",
                "완료: {step}",
                "Gotowe: {step}.",
                "Pronto: {step}.",
                "Готово: {step}.",
                "已完成：{step}",
                "已完成：{step}",
            ],
            Say::Undid => &[
                "Undid: {step}.",
                "Vráceno zpět: {step}.",
                "Rückgängig gemacht: {step}.",
                "Αναιρέθηκε: {step}.",
                "Deshecho: {step}.",
                "Annulé : {step}.",
                "Diurungkan: {step}.",
                "Annullato: {step}.",
                "取り消しました：{step}",
                "실행 취소됨: {step}",
                "Cofnięto: {step}.",
                "Desfeito: {step}.",
                "Отменено: {step}.",
                "已撤销：{step}",
                "已復原：{step}",
            ],
            Say::Redid => &[
                "Redid: {step}.",
                "Provedeno znovu: {step}.",
                "Wiederholt: {step}.",
                "Επαναλήφθηκε: {step}.",
                "Rehecho: {step}.",
                "Rétabli : {step}.",
                "Diulangi: {step}.",
                "Ripetuto: {step}.",
                "やり直しました：{step}",
                "다시 실행됨: {step}",
                "Ponowiono: {step}.",
                "Refeito: {step}.",
                "Повторено: {step}.",
                "已重做：{step}",
                "已重做：{step}",
            ],
            Say::NothingToUndo => &[
                "Nothing to undo. This is how the file was when you opened it.",
                "Není co vrátit. Takto soubor vypadal při otevření.",
                "Nichts rückgängig zu machen. So war die Datei beim Öffnen.",
                "Δεν υπάρχει κάτι για αναίρεση. Έτσι ήταν το αρχείο όταν το ανοίξατε.",
                "No hay nada que deshacer. Así estaba el archivo al abrirlo.",
                "Rien à annuler. Le fichier était ainsi à l’ouverture.",
                "Tidak ada yang bisa diurungkan. Beginilah berkas saat dibuka.",
                "Niente da annullare. Il file era così all’apertura.",
                "取り消す操作はありません。ファイルを開いたときの状態です。",
                "취소할 작업이 없습니다. 파일을 열었을 때의 상태입니다.",
                "Nie ma czego cofnąć. Tak plik wyglądał po otwarciu.",
                "Nada para desfazer. O arquivo estava assim ao ser aberto.",
                "Отменять нечего. Таким файл был при открытии.",
                "没有可撤销的操作。这就是文件打开时的样子。",
                "沒有可復原的操作。這就是檔案開啟時的樣子。",
            ],
            Say::NothingToRedo => &[
                "Nothing to redo. You're at the latest step.",
                "Není co opakovat. Jste u posledního kroku.",
                "Nichts zu wiederholen. Das ist der neueste Schritt.",
                "Δεν υπάρχει κάτι για επανάληψη. Βρίσκεστε στο τελευταίο βήμα.",
                "No hay nada que rehacer. Este es el último paso.",
                "Rien à rétablir. Vous êtes à la dernière étape.",
                "Tidak ada yang bisa diulangi. Ini langkah terakhir.",
                "Niente da ripetere. Questo è l’ultimo passaggio.",
                "やり直す操作はありません。最新の状態です。",
                "다시 실행할 작업이 없습니다. 최신 단계입니다.",
                "Nie ma czego ponowić. To najnowszy krok.",
                "Nada para refazer. Esta é a última etapa.",
                "Повторять нечего. Это последний шаг.",
                "没有可重做的操作。这已是最新一步。",
                "沒有可重做的操作。這已是最新一步。",
            ],
            Say::NothingToRemove => &[
                "Nothing to remove. Select something first.",
                "Není co odebrat. Nejdřív něco vyberte.",
                "Nichts zu entfernen. Wählen Sie zuerst etwas aus.",
                "Δεν υπάρχει κάτι για αφαίρεση. Επιλέξτε πρώτα κάτι.",
                "No hay nada que quitar. Selecciona algo primero.",
                "Rien à supprimer. Sélectionnez d’abord un élément.",
                "Tidak ada yang dihapus. Pilih sesuatu dulu.",
                "Niente da rimuovere. Seleziona prima qualcosa.",
                "取り除くものがありません。先に何か選択してください。",
                "제거할 항목이 없습니다. 먼저 항목을 선택하세요.",
                "Nie ma nic do usunięcia. Najpierw coś zaznacz.",
                "Nada para remover. Selecione algo primeiro.",
                "Нечего удалять. Сначала выберите что-нибудь.",
                "没有可移除的内容。请先选择对象。",
                "沒有可移除的內容。請先選取物件。",
            ],
            Say::Deleted => &[
                "Layers deleted: {n}.",
                "Odstraněné vrstvy: {n}.",
                "Gelöschte Ebenen: {n}.",
                "Επίπεδα που διαγράφηκαν: {n}.",
                "Capas eliminadas: {n}.",
                "Calques supprimés : {n}.",
                "Lapisan dihapus: {n}.",
                "Livelli eliminati: {n}.",
                "削除したレイヤー：{n}",
                "삭제한 레이어: {n}",
                "Usunięte warstwy: {n}.",
                "Camadas excluídas: {n}.",
                "Удалено слоёв: {n}.",
                "已删除图层：{n}",
                "已刪除圖層：{n}",
            ],
            Say::Joined => &[
                "Layers joined into one: {n}.",
                "Vrstvy sloučené do jedné: {n}.",
                "Zu einer Ebene vereint: {n}.",
                "Επίπεδα που ενώθηκαν σε ένα: {n}.",
                "Capas unidas en una: {n}.",
                "Calques réunis en un seul : {n}.",
                "Lapisan digabung menjadi satu: {n}.",
                "Livelli uniti in uno: {n}.",
                "1 つにまとめたレイヤー：{n}",
                "하나로 합친 레이어: {n}",
                "Warstwy połączone w jedną: {n}.",
                "Camadas unidas em uma: {n}.",
                "Объединено слоёв: {n}.",
                "已合并为一个图层：{n}",
                "已合併為一個圖層：{n}",
            ],
            Say::BareWall => &[
                "Bare wall.",
                "Prázdná zeď.",
                "Leere Wand.",
                "Άδειος τοίχος.",
                "Pared vacía.",
                "Mur nu.",
                "Dinding kosong.",
                "Parete vuota.",
                "まだ何もない壁です。",
                "빈 벽입니다.",
                "Pusta ściana.",
                "Parede vazia.",
                "Пустая стена.",
                "空白的墙。",
                "空白的牆。",
            ],
            Say::DropHere => &[
                "Drop something here and we'll hang it.",
                "Přetáhněte sem něco a my to pověsíme.",
                "Ziehen Sie etwas hierher, wir hängen es auf.",
                "Αφήστε κάτι εδώ και θα το κρεμάσουμε.",
                "Suelta algo aquí y lo colgamos.",
                "Déposez quelque chose ici, nous l’accrocherons.",
                "Letakkan sesuatu di sini dan kami akan memajangnya.",
                "Trascina qui qualcosa e lo appenderemo.",
                "ここにドロップすると、飾ります。",
                "여기에 놓으면 걸어 드립니다.",
                "Upuść coś tutaj, a my to powiesimy.",
                "Solte algo aqui e nós penduramos.",
                "Перетащите сюда что-нибудь, и мы это повесим.",
                "把作品拖到这里，我们来挂上。",
                "把作品拖到這裡，我們來掛上。",
            ],
            Say::LeftOff => &[
                "Where you left off",
                "Kde jste skončili",
                "Wo Sie aufgehört haben",
                "Εκεί που σταματήσατε",
                "Donde lo dejaste",
                "Là où vous en étiez",
                "Lanjutkan dari sini",
                "Dove eri rimasto",
                "前回の続き",
                "이어서 하기",
                "Tu skończono",
                "De onde você parou",
                "С того места, где вы остановились",
                "从上次的地方继续",
                "從上次的地方繼續",
            ],
            Say::HangNew => &[
                "Hang something new",
                "Pověsit něco nového",
                "Etwas Neues aufhängen",
                "Κρεμάστε κάτι νέο",
                "Colgar algo nuevo",
                "Accrocher une nouvelle œuvre",
                "Pajang yang baru",
                "Appendi qualcosa di nuovo",
                "新しい作品を飾る",
                "새 작품 걸기",
                "Powieś coś nowego",
                "Pendurar algo novo",
                "Повесить что-то новое",
                "挂上新作品",
                "掛上新作品",
            ],
            Say::OpenFile => &[
                "Open a file",
                "Otevřít soubor",
                "Datei öffnen",
                "Άνοιγμα αρχείου",
                "Abrir un archivo",
                "Ouvrir un fichier",
                "Buka berkas",
                "Apri un file",
                "ファイルを開く",
                "파일 열기",
                "Otwórz plik",
                "Abrir um arquivo",
                "Открыть файл",
                "打开文件",
                "開啟檔案",
            ],
            Say::StepBack => &[
                "Hold Tab to step back and see only the work.",
                "Podržte Tab, poodstupte a uvidíte jen dílo.",
                "Tab gedrückt halten, um zurückzutreten und nur das Werk zu sehen.",
                "Κρατήστε πατημένο το Tab για να δείτε μόνο το έργο.",
                "Mantén pulsado Tab para alejarte y ver solo la obra.",
                "Maintenez Tab pour prendre du recul et ne voir que l’œuvre.",
                "Tahan Tab untuk mundur dan melihat karyanya saja.",
                "Tieni premuto Tab per fare un passo indietro e vedere solo l’opera.",
                "Tab を押し続けると、作品だけを眺められます。",
                "Tab을 길게 누르면 작품만 볼 수 있습니다.",
                "Przytrzymaj Tab, aby się cofnąć i zobaczyć samo dzieło.",
                "Segure Tab para se afastar e ver só a obra.",
                "Удерживайте Tab, чтобы отойти и увидеть только работу.",
                "按住 Tab 退后一步，只看作品。",
                "按住 Tab 退後一步，只看作品。",
            ],
            Say::NotSaved => &[
                "Not saved yet",
                "Zatím neuloženo",
                "Noch nicht gespeichert",
                "Δεν έχει αποθηκευτεί ακόμη",
                "Sin guardar todavía",
                "Pas encore enregistré",
                "Belum disimpan",
                "Non ancora salvato",
                "未保存",
                "아직 저장하지 않음",
                "Jeszcze nie zapisano",
                "Ainda não salvo",
                "Ещё не сохранено",
                "尚未保存",
                "尚未儲存",
            ],
            Say::Layers => &[
                "Layers: {n}",
                "Vrstvy: {n}",
                "Ebenen: {n}",
                "Επίπεδα: {n}",
                "Capas: {n}",
                "Calques : {n}",
                "Lapisan: {n}",
                "Livelli: {n}",
                "レイヤー：{n}",
                "레이어: {n}",
                "Warstwy: {n}",
                "Camadas: {n}",
                "Слоёв: {n}",
                "图层：{n}",
                "圖層：{n}",
            ],
            Say::Pages => &[
                "Pages: {n}",
                "Stránky: {n}",
                "Seiten: {n}",
                "Σελίδες: {n}",
                "Páginas: {n}",
                "Pages : {n}",
                "Halaman: {n}",
                "Pagine: {n}",
                "ページ：{n}",
                "페이지: {n}",
                "Strony: {n}",
                "Páginas: {n}",
                "Страниц: {n}",
                "页数：{n}",
                "頁數：{n}",
            ],
            Say::MadeIn => &[
                "Made in {app}",
                "Vytvořeno v {app}",
                "Entstanden in {app}",
                "Δημιουργήθηκε στο {app}",
                "Hecho en {app}",
                "Réalisé dans {app}",
                "Dibuat di {app}",
                "Realizzato in {app}",
                "{app} で制作",
                "{app}에서 제작",
                "Wykonano w {app}",
                "Feito no {app}",
                "Сделано в {app}",
                "用 {app} 制作",
                "以 {app} 製作",
            ],
        }
    }
}

/// The columns of [`Say::row`].
const LANGUAGES: [&str; 15] = [
    "en", "cs", "de", "el", "es", "fr", "id", "it", "ja", "ko", "pl", "pt-br", "ru", "zh-hans", "zh-hant",
];

fn column(lang: &str) -> usize {
    let lang = lang.to_ascii_lowercase().replace('_', "-");
    let exact = LANGUAGES.iter().position(|l| *l == lang);
    let near = || match lang.split('-').next().unwrap_or("") {
        "zh" if lang.contains("tw") || lang.contains("hk") || lang.contains("mo") => {
            LANGUAGES.iter().position(|l| *l == "zh-hant")
        }
        "zh" => LANGUAGES.iter().position(|l| *l == "zh-hans"),
        "pt" => LANGUAGES.iter().position(|l| *l == "pt-br"),
        base => LANGUAGES.iter().position(|l| *l == base),
    };
    exact.or_else(near).unwrap_or(0)
}

/// `what` in `lang` (a code such as `en`, `pt-BR` or `zh_Hans`).
pub fn say(lang: &str, what: Say) -> &'static str {
    let row = what.row();
    row.get(column(lang)).copied().unwrap_or(row[0])
}

/// [`say`] with `{name}` filled in.
pub fn say_with(lang: &str, what: Say, name: &str, value: &str) -> String {
    say(lang, what).replace(&format!("{{{name}}}"), value)
}

/// [`say`] with a count. English reads as a sentence: "Deleted 3 layers."
pub fn say_count(lang: &str, what: Say, n: usize) -> String {
    let s = if n == 1 { "" } else { "s" };
    match what {
        Say::Deleted if column(lang) == 0 => format!("Deleted {n} layer{s}."),
        Say::Joined if column(lang) == 0 => format!("Joined {n} layer{s} into one."),
        Say::Layers if column(lang) == 0 => format!("{n} layer{s}"),
        Say::Pages if column(lang) == 0 => format!("{n} page{s}"),
        _ => say_with(lang, what, "n", &n.to_string()),
    }
}

/// What a finished step is called: "Deleted layer." from the history's "Delete Layer".
///
/// `step` is the app's own (translated) name for it. English turns the common verbs into the past;
/// everything else reads "Done: …".
pub fn did(lang: &str, step: &str) -> String {
    const PAST: [(&str, &str); 24] = [
        ("Delete", "Deleted"),
        ("Remove", "Removed"),
        ("Clear", "Cleared"),
        ("Flatten", "Flattened"),
        ("Merge", "Merged"),
        ("Rasterize", "Rasterized"),
        ("Crop", "Cropped"),
        ("Trim", "Trimmed"),
        ("Ungroup", "Ungrouped"),
        ("Reset", "Reset"),
        ("Revert", "Reverted"),
        ("Replace", "Replaced"),
        ("Expand", "Expanded"),
        ("Cut", "Cut"),
        ("Discard", "Discarded"),
        ("Outline", "Outlined"),
        ("Move", "Moved"),
        ("Paste", "Pasted"),
        ("Duplicate", "Duplicated"),
        ("Rename", "Renamed"),
        ("Insert", "Inserted"),
        ("Rotate", "Rotated"),
        ("Extract", "Extracted"),
        ("Ripple", "Rippled"),
    ];
    let step = step.trim().trim_end_matches(['.', '…']);
    if column(lang) == 0 {
        let (verb, rest) = step.split_once(' ').unwrap_or((step, ""));
        if let Some((_, past)) = PAST.iter().find(|(v, _)| *v == verb) {
            let rest = rest.to_lowercase();
            return if rest.is_empty() {
                format!("{past}.")
            } else {
                format!("{past} {rest}.")
            };
        }
    }
    say_with(lang, Say::Done, "step", step)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A translation that drops a placeholder would show someone half a sentence.
    #[test]
    fn every_language_keeps_the_placeholders() {
        for what in Say::ALL {
            let en = say("en", what);
            for lang in LANGUAGES {
                let s = say(lang, what);
                assert!(!s.is_empty());
                for hole in ["{n}", "{step}", "{app}"] {
                    assert_eq!(en.contains(hole), s.contains(hole), "{lang} {what:?}");
                }
            }
        }
    }

    #[test]
    fn languages_are_found_however_they_are_written() {
        assert_eq!(say("de", Say::Redo), "Wiederholen");
        assert_eq!(say("pt_BR", Say::Undo), "Desfazer");
        assert_eq!(say("zh-TW", Say::Undo), "復原");
        assert_eq!(say("zh", Say::Undo), "撤销");
        assert_eq!(say("fr-CA", Say::Redo), "Rétablir");
        assert_eq!(say("te", Say::Undo), "Undo");
        assert_eq!(say("", Say::Undo), "Undo");
    }

    #[test]
    fn english_reads_like_a_person() {
        assert_eq!(did("en", "Delete Layer"), "Deleted layer.");
        assert_eq!(did("en", "Trim…"), "Trimmed.");
        assert_eq!(did("en", "Gaussian Blur"), "Done: Gaussian Blur.");
        assert_eq!(did("de", "Ebene löschen"), "Fertig: Ebene löschen.");
        assert_eq!(say_count("en", Say::Deleted, 1), "Deleted 1 layer.");
        assert_eq!(say_count("en", Say::Joined, 14), "Joined 14 layers into one.");
        assert_eq!(say_count("ru", Say::Deleted, 3), "Удалено слоёв: 3.");
    }
}
