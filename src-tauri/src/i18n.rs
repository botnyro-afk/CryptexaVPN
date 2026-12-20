use crate::controller::Phase;

pub struct Labels {
    pub off: &'static str,
    pub connecting: &'static str,
    pub on: &'static str,
    pub stopping: &'static str,
    pub error: &'static str,
    pub connect: &'static str,
    pub disconnect: &'static str,
    pub cancel: &'static str,
    pub open: &'static str,
    pub autostart: &'static str,
    pub quit: &'static str,
    pub lost: &'static str,
    pub restored: &'static str,
    pub failed: &'static str,
    pub connected: &'static str,
    pub disconnected: &'static str,
    pub not_connected: &'static str,
    pub limit_reached: &'static str,
}

const EN: Labels = Labels {
    off: "Off",
    connecting: "Connecting…",
    on: "Connected",
    stopping: "Disconnecting…",
    error: "Not connected",
    connect: "Connect",
    disconnect: "Disconnect",
    cancel: "Cancel",
    open: "Open Cryptexa",
    autostart: "Start with system",
    quit: "Quit",
    lost: "The connection stopped working. Looking for another setting…",
    restored: "Connected again.",
    failed: "Could not reconnect. Open Cryptexa to try again.",
    connected: "Connected. Blocked sites should open now.",
    disconnected: "Disconnected.",
    not_connected: "Could not connect. Open Cryptexa for details.",
    limit_reached: "Daily free time is used up. Open Cryptexa and go Pro for unlimited use.",
};

const TR: Labels = Labels {
    off: "Kapalı",
    connecting: "Bağlanıyor…",
    on: "Bağlı",
    stopping: "Kapatılıyor…",
    error: "Bağlanamadı",
    connect: "Bağlan",
    disconnect: "Bağlantıyı kes",
    cancel: "İptal",
    open: "Cryptexa'ı aç",
    autostart: "Sistemle birlikte başlat",
    quit: "Çıkış",
    lost: "Bağlantı çalışmayı bıraktı. Başka bir ayar aranıyor…",
    restored: "Yeniden bağlandı.",
    failed: "Yeniden bağlanılamadı. Tekrar denemek için Cryptexa'ı aç.",
    connected: "Bağlandı. Engelli siteler artık açılır.",
    disconnected: "Bağlantı kesildi.",
    not_connected: "Bağlanılamadı. Ayrıntılar için Cryptexa'ı aç.",
    limit_reached: "Günlük ücretsiz süren doldu. Sınırsız kullanım için Cryptexa'ı aç ve Pro'ya geç.",
};

const RU: Labels = Labels {
    off: "Выключено",
    connecting: "Подключение…",
    on: "Подключено",
    stopping: "Отключение…",
    error: "Не подключено",
    connect: "Подключить",
    disconnect: "Отключить",
    cancel: "Отмена",
    open: "Открыть Cryptexa",
    autostart: "Запускать вместе с системой",
    quit: "Выход",
    lost: "Соединение перестало работать. Ищем другую настройку…",
    restored: "Снова подключено.",
    failed: "Не удалось переподключиться. Откройте Cryptexa, чтобы попробовать снова.",
    connected: "Подключено. Заблокированные сайты теперь открываются.",
    disconnected: "Отключено.",
    not_connected: "Не удалось подключиться. Подробности в Cryptexa.",
    limit_reached: "Бесплатное время на сегодня закончилось. Откройте Cryptexa и перейдите на Pro.",
};

const DE: Labels = Labels {
    off: "Aus",
    connecting: "Verbinden…",
    on: "Verbunden",
    stopping: "Trennen…",
    error: "Nicht verbunden",
    connect: "Verbinden",
    disconnect: "Trennen",
    cancel: "Abbrechen",
    open: "Cryptexa öffnen",
    autostart: "Mit dem System starten",
    quit: "Beenden",
    lost: "Die Verbindung funktioniert nicht mehr. Andere Einstellung wird gesucht…",
    restored: "Wieder verbunden.",
    failed: "Wiederverbinden fehlgeschlagen. Öffne Cryptexa und versuche es erneut.",
    connected: "Verbunden. Blockierte Seiten sollten jetzt öffnen.",
    disconnected: "Getrennt.",
    not_connected: "Verbindung fehlgeschlagen. Details in Cryptexa.",
    limit_reached: "Kostenlose Zeit für heute aufgebraucht. Öffne Cryptexa und hol dir Pro für unbegrenzte Nutzung.",
};

const ZH: Labels = Labels {
    off: "关闭",
    connecting: "连接中…",
    on: "已连接",
    stopping: "断开中…",
    error: "未连接",
    connect: "连接",
    disconnect: "断开",
    cancel: "取消",
    open: "打开 Cryptexa",
    autostart: "随系统启动",
    quit: "退出",
    lost: "连接已失效。正在寻找其他设置…",
    restored: "已重新连接。",
    failed: "无法重新连接。请打开 Cryptexa 重试。",
    connected: "已连接。被封锁的网站现在应该可以打开。",
    disconnected: "已断开。",
    not_connected: "无法连接。详情请打开 Cryptexa。",
    limit_reached: "今日免费时长已用完。打开 Cryptexa，升级 Pro 即可无限使用。",
};

const AR: Labels = Labels {
    off: "متوقف",
    connecting: "جارٍ الاتصال…",
    on: "متصل",
    stopping: "جارٍ الفصل…",
    error: "غير متصل",
    connect: "اتصال",
    disconnect: "فصل",
    cancel: "إلغاء",
    open: "فتح Cryptexa",
    autostart: "التشغيل مع النظام",
    quit: "خروج",
    lost: "توقف الاتصال عن العمل. جارٍ البحث عن إعداد آخر…",
    restored: "تمت إعادة الاتصال.",
    failed: "تعذّرت إعادة الاتصال. افتح Cryptexa وحاول مجددًا.",
    connected: "تم الاتصال. يجب أن تُفتح المواقع المحجوبة الآن.",
    disconnected: "تم الفصل.",
    not_connected: "تعذّر الاتصال. افتح Cryptexa للتفاصيل.",
    limit_reached: "انتهى الوقت المجاني اليوم. افتح Cryptexa وانتقل إلى Pro للاستخدام غير المحدود.",
};

const FA: Labels = Labels {
    off: "خاموش",
    connecting: "در حال اتصال…",
    on: "متصل",
    stopping: "در حال قطع…",
    error: "متصل نیست",
    connect: "اتصال",
    disconnect: "قطع",
    cancel: "لغو",
    open: "باز کردن Cryptexa",
    autostart: "اجرا با سیستم",
    quit: "خروج",
    lost: "اتصال از کار افتاد. در جستجوی تنظیم دیگر…",
    restored: "دوباره متصل شد.",
    failed: "اتصال دوباره ممکن نشد. Cryptexa را باز کن و تلاش کن.",
    connected: "متصل شد. سایت‌های مسدود باید الان باز شوند.",
    disconnected: "قطع شد.",
    not_connected: "اتصال ممکن نشد. جزئیات در Cryptexa.",
    limit_reached: "زمان رایگان امروز تمام شد. Cryptexa را باز کن و برای استفاده نامحدود Pro بگیر.",
};

pub fn labels(language: &str) -> &'static Labels {
    match language {
        "tr" => &TR,
        "ru" => &RU,
        "de" => &DE,
        "zh" => &ZH,
        "ar" => &AR,
        "fa" => &FA,
        _ => &EN,
    }
}

impl Labels {
    pub fn phase(&self, phase: Phase) -> &'static str {
        match phase {
            Phase::Off => self.off,
            Phase::Connecting => self.connecting,
            Phase::On => self.on,
            Phase::Stopping => self.stopping,
            Phase::Error => self.error,
        }
    }

    pub fn action(&self, phase: Phase) -> &'static str {
        match phase {
            Phase::Off | Phase::Error => self.connect,
            Phase::Connecting => self.cancel,
            Phase::On | Phase::Stopping => self.disconnect,
        }
    }
}
