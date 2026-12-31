unreadable_part = Sohbetin bu bölümü okunamıyor.
unsupported_part = Alfonso uygulamasının bu sürümü bunu gösteremiyor.
failed_no_reply = Başarısız oldu, yanıt yok
# A divider where another AI model starts replying, not an instruction. $model is its unchanged name.
model_changed = Şimdi { $model }
stopped_without_part = Durduruldu. Yanıtın bu bölümü modele ulaşmadı.
stands_still = Şu anda yeni mesaj gelmiyor. Uygulama yeniden deneyecek.
cannot_reach_views = { -chat-views } bölümüne şu anda ulaşılamıyor.
views_not_running = { -chat-views } bölümü şu anda çalışmıyor.
computer_restoring = Şu anda { $computer } yedekten geri yükleniyor. Bitince yazmaya devam edebilirsiniz.
update_computer = Bu sohbeti okumak için { $computer } üzerinde { -cortexkit } yazılımını güncelleyin.
moved = Bu Fonso artık başka bir bilgisayarda. Bu uygulama, Fonsonun sohbetini orada henüz okuyamıyor.
backup_restoring = Bu sohbet yedekten geri yükleniyor.
program_not_running = { $program } şu anda çalışmıyor. Yeniden çalışınca sohbet devam edecek.
older_need_update = { $computer ->
     [here] Eski mesajları okumak için { -cortexkit } yazılımının daha yeni bir sürümü gerekiyor. Yazılımı bu bilgisayarda güncelleyin.
     [unnamed] Eski mesajları okumak için { -cortexkit } yazılımının daha yeni bir sürümü gerekiyor. Yazılımı o bilgisayarda güncelleyin.
    *[other] Eski mesajları okumak için { -cortexkit } yazılımının daha yeni bir sürümü gerekiyor. Yazılımı { $computer } üzerinde güncelleyin.
}
older_unavailable = Eski mesajlar şu anda gösterilemiyor.
chat_needs_update = { $computer ->
     [here] Bu sohbeti okumak için { -cortexkit } yazılımının daha yeni bir sürümü gerekiyor. Yazılımı bu bilgisayarda güncelleyin.
     [unnamed] Bu sohbeti okumak için { -cortexkit } yazılımının daha yeni bir sürümü gerekiyor. Yazılımı o bilgisayarda güncelleyin.
    *[other] Bu sohbeti okumak için { -cortexkit } yazılımının daha yeni bir sürümü gerekiyor. Yazılımı { $computer } üzerinde güncelleyin.
}
send_sending = Gönderiliyor…
send_queued = Sırada: { $recipient } bu yanıtı bitirince gönderilecek
send_unconfirmed = Ulaşmamış olabilir
send_failed = Gönderilemedi
withdraw_asking = Geri alınıyor…
withdraw_checking = Mesajın geri alınıp alınmadığı kontrol ediliyor…
withdraw_delivered = Artık çok geç: mesaj ulaştı bile.
withdraw_removed = Geri alındı
withdraw_unsupported = Bu sohbette mesaj geri alınamıyor.
withdraw_unavailable = Mesaj hâlâ bekliyor. Yeniden deneyin.
withdraw_not_saved = Değişiklik kaydedilemedi. Mesaj hâlâ bekliyor.
edit_message = Düzenle
delete_message = Sil
resend_message = Yeniden gönder
not_deleted = Silinmedi: { $reason }
program_switched_off = Bu sohbetin programı kapatılmıştı.
account_limited = Sıra bu Fonsoya geldiğinde, kullandığı model hesapları sınırlarına ulaşmıştı.
no_chosen_account = Sıra bu Fonsoya geldiğinde, onun için bir model hesabı seçilemedi.
account_busy = Sıra bu Fonsoya geldiğinde, kullandığı model hesabı başka yanıtlarla meşguldü.
no_allowed_account = Bu Fonsonun kullanmasına izin verilen bir model hesabı yok.
not_checked = { -cortexkit } bölümlerinden biri mesajınızı kontrol edemedi.
vault_unreachable = Fonsonun bilgisayarındaki { -credential-vault } bölümüne ulaşılamadı.
attachment_unreadable = Fonsoyu çalıştıran program, bu mesajdaki bir dosyayı okuyamıyor.
host_setup = Fonsoyu çalıştıran program doğru ayarlanmamış.
host_version = Fonsoyu çalıştıran programın bu sürümü desteklenmiyor.
host_policy = Fonsoyu çalıştıran programdaki bir kural bu mesaja izin vermiyor.
host_handover = Bu Fonsoyu çalıştıran program zamanında geri gelmedi.
runner_restarting = Bu Fonso yeniden başlıyordu ve zamanında geri gelmedi.
session_moving = Bu Fonso hâlâ taşınıyordu veya programı değiştiriliyordu.
message_withdrawn = Mesaj bu Fonsoya ulaşmadan geri alındı.
message_superseded = Bu mesajın yerini başka bir mesaj aldı.
message_expired = Mesaj çok uzun süre bekledi ve iletilemedi.
steering_expired = İlgili yanıt, mesaj ulaşmadan sona erdi.
session_ended = Mesaj iletilmeden sohbet sona erdi.
file_gone = Mesajdaki bir dosya artık yok.
from_your_call = Aramanızdan
said_on_call = Aramada söylendi
on_ask = Bir soruya yazıldı
form_answered = { NUMBER($total) } sorudan { NUMBER($answered) } tanesi cevaplandı
ask_name_missing = Bir soru
ask_filed = Soruldu
ask_part_count = { NUMBER($count) } soru
another_session = Başka bir sohbet
ask_not_filed = Kaydedilmedi
sender_unknown = Bilinmiyor
mail_arrived = { $address } adresine { NUMBER($count) } yeni e-posta

room_posts = { NUMBER($count) } mesaj
ask_no_answer = Cevap yok
ask_default_applied = Varsayılan cevap kullanıldı.
elapsed_so_far = şu ana kadar { $duration }
command_printed = Şunu yazdı: “{ $output }”
watch_matched = Beklenen metin geldi
still_running = Hâlâ çalışıyor
command_ended = Sona erdi
notice_sent = Bir duyuru gönderdi
command_exit = Çıkış kodu: { $code }
file_size_bytes = { $number } B
file_size_kilobytes = { $number } KB
file_size_megabytes = { $number } MB
worker_running = Sürüyor
worker_pending = Bekliyor
worker_failed = Başarısız oldu
worker_stopped = Durduruldu
