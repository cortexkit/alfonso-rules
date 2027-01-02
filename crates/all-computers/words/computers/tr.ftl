healthy = Her şey yolunda
need_attention = İlgilenilecek bölüm: { NUMBER($count) }
off_as_of = { $at } itibarıyla çevrimdışı
off = Çevrimdışı
too_old = CortexKit sürümü bölümleri burada göstermek için çok eski.
refused = Bölümlerini bu cihazla paylaşmıyor.
with = { $parts } ile birlikte
missing = –
version_unknown = Bilinmiyor
unnamed_computer = Adsız bilgisayar

parts_need_attention = { NUMBER($count) } bölümle ilgilenmeniz gerekiyor
older_than_on = { $computer ->
    [unnamed] { NUMBER($count) } bölümün sürümü başka bir bilgisayardakinden eski
   *[other] { NUMBER($count) } bölümün sürümü { $computer } bilgisayarındakinden eski
}
older_than_on_others = { NUMBER($count) } bölümün sürümü diğer bilgisayarlarınızdakinden eski
version_and_newest = { $version }, en yenisi { $newest }
not_running = Çalışmıyor.

from_to = { $from } → { $to }
only_to = { $to }
others_first = { $computer ->
    [unnamed] Adsız bir bilgisayarda sürüm { $version }
   *[other] { $computer } bilgisayarında sürüm { $version }
}
others_next = { $computer ->
    [unnamed] { $before }, adsız bir bilgisayarda { $version }
   *[other] { $before }, { $computer } bilgisayarında { $version }
}
others_end = { $before }.
comes_with = { $part } ile birlikte yayımlanır.
older_notes_missing = Daha eski sürüm notları burada yok.
updates = { NUMBER($count) } güncelleme
up_to_date = Güncel
off_updates = Çevrimdışı. Son durumda { NUMBER($count) } güncelleme bekliyordu
updates_unknown = Güncelleme olup olmadığı bilinmiyor.
switched_off = { $computer ->
    [unnamed] O bilgisayarda bu cihazdan güncelleme kapalı.
   *[other] { $computer } bilgisayarında bu cihazdan güncelleme kapalı.
}
doesnt_count = { $computer ->
    [unnamed] Burada verdiğiniz onaylar o bilgisayarda henüz geçerli değil.
   *[other] Burada verdiğiniz onaylar { $computer } bilgisayarında henüz geçerli değil.
}
asks_there = O bilgisayarın ekranında “Siz olduğunuzu doğrulayın” yazıyor. Güncellemeyi orada başlatın.
no_room = Güncelleme öncesi yedek için diskinde yer yok.
unfinished = Yarım kalan güncellemeyi veya Setup ile kurulumu önce o bilgisayarda tamamlayın.
not_checked = Güncelleme kontrolü henüz tamamlanmadı.
clocks_differ = O bilgisayarın saati bu cihazın saatinden çok farklı. İkisinde de saati kontrol edin.
start_there = Güncelleme buradan başlatılamadı. O bilgisayarda başlatın.
not_from_here = Şu anda buradan güncellenemiyor.

updating = Güncelleniyor…
downloading = İndiriliyor, %{ $percent }
downloading_some = İndiriliyor…
backing_up = Yedekleniyor…
installing = Yükleniyor…
restarting = Yeniden başlatılıyor…
checking = Kontrol ediliyor…

updates_heading = Güncellemeler
your_computers = Bilgisayarlarınız
whats_new = Yenilikler
older_heading = Başka bir bilgisayarda daha yeni
other_parts = Diğer bölümler
needs_attention_heading = İlgilenilecek bölümler
for_computers = { $computers } için
for_count = { NUMBER($count) } bilgisayar için
on_computer = { $computer ->
    [unnamed] adsız bir bilgisayarda
   *[other] { $computer } bilgisayarında
}

update_all = Tüm bilgisayarları güncelle…
update_all_title = Tüm bilgisayarlar güncellensin mi?
open_one = { $computer ->
    [unnamed] Bilgisayarı güncelle…
   *[other] { $computer } bilgisayarını güncelle…
}
open_one_title = { $computer ->
    [unnamed] Bilgisayar güncellensin mi?
   *[other] { $computer } bilgisayarı güncellensin mi?
}
what_happens_on_one = { $computer ->
    [unnamed] Bilgisayardaki Fonsolar yaklaşık bir dakika durur, sonra kendiliğinden devam eder.
   *[other] { $computer } bilgisayarındaki Fonsolar yaklaşık bir dakika durur, sonra kendiliğinden devam eder.
}
what_happens = Her bilgisayardaki Fonsolar yaklaşık bir dakika durur, sonra kendiliğinden devam eder.
what_happens_in_turn = Her bilgisayardaki Fonsolar yaklaşık bir dakika durur, sonra kendiliğinden devam eder. Bilgisayarlar sırayla güncellenir.
what_happens_here_last = { $computer ->
    [unnamed] Her bilgisayardaki Fonsolar yaklaşık bir dakika durur, sonra kendiliğinden devam eder. Bu bilgisayar en son güncellenir, çünkü Alfonso bu sırada yeniden başlar.
   *[other] Her bilgisayardaki Fonsolar yaklaşık bir dakika durur, sonra kendiliğinden devam eder. { $computer } en son güncellenir, çünkü Alfonso bu sırada yeniden başlar.
}
update_some = { NUMBER($count) } bilgisayarı güncelle
update_one = { $computer ->
    [unnamed] Bilgisayarı güncelle
   *[other] { $computer } bilgisayarını güncelle
}
updating_computers = Bilgisayarlarınız güncelleniyor
may_close_window = Bu pencereyi kapatabilirsiniz. Güncellemeler devam eder.
may_close_app = Alfonso uygulamasını kapatabilirsiniz. Sıradaki bilgisayarı güncellemek için uygulamayı yeniden açın.
stop_after = { $computer ->
    [unnamed] Bu bilgisayardan sonra dur
   *[other] { $computer } bilgisayarından sonra dur
}
stops_after = { $computer ->
    [unnamed] Önce bu bilgisayarın güncellemesi tamamlanır.
   *[other] Önce { $computer } bilgisayarının güncellemesi tamamlanır.
} { $count ->
    [one] Diğeri olduğu gibi kalır.
   *[other] Diğerleri olduğu gibi kalır.
}

waits_for = { $computer ->
    [unnamed] Başka bir bilgisayarı bekliyor
   *[other] { $computer } bilgisayarını bekliyor
}
starting = Başlatılıyor…
away_since = { $computer ->
    [unnamed] Bilgisayar { $at } sonrasında yeniden bağlanmadı.
   *[other] { $computer } bilgisayarı { $at } sonrasında yeniden bağlanmadı.
}
away = { $computer ->
    [unnamed] Bilgisayar henüz yeniden bağlanmadı.
   *[other] { $computer } bilgisayarı henüz yeniden bağlanmadı.
}
updated = Güncellendi
updated_not_running = Güncellendi, ama { $parts } çalışmıyor.
updated_need_attention = Güncellendi, ama { $parts } ile ilgilenmeniz gerekiyor.
nothing_changed = Güncelleme başarısız oldu. O bilgisayarda hiçbir şey değişmedi.
not_finished = Güncelleme tamamlanmadı. O bilgisayarda kontrol edin.
not_finished_yet = Henüz bitmedi. Güncellemeyi bir kez daha başlatın.
off_now = Şu anda çevrimdışı. Çevrimiçi olduğunda güncelleyin.
busy = O bilgisayarda başka bir güncelleme sürüyor.
asks_first = Bu cihaza o bilgisayarda da izin vermeniz gerekiyor.
allow_there = { $computer ->
    [unnamed] Önce o bilgisayarda bu cihaza izin verin. İzin isteği şu anda o bilgisayarın ekranında.
   *[other] Önce { $computer } bilgisayarında bu cihaza izin verin. İzin isteği şu anda o bilgisayarın ekranında.
}
doesnt_start = { $computer ->
    [unnamed] Bilgisayar güncellemesini henüz başlatmadı.
   *[other] { $computer } bilgisayarı güncellemesini henüz başlatmadı.
}
not_started = Başlatılmadı.

but_not_running = { $computer ->
    [unnamed] Bilgisayar güncellendi, ama { $parts } çalışmıyor.
   *[other] { $computer } güncellendi, ama { $parts } çalışmıyor.
}
but_need_attention = { $computer ->
    [unnamed] Bilgisayar güncellendi, ama { $parts } ile ilgilenmeniz gerekiyor.
   *[other] { $computer } güncellendi, ama { $parts } ile ilgilenmeniz gerekiyor.
}
didnt_finish = { $computer ->
    [unnamed] Bilgisayarın güncellemesi tamamlanmadı.
   *[other] { $computer } bilgisayarında güncelleme tamamlanmadı.
}
all_the_same = { $computer ->
    [unnamed] { $before } Sıradaki bilgisayar yine de güncellensin mi?
   *[other] { $before } { $computer } yine de güncellensin mi?
}

again_too_late = Onayınızın süresi doldu. { $computers } için bir kez daha onay verin.
again_too_late_count = Onayınızın süresi doldu. { NUMBER($count) } bilgisayar için bir kez daha onay verin.
again_changed = Bekleyen güncellemeler değişti. { $computers } için bir kez daha onay verin.
again_changed_count = Bekleyen güncellemeler değişti. { NUMBER($count) } bilgisayar için bir kez daha onay verin.
again = { $computers } için bir kez daha onay verin.
again_count = { NUMBER($count) } bilgisayar için bir kez daha onay verin.

refused_changed = { $computer ->
    [unnamed] O bilgisayarda bekleyen güncellemeler değişti. Bunlara bakıp bir kez daha onay verin.
   *[other] { $computer } bilgisayarında bekleyen güncellemeler değişti. Bunlara bakıp bir kez daha onay verin.
}
refused_too_late = Onayınızın süresi doldu. Bir kez daha onay verin.
refused_clocks = { $computer ->
    [unnamed] Bu cihazın saati ile bilgisayarın saati birbirinden çok farklı. İkisinde de saati kontrol edin, sonra bir kez daha onay verin.
   *[other] Bu cihazın saati ile { $computer } bilgisayarının saati birbirinden çok farklı. İkisinde de saati kontrol edin, sonra bir kez daha onay verin.
}
refused_not_kept = { $computer ->
    [unnamed] O bilgisayarda artık onayınız yok. Bir kez daha onay verin.
   *[other] { $computer } bilgisayarında artık onayınız yok. Bir kez daha onay verin.
}
refused_not_valid = { $computer ->
    [unnamed] Bilgisayar onayınızı kabul edemedi, bu yüzden güncellenmedi.
   *[other] { $computer } onayınızı kabul edemedi, bu yüzden güncellenmedi.
}
rests_on = { $computer ->
        [unnamed] Şimdilik çalışmıyor
       *[other] Şimdilik { $computer } bilgisayarında çalışmıyor
    }
rests_removed = { $computer ->
        [unnamed] Bu Fonso, hesabınızdan kaldırılan bilgisayarda şimdilik çalışmıyor.
       *[other] { $computer } bilgisayarı hesabınızdan kaldırıldığı için bu Fonso şimdilik orada çalışmıyor.
    }
rests_open_there = Yeniden çalışmasını istiyorsanız o bilgisayarda Alfonso’nun “Bilgisayarlar” sayfasını açın.
rests_for_now = { $computer ->
        [unnamed] Bu Fonso şimdilik çalışmıyor.
       *[other] Bu Fonso şimdilik { $computer } bilgisayarında çalışmıyor.
    }
removed_here = Bu bilgisayar hesabınızdan kaldırıldı
rest_here_one = { $fonso ->
        [unnamed] Bu bilgisayardaki Fonso artık başka bir bilgisayarda çalışıyor olabilir. Bu yüzden şimdilik burada çalışmıyor. Otomasyonları da burada çalışmıyor. Ona gönderilen mesajlar bekliyor. Bu bilgisayarı yeniden eklerseniz her şey kendiliğinden devam eder.
       *[other] { $fonso } artık başka bir bilgisayarda çalışıyor olabilir. Bu yüzden şimdilik burada çalışmıyor. Otomasyonları da burada çalışmıyor. Ona gönderilen mesajlar bekliyor. Bu bilgisayarı yeniden eklerseniz her şey kendiliğinden devam eder.
    }
rest_here_several = Bu bilgisayardaki { $count } Fonso artık başka bir bilgisayarda çalışıyor olabilir. Bu yüzden şimdilik burada çalışmıyorlar. Otomasyonları da burada çalışmıyor. Onlara gönderilen mesajlar bekliyor. Bu bilgisayarı yeniden eklerseniz her şey kendiliğinden devam eder.
add_again = Bu bilgisayarı ekle…
let_one_work = Burada çalışmasına izin ver
let_several_work = Burada çalışmalarına izin ver
only_if_one = Bu Fonso başka hiçbir bilgisayarda yoksa burada çalışmasına izin verin. Başka bir bilgisayarda zaten çalışıyorsa aynı Fonso iki bilgisayarda birden çalışır.
only_if_several = Fonsoların hiçbiri başka bir bilgisayarda yoksa burada çalışmalarına izin verin. Başka bir bilgisayarda zaten çalışan her Fonso iki bilgisayarda birden çalışır.
rests_here = Şimdilik burada çalışmıyor
rests_here_because = Bu bilgisayar hesabınızdan kaldırıldığı için şimdilik burada çalışmıyor.
rests_here_in_chat = { $fonso ->
        [unnamed] Bu bilgisayar hesabınızdan kaldırıldığı için bu Fonso şimdilik burada çalışmıyor. Mesajlarınız bekliyor.
       *[other] Bu bilgisayar hesabınızdan kaldırıldığı için { $fonso } şimdilik burada çalışmıyor. Mesajlarınız bekliyor.
    }
open_computers = “Bilgisayarlar” sayfasını aç
waits_while_resting = { $fonso ->
        [unnamed] Bekliyor. Bu Fonso şimdilik burada çalışmıyor.
       *[other] Bekliyor. { $fonso } şimdilik burada çalışmıyor.
    }
