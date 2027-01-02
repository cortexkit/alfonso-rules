title = Bot bağlantıları
not_linked = Henüz bağlı değil
below = Botun kendi adı vardır. Eklentiyle ise { $fonso } sizin adınıza çalışır.
silent_chats = Slack, Discord ve Telegram şu anda okunamıyor.
silent_one = { $place } şu anda okunamıyor.
newer = Bu sayfadaki bir şeyi göstermek için Alfonso’nun daha yeni bir sürümü gerekiyor.

offer_github = { $fonso } orada kendi adıyla yazabilir.
offer_github_as_you = Sizin adınıza yazıyor
offer_slack = Çalışma alanınızda etiketlendiğinde { $fonso } yanıt verir
offer_discord = Bir sunucuda etiketlendiğinde { $fonso } yanıt verir
offer_telegram = Botuna yazdığınızda { $fonso } yanıt verir
set_up_there = { $computer ->
    [unnamed] Fonsonun bulunduğu bilgisayarda, Alfonso’da kurun.
   *[other] { $computer } bilgisayarında, Alfonso’da kurun.
}
vault_silent = { -credential-vault } şu anda yanıt vermiyor.

writes_as = { $count ->
    [one] { $login } olarak { $count } depoda yazıyor
   *[other] { $login } olarak { $count } depoda yazıyor
}
writes_unheard = { $login } olarak yazıyor ama yeni yorumlardan henüz haberi olmuyor
waits_for_answer = Botu yanıtınızı bekliyor
being_set_up = Botu kuruluyor
unfinished = Botunun kurulumu bitmedi
nowhere_to_write = { $login } henüz hiçbir yere yazamıyor
switched_off = Botu kapalı
moves = Botu { $fonso } ile birlikte taşınıyor
needs_newer = Botun durumunu göstermek için Alfonso’nun daha yeni bir sürümü gerekiyor

in_workspace = { $fonso }, { $workspace } çalışma alanında
in_your_workspace = { $fonso }, çalışma alanınızda
on_servers = { $count ->
    [one] { $count } sunucuda
   *[other] { $count } sunucuda
}
connected = Bağlı
only_you = { $bot } · bota yalnızca siz yazabilirsiniz
you_and = { $count ->
    [one] { $bot } · bota siz ve { $count } kişi yazabilir
   *[other] { $bot } · bota siz ve { $count } kişi yazabilir
}
nobody = { $bot } · bota henüz kimse yazamıyor
others = { $count ->
    [one] { $bot } · bota { $count } kişi yazabilir
   *[other] { $bot } · bota { $count } kişi yazabilir
}

starting = Bağlanıyor
reconnecting = { $service } bağlantısı koptu. Yeniden bağlanıyor.
service_unreachable = { $service } hizmetine şu anda ulaşılamıyor. Ulaşılabildiği anda bot kendiliğinden bağlanacak.
bot_vault_silent = { -credential-vault } şu anda yanıt vermiyor. Yanıt verdiği anda bot kendiliğinden bağlanacak.
connected_elsewhere = Başka bir program aynı tokeni kullanıyor. O program kapanınca bot kendiliğinden bağlanacak.
not_in_a_server = Henüz bir sunucuda değil
approval_in_slack = Botun Slack’e yüklenmesi gerekiyor
message_content_off = Discord henüz botun mesajları okumasına izin vermiyor. Botun sayfasında “Message Content Intent” seçeneğini açın.
create_unknown = Slack uygulamayı oluşturmuş olabilir. Uygulamayı Slack’te arayın ve orada silin. Ardından bu botu kaldırıp yeniden bağlayın.
token_refused = { $service } botun tokenini artık kabul etmiyor. Botu kaldırıp yeniden bağlayın.
token_missing = Botun tokeni artık kasanızda değil. Botu kaldırıp yeniden bağlayın.
fonso_gone = Bu botun Fonsosu artık burada değil.
app_deleted = Botun uygulaması Slack’te silindi. Botu kaldırıp yeniden bağlayın.
bot_stopped = Bot artık çalışmıyor. Kendiliğinden çalışmaya başlamazsa botu kaldırıp yeniden bağlayın.
off_since_restore = Geri yüklemeden beri kapalı
came_back = Bot yedeğinizden geri yüklendi ve kapalı durumda. Botu açmadan önce eski bilgisayarın bu botu artık kullanmadığından emin olun.

show_its_you = Siz olduğunuzu gösterin
people_wait = { $count ->
    [one] { $count } kişi onayınızı bekliyor
   *[other] { $count } kişi onayınızı bekliyor
}
answer_waits = Yanıtınızı bekliyor
bots_off = { $count ->
    [1] Fonsonun { $service } botu kapalı
   *[other] { $count } bot kapalı
}

who_can_write = { $service } üzerinde { $fonso } ile kimler yazışabilir
nobody_yet = Orada henüz kimse { $fonso } ile yazışamıyor.
only_you_ask = Burada kime izin verilmiş olursa olsun, şu anda { $fonso } adlı Fonsoya yalnızca siz iş verebilirsiniz.
name_you = { $name }, siz
unnamed_you = Siz
unnamed_person = Adı görünmeyen biri
unnamed_person_within = adı görünmeyen biri
somebody_on = { $service } kullanan biri
handle_and_name = { $handle } · { $name }
counts_as_yours = { $fonso }, orada yazdıklarınızı sizin verdiğiniz bir iş olarak görür. Onayınız yalnızca Alfonso’da geçerlidir.
sees_its_you = { $fonso }, mesajların sizden geldiğini görür.
allowed_since = İzin verildiği tarih: { DAY($at) }
allowed = İzin verildi
allowed_all_since = Tüm Fonsolarınız için izin verildiği tarih: { DAY($at) }
allowed_all = Tüm Fonsolarınız için izin verildi
wrote_today = Bugün { $fonso } adlı Fonsoya yazdı, izin bekliyor
wrote_yesterday = Dün { $fonso } adlı Fonsoya yazdı, izin bekliyor
wrote_on = { DAY($at) } tarihinde { $fonso } adlı Fonsoya yazdı, izin bekliyor
wrote = { $fonso } adlı Fonsoya yazdı, izin bekliyor
ignored = Yok sayılıyor
other_workspace = Başka bir şirketin Slack çalışma alanından
name_is_free = Bu adı herkes kullanabilir.
ignored_people = { $count ->
    [one] { $count } kişi yok sayılıyor
   *[other] { $count } kişi yok sayılıyor
}
everybody_else = { $fonso }, diğer herkese İngilizce olarak yalnızca izin verdiğiniz kişilerin soru sorabileceğini söyler. Onayınızı gerektiren şeyler asla { $service } üzerinde yanıtlanmaz, yalnızca Alfonso’da yanıtlanır.

request_comes = İstek birazdan gelecek.
go_on_there = { $computer ->
    [unnamed] Fonsonun bulunduğu bilgisayarda, Alfonso’da devam edin.
   *[other] { $computer } bilgisayarında, Alfonso’da devam edin.
}
choose_there = { $computer ->
    [unnamed] Depoları Fonsonun bulunduğu bilgisayarda, Alfonso’da seçin.
   *[other] Depoları { $computer } bilgisayarında, Alfonso’da seçin.
}
refused_declined = { $repository }: Buna izin vermediniz.
refused_other_fonso = { $repository }: Başka bir Fonsoya ait.
refused_expired = { $repository }: İstek zamanında yanıtlanmadı.
refused_for_good = { $repository }: Artık izin verilemez.
refused_now = { $repository }: Şu anda izin verilemiyor.

connect_open = Bağla…
connect = Bağla
open_github = GitHub’da aç
open_service = { $service } uygulamasını aç
open_botfather = BotFather’ı aç
choose_server = Sunucu seç
go_on_in_slack = Slack’te devam et
show_request = İsteği göster
go_on = Devam et…
choose_repositories = Depoları seç…
switch_on = Botu aç
this_is_me = Bu benim
not_me_open = Hesap benim değil…
not_me = Hesap benim değil
allow_for = { $fonso } için izin ver
allow_for_all = { $service } üzerindeki tüm Fonsolarım için izin ver
ignore = Yok say
remove = Kaldır
remove_open = Kaldır…
remove_bot_open = Bu botu kaldır…
stop_open = Kurulumu bırak…
stop = Kurulumu bırak
give_open = Başka bir Fonsoya ver…
give_to = Yeni Fonsosu { $other } olsun
cancel = Vazgeç
verify = Kimliğini doğrula

connect_title = { $service } bağlantısı
make_telegram = Telegram’da bir bot oluşturun
make_telegram_how = Orada BotFather’a “/newbot” yazın ve bota bir ad verin. Yanıtında bir token gönderir.
make_discord = Discord’da bir bot oluşturun
make_discord_how = “New Application” düğmesine basın ve bir ad verin. “Bot” altında “Message Content Intent” seçeneğini açın, ardından “Reset Token” düğmesine basın.
make_slack = Uygulamayı Slack’te oluşturun
make_slack_how = Orada her şey doldurulmuş durumda. Önce “Create”, sonra “Install to Workspace” düğmesine basın.
easier_on_a_computer = Bu, bilgisayarda daha kolaydır.
paste_token = Tokeni yapıştırın
paste_token_how = Kasanızda saklanır. Hiçbir Fonso onu okuyamaz.
paste_tokens = Üç tokeni yapıştırın
paste_tokens_how = Kasanızda saklanırlar. Hiçbir Fonso onları okuyamaz.
user_token = Kullanıcı tokeni
user_token_where = “OAuth & Permissions” altında, “User OAuth Token” adıyla. xoxp- ile başlar.
bot_token = Bot tokeni
bot_token_where = “OAuth & Permissions” altında, “Bot User OAuth Token” adıyla. xoxb- ile başlar.
app_token = Uygulama tokeni
app_token_where = Bunu kendiniz oluşturursunuz: “Basic Information” altında “App-Level Tokens” bölümüne gidin, “Generate Token and Scopes” düğmesine basın ve “connections:write” ekleyin. xapp- ile başlar.
choose_server_how = Orada etiketlendiğinde { $fonso } yanıt verir.
own_bot = { $workspace } çalışma alanında { $fonso } için ayrı bir bot oluşturun
own_bot_unnamed = Çalışma alanınızda { $fonso } için ayrı bir bot oluşturun
show_me = Siz olduğunuzu gösterin
show_me_telegram = Alfonso, Telegram’da { $fonso } ile sohbeti açar, siz de orada “Start” düğmesine basarsınız. O andan itibaren { $fonso } mesajlarınızı tanır.
show_me_code = Bu kodu { $service } üzerinde { $fonso } ile olan özel sohbete yazın.
code_until = Geçerlilik süresi: { COUNTDOWN($until) }
now_you = Bundan sonra bu hesap size ait sayılır: { $who }
workspace_refused = Slack, çalışma alanınızın tokenlerini artık kabul etmiyor. Yenilerini yapıştırın.

remove_bot_title = { $fonso } için { $service } üzerindeki bot kaldırılsın mı?
remove_from_slack = Bot Slack’ten ayrılır ve tokeni silinir. Oradaki kişiler artık { $fonso } ile yazışamaz.
remove_from_other = Botun tokeni tüm bilgisayarlarınızdan silinir. Oradaki kişiler artık { $fonso } ile yazışamaz. Siz orada silene kadar botun kendisi { $service } üzerinde kalır.
remove_unclear = Oradaki kişiler artık { $fonso } ile yazışamaz. Slack uygulamayı oluşturduysa, siz silene kadar uygulama orada kalır.
remove_restored_slack = { $computer ->
    [here] Bot yalnızca bu bilgisayardan kaldırılır. Eski bilgisayar botu hâlâ kullanıyorsa bot oradan yanıt vermeye devam eder.
    [unnamed] Bot yalnızca Fonsonun bulunduğu bilgisayardan kaldırılır. Eski bilgisayar botu hâlâ kullanıyorsa bot oradan yanıt vermeye devam eder.
   *[other] Bot yalnızca { $computer } bilgisayarından kaldırılır. Eski bilgisayar botu hâlâ kullanıyorsa bot oradan yanıt vermeye devam eder.
}
remove_restored_other = { $computer ->
    [here] Bot yalnızca bu bilgisayardan kaldırılır. Eski bilgisayar botu hâlâ kullanıyorsa bot oradan yanıt vermeye devam eder. Botun tokeni “Oturumlar ve anahtarlar” sayfasında kalır.
    [unnamed] Bot yalnızca Fonsonun bulunduğu bilgisayardan kaldırılır. Eski bilgisayar botu hâlâ kullanıyorsa bot oradan yanıt vermeye devam eder. Botun tokeni “Oturumlar ve anahtarlar” sayfasında kalır.
   *[other] Bot yalnızca { $computer } bilgisayarından kaldırılır. Eski bilgisayar botu hâlâ kullanıyorsa bot oradan yanıt vermeye devam eder. Botun tokeni “Oturumlar ve anahtarlar” sayfasında kalır.
}
stop_title = { $fonso } için { $service } üzerindeki botun kurulumu bırakılsın mı?
stop_in_slack = Bot Slack’ten ayrılır ve tokeni silinir.
stop_in_other = Botun tokeni tüm bilgisayarlarınızdan silinir. Siz orada silene kadar botun kendisi { $service } üzerinde kalır.
not_me_title = Bu { $service } hesabı size ait değil mi?
not_me_text = Hesabın size ait olduğunu yeniden gösterene kadar { $service } üzerindeki hiçbir Fonsonuz mesajların sizden geldiğini bilemez. Fonsoların daha önce başlattığı işler devam eder.
allow_all_title = { $service } üzerindeki tüm Fonsolarınız için izin verilsin mi?
allow_all_text = { $who }, { $service } üzerinde botu olan tüm Fonsolarınıza iş verebilir. Buna daha sonra orada botu olacak Fonsolarınız da dahil.
remove_of_all_title = { $who } artık { $fonso } ile yazışamasın mı?
remove_of_all_text = { $who }, { $service } üzerinde şu anda botu olan diğer Fonsolarınızla yazışmaya devam edebilir. Daha sonra orada botu olacak Fonsolarınızla yazışamaz.
give_title = { $service } üzerindeki botun Fonsosu { $fonso } yerine { $other } olsun mu?
give_text = Yalnızca { $fonso } için izin verilmiş kişiler, siz yeniden izin verene kadar { $other } ile yazışamaz.

not_sent = İstek bilgisayara ulaşmadı. Bu yüzden hiçbir şey değişmedi.
no_answer = Yanıt gelmedi. Şu anki durum bu.
started_goes_on = Fonsoların daha önce başlattığı işler devam eder.
erase_pending = Artık { $fonso } ile yazışamaz. { $who } hakkında kayıtlı olanlar en kısa sürede silinecek.
erase_pending_all = Artık { $service } üzerindeki Fonsolarınızla yazışamaz. { $who } hakkında kayıtlı olanlar en kısa sürede silinecek.
bot_gone_token_left = Bot kaldırıldı. Tokeni hâlâ “Oturumlar ve anahtarlar” sayfasında.
token_stays = Kabul edilmeyen token hâlâ “Oturumlar ve anahtarlar” sayfasında.
token_may_stay = Kabul edilmeyen token hâlâ “Oturumlar ve anahtarlar” sayfasında olabilir.

this_bot_goes = { $service } üzerindeki { $bot } botu da kaldırılır.
bot_of_goes = { $fonso } adlı Fonsoya ait { $service } botu da kaldırılır.
a_bot_goes = { $service } üzerindeki bir bot da kaldırılır.
bot_may_stop = { $service } üzerindeki bir bot bu anahtarı kullanıyor olabilir. Kullanıyorsa şimdilik çalışmaya devam eder ama bir dahaki başlatmada çalışmaz.
no_new_bots = Fonsolarınızın Slack’teki botları çalışmaya devam eder. Yeniden bir anahtar kaydedene kadar yeni bot bağlayamazsınız.
bot_then = { $fonso } artık oradaki mesajları okuyamaz ve yanıtlayamaz. Yeniden bot bağlamak için { $fonso } adlı Fonsonun ayrıntılarında “Bot bağlantıları” sayfasını açın.
this_bot_uses = { $service } üzerindeki { $bot } botu bu anahtarı kullanıyor.
bot_of_uses = { $fonso } adlı Fonsoya ait { $service } botu bu anahtarı kullanıyor.
a_bot_uses = { $service } üzerindeki bir bot bu anahtarı kullanıyor.
off_bot_then = Bot geri yüklemeden beri yeni bilgisayarınızda kapalı, ama eski bilgisayarınız bu botu hâlâ kullanıyor olabilir. Anahtarı silerseniz bot bir dahaki başlatmada orada da çalışmaz.

only_paired = { $computer ->
    [unnamed] Bu, yalnızca o bilgisayarla eşleştirilmiş bir cihazdan değiştirilebilir.
   *[other] Bu, yalnızca { $computer } bilgisayarıyla eşleştirilmiş bir cihazdan değiştirilebilir.
}
not_verified = Kimliğiniz doğrulanamadı. Hiçbir şey değişmedi.
bad_request = İşlem yapılamadı ve hiçbir şey değişmedi. Alfonso’nun veya CortexKit’in güncellenmesi gerekiyor olabilir.
gone = Bu artık orada değil.
fonso_unknown = { $computer ->
    [unnamed] Bu Fonso o bilgisayarda değil. Hiçbir şey değişmedi.
   *[other] Bu Fonso { $computer } bilgisayarında değil. Hiçbir şey değişmedi.
}
connected_already = Zaten bağlı veya şu anda bağlanıyor.
new_token_refused = { $service } bu tokeni kabul etmedi. Yeniden kopyalayıp yapıştırın.
new_tokens_refused = { $service } bu tokenleri kabul etmedi. Yeniden kopyalayıp yapıştırın.
new_token_missing = Token artık kasanızda değil. Yeniden yapıştırın.
new_tokens_missing = Tokenler artık kasanızda değil. Yeniden yapıştırın.
press_vault_silent = { -credential-vault } şu anda yanıt vermiyor. Birazdan yeniden deneyin.
press_unreachable = { $service } hizmetine şu anda ulaşılamıyor. Birazdan yeniden deneyin.
one_fonso_per_app = Slack’te her Fonsonun kendi botu vardır, bu yüzden bu bot başka bir Fonsoya verilemez.
no_workspace = Çalışma alanınız henüz bağlı değil. Önce onu bağlayın.
bot_is_off = Bu bot kapalı. Önce botu açın.
person_changed = Siz baktıktan sonra ad değişti. Yeniden bakın.
owner_is_for_all = Bu hesap { $service } üzerindeki tüm Fonsolarınız için size ait sayılıyor. Hesap sizin değilse “Hesap benim değil…” düğmesine basın.
store_damaged = { $computer ->
    [unnamed] { -chat-bots } o bilgisayarda verilerini okuyamıyor veya kaydedemiyor. Hiçbir şey değişmedi.
   *[other] { -chat-bots } { $computer } bilgisayarında verilerini okuyamıyor veya kaydedemiyor. Hiçbir şey değişmedi.
}
did_not_work = İşlem yapılamadı. Şu anki durum bu.

stay_behind = { $computer ->
    [unnamed] { $count ->
        [one] { $fonso } taşınırken { $services } üzerindeki botu taşınmaz. Taşındıktan sonra botu diğer bilgisayarda yeniden bağlayın.
       *[other] { $fonso } taşınırken { $services } üzerindeki botları taşınmaz. Taşındıktan sonra botları diğer bilgisayarda yeniden bağlayın.
    }
   *[other] { $count ->
        [one] { $fonso } taşınırken { $services } üzerindeki botu taşınmaz. Taşındıktan sonra botu { $computer } bilgisayarında yeniden bağlayın.
       *[other] { $fonso } taşınırken { $services } üzerindeki botları taşınmaz. Taşındıktan sonra botları { $computer } bilgisayarında yeniden bağlayın.
    }
}
