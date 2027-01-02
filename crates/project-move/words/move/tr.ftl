workspace = Çalışma alanı
change = Değiştir
no_workspace = Çalışma alanı yok
unnamed_workspace = Adsız çalışma alanı
choose = { $computer ->
    [here] { $project ->
        [unnamed] Bu bilgisayarda. Bu projenin ait olacağı çalışma alanını seçin.
       *[other] Bu bilgisayarda. { $project } projesinin ait olacağı çalışma alanını seçin.
    }
    [unnamed] { $project ->
        [unnamed] O bilgisayarda. Bu projenin ait olacağı çalışma alanını seçin.
       *[other] O bilgisayarda. { $project } projesinin ait olacağı çalışma alanını seçin.
    }
   *[other] { $project ->
        [unnamed] { $computer } bilgisayarında. Bu projenin ait olacağı çalışma alanını seçin.
       *[other] { $computer } bilgisayarında. { $project } projesinin ait olacağı çalışma alanını seçin.
    }
}
project_count = { NUMBER($count) } proje
known_by = { $count }: { $names }
known_by_more = { $count }: { $names }, …

title = { $project ->
    [unnamed] { $workspace ->
        [unnamed] Bu proje o çalışma alanına taşınsın mı?
       *[other] Bu proje { $workspace } çalışma alanına taşınsın mı?
    }
   *[other] { $workspace ->
        [unnamed] { $project } projesi o çalışma alanına taşınsın mı?
       *[other] { $project } projesi { $workspace } çalışma alanına taşınsın mı?
    }
}
stays = Klasörler ve projeye özel bellek kayıtları projede kalır.
comes_along = { $fonsos } projeyle birlikte taşınır. Klasörler ve projeye özel bellek kayıtları projede kalır.
some_come_along = { NUMBER($count) } Fonso projeyle birlikte taşınır. Klasörler ve projeye özel bellek kayıtları projede kalır.
shares = { $from ->
    [unnamed] { $to ->
        [unnamed] Önceki çalışma alanının ortak kuralları ve bellek kayıtları orada kalır. Proje taşınınca yeni çalışma alanının ortak kuralları ve bellek kayıtları bu proje için geçerli olur.
       *[other] Önceki çalışma alanının ortak kuralları ve bellek kayıtları orada kalır. Proje taşınınca { $to } çalışma alanının ortak kuralları ve bellek kayıtları bu proje için geçerli olur.
    }
   *[other] { $to ->
        [unnamed] { $from } çalışma alanının ortak kuralları ve bellek kayıtları orada kalır. Proje taşınınca yeni çalışma alanının ortak kuralları ve bellek kayıtları bu proje için geçerli olur.
       *[other] { $from } çalışma alanının ortak kuralları ve bellek kayıtları orada kalır. Proje taşınınca { $to } çalışma alanının ortak kuralları ve bellek kayıtları bu proje için geçerli olur.
    }
}
shares_first = { $to ->
    [unnamed] Proje taşınınca yeni çalışma alanının ortak kuralları ve bellek kayıtları bu proje için geçerli olur.
   *[other] Proje taşınınca { $to } çalışma alanının ortak kuralları ve bellek kayıtları bu proje için geçerli olur.
}
ends = { $workspace ->
    [missing] { $fonso } şu anda { $supervisor } adlı Fonsoya bağlı. Proje taşınınca bu bağ sona erer ve { $fonso } size bağlı olur.
   *[other] { $fonso } şu anda { $workspace } çalışma alanındaki { $supervisor } adlı Fonsoya bağlı. Proje taşınınca bu bağ sona erer ve { $fonso } size bağlı olur.
}
more_end = { $count ->
    [one] Yöneticisi projeyle birlikte taşınmayan { NUMBER($count) } Fonso daha var. Proje taşınınca bu bağ da sona erer ve o Fonso size bağlı olur.
   *[other] Yöneticisi projeyle birlikte taşınmayan { NUMBER($count) } Fonso daha var. Proje taşınınca bu bağlar da sona erer ve o Fonsolar size bağlı olur.
}
some_end = { $count ->
    [one] Yöneticisi projeyle birlikte taşınmayan { NUMBER($count) } Fonso var. Proje taşınınca bu bağ sona erer ve o Fonso size bağlı olur.
   *[other] Yöneticisi projeyle birlikte taşınmayan { NUMBER($count) } Fonso var. Proje taşınınca bu bağlar sona erer ve o Fonsolar size bağlı olur.
}
move_now = Taşı
cancel = Vazgeç
close = Kapat
try_again = Yeniden dene

changed = Bu arada bir şey değişti. Yeniden bakın.
unread = Proje taşınırsa nelerin değişeceği şu anda görülemiyor.
cant_agree = Bilgisayarlarınız şu anda bu konuda anlaşamıyor. Hiçbir şey taşınmadı. Birazdan yeniden deneyin.
gone = Bu proje artık yok.
workspace_gone = Bu çalışma alanı artık yok. Başka birini seçin.
not_permitted = { $computer ->
    [here] Bu cihazın bu bilgisayarda proje taşıma izni yok.
    [unnamed] Bu cihazın o bilgisayarda proje taşıma izni yok.
   *[other] Bu cihazın { $computer } bilgisayarında proje taşıma izni yok.
}
not_moved = Proje taşınamadı.
not_known = Projenin taşınıp taşınmadığı henüz bilinmiyor.
