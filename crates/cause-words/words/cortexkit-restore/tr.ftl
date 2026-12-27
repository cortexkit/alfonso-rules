folder_unreadable = Bu bölümün verileri yedekten alındı, ama alınan kopya okunamıyor. Bu yüzden bölümün bilgisayardaki verileri değiştirilmedi.
    .help = Verilerinizi geri yüklemeyi bir kez daha başlatın. Veriler yedekten yeniden alınır.
here_unreadable = { $computer ->
        [here] Bu bilgisayarda bu bölüme ait veriler zaten var, ama okunamıyor. Bu yüzden bu veriler değiştirilmedi.
        [unnamed] O bilgisayarda bu bölüme ait veriler zaten var, ama okunamıyor. Bu yüzden bu veriler değiştirilmedi.
       *[other] { $computer } bilgisayarında bu bölüme ait veriler zaten var, ama okunamıyor. Bu yüzden bu veriler değiştirilmedi.
    }
    .help = Sorunun ne olduğunu bulmak için { -cortexkit } kendini denetlesin.
in_use = Bu bölümün verileri hâlâ kullanılıyor, bu yüzden değiştirilmedi.
    .help = Biraz sonra yeniden deneyin.
no_destination = { -cortexkit } bu bölümün yedekteki verilerinin nereye ait olduğunu bilmiyor, bu yüzden bölümün verileri değiştirilmedi. Bu bizim hatamız, sizin değil.
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
no_room = Diskte bu bölümün yedekteki verileri için yeterli boş yer yok.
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
        [here] Siz silinecekleri onayladıktan sonra bu bilgisayarda bir şey değişti. Bu yüzden bu bölümün verileri silinmedi.
        [unnamed] Siz silinecekleri onayladıktan sonra o bilgisayarda bir şey değişti. Bu yüzden bu bölümün verileri silinmedi.
       *[other] Siz silinecekleri onayladıktan sonra { $computer } bilgisayarında bir şey değişti. Bu yüzden bu bölümün verileri silinmedi.
    }
    .help = Şimdi nelerin silineceğine bakın. Hiçbirine ihtiyacınız yoksa bir kez daha onaylayın.
run_unknown = { -cortexkit } bu adımın hangi geri yüklemeye ait olduğunu bulamıyor, bu yüzden bu bölümün verileri değiştirilmedi. Bu bizim hatamız, sizin değil.
    .help = Nedeninin bulunabilmesi için bir tanılama raporu gönderin.
undelivered = { $computer ->
        [here] { $module ->
            [missing] { $to_computer ->
                [missing] Bu bilgisayarda, başka bir { -cortexkit } bölümüne veya başka bir bilgisayara gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
                [unnamed] Bu bilgisayarda, başka bir bilgisayara gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
               *[other] Bu bilgisayarda, { $to_computer } bilgisayarına gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
            }
           *[other] Bu bilgisayarda, { $module } bölümüne gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
        }
        [unnamed] { $module ->
            [missing] { $to_computer ->
                [missing] O bilgisayarda, başka bir { -cortexkit } bölümüne veya başka bir bilgisayara gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
                [unnamed] O bilgisayarda, başka bir bilgisayara gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
               *[other] O bilgisayarda, { $to_computer } bilgisayarına gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
            }
           *[other] O bilgisayarda, { $module } bölümüne gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
        }
       *[other] { $module ->
            [missing] { $to_computer ->
                [missing] { $computer } bilgisayarında, başka bir { -cortexkit } bölümüne veya başka bir bilgisayara gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
                [unnamed] { $computer } bilgisayarında, başka bir bilgisayara gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
               *[other] { $computer } bilgisayarında, { $to_computer } bilgisayarına gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
            }
           *[other] { $computer } bilgisayarında, { $module } bölümüne gitmeyi bekleyen bir şey var. Kaybolmasın diye hiçbir şey değiştirilmedi.
        }
    }
    .help = Beklemekle hiçbir şey kaybetmezsiniz. Yerine ulaştıktan sonra yeniden deneyin.
update_required = { $computer ->
        [here] Yedek, bu bilgisayardakinden daha yeni bir { -cortexkit } sürümüyle alınmış. Bu yüzden bu veriler henüz geri yüklenemiyor.
        [unnamed] Yedek, o bilgisayardakinden daha yeni bir { -cortexkit } sürümüyle alınmış. Bu yüzden bu veriler henüz geri yüklenemiyor.
       *[other] Yedek, { $computer } bilgisayarındakinden daha yeni bir { -cortexkit } sürümüyle alınmış. Bu yüzden bu veriler henüz geri yüklenemiyor.
    }
    .help = Güncelleme olup olmadığına bakın.
would_delete = { $computer ->
        [here] Bu bilgisayarda bu bölümün silinecek verileri var ve siz bunu henüz onaylamadınız. Bu yüzden bu veriler silinmedi.
        [unnamed] O bilgisayarda bu bölümün silinecek verileri var ve siz bunu henüz onaylamadınız. Bu yüzden bu veriler silinmedi.
       *[other] { $computer } bilgisayarında bu bölümün silinecek verileri var ve siz bunu henüz onaylamadınız. Bu yüzden bu veriler silinmedi.
    }
    .help = Nelerin silineceğine bakın. Artık hiçbirine ihtiyacınız yoksa onaylayın.
