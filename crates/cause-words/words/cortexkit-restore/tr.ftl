folder_unreadable = Veriler yedekten alındı, ama alınan kopya okunamıyor. Bu yüzden hiçbir şey değiştirilmedi.
    .help = Verilerinizi geri yüklemeyi bir kez daha başlatın. Veriler yedekten yeniden alınır.
here_unreadable = { $computer ->
        [here] Bu bilgisayarda zaten veri var, ama okunamıyor. Bu yüzden hiçbir şey değiştirilmedi.
        [unnamed] O bilgisayarda zaten veri var, ama okunamıyor. Bu yüzden hiçbir şey değiştirilmedi.
       *[other] { $computer } bilgisayarında zaten veri var, ama okunamıyor. Bu yüzden hiçbir şey değiştirilmedi.
    }
    .help = Sorunun ne olduğunu bulmak için { -cortexkit } kendini denetlesin.
in_use = Veriler hâlâ kullanılıyor, bu yüzden hiçbir şey değiştirilmedi.
    .help = Biraz sonra yeniden deneyin.
no_destination = { -cortexkit } yedekteki verilerin nereye ait olduğunu bilmiyor, bu yüzden hiçbir şey değiştirilmedi. Bu bizim hatamız, sizin değil.
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
no_room = Diskte yedekteki veriler için yeterli boş yer yok.
    .help = { $needs_bytes ->
        [missing] Biraz yer açın, sonra yeniden deneyin.
       *[other] { $free_bytes ->
            [missing] Gereken yer: { $needs_bytes }. Biraz yer açın, sonra yeniden deneyin.
           *[other] Gereken yer: { $needs_bytes }, boş yer: { $free_bytes }. Biraz yer açın, sonra yeniden deneyin.
        }
    }
other_module = Yedekten gelen veriler başka bir { -cortexkit } bölümüne ait, bu yüzden kullanılmadı. Bu bizim hatamız, sizin değil.
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
plan_changed = { $computer ->
        [here] Siz silinecekleri onayladıktan sonra bu bilgisayarda bir şey değişti. Bu yüzden hiçbir şey silinmedi.
        [unnamed] Siz silinecekleri onayladıktan sonra o bilgisayarda bir şey değişti. Bu yüzden hiçbir şey silinmedi.
       *[other] Siz silinecekleri onayladıktan sonra { $computer } bilgisayarında bir şey değişti. Bu yüzden hiçbir şey silinmedi.
    }
    .help = Şimdi nelerin silineceğine bakın. Hiçbirine ihtiyacınız yoksa bir kez daha onaylayın.
run_unknown = { -cortexkit } bu adımın hangi geri yüklemeye ait olduğunu bulamıyor, bu yüzden hiçbir şey değiştirilmedi. Bu bizim hatamız, sizin değil.
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
undelivered = { $computer ->
        [here] Bu bilgisayarda, başka bir { -cortexkit } bölümüne veya başka bir bilgisayara gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
        [unnamed] O bilgisayarda, başka bir { -cortexkit } bölümüne veya başka bir bilgisayara gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
       *[other] { $computer } bilgisayarında, başka bir { -cortexkit } bölümüne veya başka bir bilgisayara gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
    }
    .help = Yerine ulaşmasını bekleyin, sonra yeniden deneyin.
update_required = { $computer ->
        [here] Yedek, bu bilgisayardakinden daha yeni bir { -cortexkit } sürümüyle alınmış. Bu yüzden bu veriler henüz geri yüklenemiyor.
        [unnamed] Yedek, o bilgisayardakinden daha yeni bir { -cortexkit } sürümüyle alınmış. Bu yüzden bu veriler henüz geri yüklenemiyor.
       *[other] Yedek, { $computer } bilgisayarındakinden daha yeni bir { -cortexkit } sürümüyle alınmış. Bu yüzden bu veriler henüz geri yüklenemiyor.
    }
    .help = Güncelleme olup olmadığına bakın.
would_delete = { $computer ->
        [here] Bu bilgisayarda silinecek veriler var ve siz bunu henüz onaylamadınız. Bu yüzden hiçbir şey silinmedi.
        [unnamed] O bilgisayarda silinecek veriler var ve siz bunu henüz onaylamadınız. Bu yüzden hiçbir şey silinmedi.
       *[other] { $computer } bilgisayarında silinecek veriler var ve siz bunu henüz onaylamadınız. Bu yüzden hiçbir şey silinmedi.
    }
    .help = Nelerin silineceğine bakın. Artık hiçbirine ihtiyacınız yoksa onaylayın.
