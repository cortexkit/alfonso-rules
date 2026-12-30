running_named = { $lost } geri yükleniyor
running_day = { DAY($day) } tarihli yedek geri yükleniyor
running = Bir bilgisayar geri yükleniyor
interrupted = Geri yükleme kesintiye uğradı
undoing = Geri yükleme geri alınıyor
undo_interrupted = Geri alma kesintiye uğradı
spending_stopped = Bu bilgisayarda zaten harcama kayıtları var
spending_advice = Harcama geçmişi olmayan bir bilgisayar kullanın. Alfonso iki geçmişi birleştiremez.
download_stopped = Geri yükleme indirme sırasında durdu
stopped = Geri yükleme durdu
partial = Yedeğin yalnızca bir bölümü geri yüklendi
expired = Geri yükleme süresi doldu
undone = Geri yükleme geri alındı
done_named = { $lost } geri döndü
done_day = { DAY($day) } tarihli yedekten geri yüklendi
done = Geri yükleme tamamlandı
unknown = Geri yükleme durumu

goes_on = Bu kendiliğinden devam edecek.
starts_again = { $computer ->
     [here] Bu bilgisayar yeniden açılınca işlem devam eder.
     [unnamed] Bu bilgisayar yeniden açılınca işlem devam eder.
    *[other] { $computer } bilgisayarı yeniden açılınca işlem devam eder.
    }
go_on_in_alfonso = { $computer ->
     [here] Bu bilgisayarda Alfonso üzerinden devam edebilirsiniz.
     [unnamed] Bu bilgisayarda Alfonso üzerinden devam edebilirsiniz.
    *[other] { $computer } bilgisayarında Alfonso üzerinden devam edebilirsiniz.
    }
unchanged = Hiçbir şey değişmedi.
lost_removed = { $lost } artık hesabınızda değil.

chats = { $computer ->
     [here] Bu işlem bitene kadar bu bilgisayardaki sohbetlere yazamazsınız.
     [unnamed] Bu işlem bitene kadar bu bilgisayardaki sohbetlere yazamazsınız.
    *[other] Bu işlem bitene kadar { $computer } bilgisayarındaki sohbetlere yazamazsınız.
    }
unknown_part = Yedeğin bir bölümü
waiting = Bekliyor
downloading = İndiriliyor
ready = Hazır
placing = Geri yükleniyor
back = Geri yüklendi
left_out = Atlandı
as_before = Eskisi gibi
bytes = { $done } / { $total }

checklist = Yapılacaklar
tick_not_sent = Görev listesindeki değişikliğiniz gönderilmedi.
tick_refused = Bilgisayar görev listesindeki değişikliğinizi kabul etmedi.
tick_uncertain = Görev listesindeki değişikliğiniz bilgisayara ulaşmış olabilir.
list_label = Geri yükleniyor
