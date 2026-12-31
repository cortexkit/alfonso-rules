# The parts of CortexKit, as a person knows them. The same name stands in every sentence, in the menus and in the settings.

-agent-coordination = Ajan Koordinasyonu
-agent-foundational-toolkit = Temel Ajan Araçları
-ai-model-routing = Yapay Zekâ Modeli Yönlendirme
-approvals = Onaylar
-automations = Otomasyonlar
-backup-and-restore = Yedekleme ve Geri Yükleme
-browser-and-computer-use = Tarayıcı ve Bilgisayar Kullanımı
-chat-bots = Sohbet Botları
-chat-views = Sohbet Görünümleri
-connected-devices = Bağlı Cihazlar
-context-and-memory-manager = Bağlam ve Bellek Yöneticisi
-cortexkit = CortexKit
-credential-vault = Kimlik Bilgileri Kasası
-fonsos-and-projects = Fonsolar ve Projeler
-local-ai-engine = Yerel Yapay Zekâ Motoru
-mcp-gateway = MCP Ağ Geçidi
-message-bus = Mesaj Yolu
-message-bus-hub = Mesaj Yolu Merkezi
-message-bus-server = Mesaj Yolu Sunucusu
-model-catalog = Model Kataloğu
-model-runner = Model Çalıştırıcı
-process-inspector = İşlem İnceleyici
-remote-builds = Uzak Derlemeler
-service-connections = Hizmet Bağlantıları
-spending-tracker = Harcama Takibi
-third-party-harnesses = Üçüncü Taraf Ajan Programları
-usage-limits = Kullanım Sınırları
-voice-and-media = Ses ve Medya

# The device showing the words, inside a sentence.
-this-device = { $word ->
    [android_phone] bu telefon
    [iphone] bu iPhone
    [ipad] bu iPad
   *[computer] bu bilgisayar
}

-check-method = { $word ->
    [icon] kimlik doğrulamasıyla
    [fingerprint] parmak iziyle
    [face] yüz tanımayla
    [screen_lock] ekran kilidiyle
    [face_id] Face ID ile
    [touch_id] Touch ID ile
    [windows_hello] Windows Hello ile
    [password] parolayla
   *[then_verify] kimlik doğrulamasıyla
}
-check-method-first = { $word ->
    [icon] Kimlik doğrulamasıyla
    [fingerprint] Parmak iziyle
    [face] Yüz tanımayla
    [screen_lock] Ekran kilidiyle
    [face_id] Face ID ile
    [touch_id] Touch ID ile
    [windows_hello] Windows Hello ile
    [password] Parolayla
   *[then_verify] Kimlik doğrulamasıyla
}

# The same device at the start of a sentence.
-this-device-first = { $word ->
    [android_phone] Bu telefon
    [iphone] Bu iPhone
    [ipad] Bu iPad
   *[computer] Bu bilgisayar
}
