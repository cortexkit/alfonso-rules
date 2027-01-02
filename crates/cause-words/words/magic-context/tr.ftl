memories_unreadable = Bellek kayıtları şu anda okunamıyor.
    .help = Biraz sonra yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
chats_unreadable = Bu sohbetin bilgileri şu anda okunamıyor.
    .help = Biraz sonra yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
search_unreadable = Bu sohbetin mesajlarında şu anda arama yapılamıyor.
    .help = Biraz sonra yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
messages_lost = Bu sohbetteki bazı eski mesajlarda arama yapılamıyor, çünkü kayıtlı kopyaları okunamıyor.
chat_ready_with_next_message = Bunu sohbetteki bir sonraki mesajdan sonra görebilirsiniz.
    .help = Bunu görmek için sohbette bir mesaj gönderin.
chat_not_started = Bunu sohbetteki bir sonraki yanıttan sonra görebilirsiniz.
    .help = Bunu görmek için sohbette bir mesaj gönderin.
project_without_chats = { $project ->
        [missing] Bu projede { -context-and-memory-manager } bölümünü kullanmış bir sohbet henüz yok.
        [unnamed] Bu projede { -context-and-memory-manager } bölümünü kullanmış bir sohbet henüz yok.
       *[other] { $project } projesinde { -context-and-memory-manager } bölümünü kullanmış bir sohbet henüz yok.
    }
memory_gone = Bu bellek kaydı artık yok.
summary_gone = Bu özet artık yok.
chat_unknown = { -context-and-memory-manager } bu sohbeti tanımıyor.
    .help = Sohbetin kendisi bundan etkilenmez.
chat_not_unique = İki sohbetin kimliği aynı olduğu için ikisi de gösterilemiyor. Bu bizim hatamız, sizin yapabileceğiniz bir şey yok.
    .help = Sohbetleriniz eskisi gibi çalışır.
head_changed_meanwhile = Bu sohbetin bağlamı bu arada değişti.
    .help = Güncel hâlini görmek için yeniden açın.
answer_too_large = Bu içerik gösterilemeyecek kadar büyük.
chat_being_deleted = Bu sohbet siliniyor.
function_unknown = Bu { -context-and-memory-manager } sürümü bunu henüz yapamıyor.
    .help = { -context-and-memory-manager } bölümünü güncelleyin.
store_unreadable = { $computer ->
        [here] { -context-and-memory-manager } yedekteki kendi verilerini okuyamadı, bu yüzden bu bilgisayardaki önceki veriler olduğu gibi duruyor.
        [unnamed] { -context-and-memory-manager } yedekteki kendi verilerini okuyamadı, bu yüzden o bilgisayardaki önceki veriler olduğu gibi duruyor.
       *[other] { -context-and-memory-manager } yedekteki kendi verilerini okuyamadı, bu yüzden { $computer } bilgisayarındaki önceki veriler olduğu gibi duruyor.
    }
    .help = Başka bir yedeği deneyin.
kept_not_written = { $computer ->
        [here] { -context-and-memory-manager } bu bilgisayarda oluşturduklarınızı yedeğe ekleyemedi, bu yüzden bu bilgisayardaki önceki veriler olduğu gibi duruyor.
        [unnamed] { -context-and-memory-manager }, o bilgisayarda oluşturduklarınızı yedeğe ekleyemedi, bu yüzden o bilgisayardaki önceki veriler olduğu gibi duruyor.
       *[other] { -context-and-memory-manager }, { $computer } bilgisayarında oluşturduklarınızı yedeğe ekleyemedi, bu yüzden oradaki önceki veriler olduğu gibi duruyor.
    }
    .help = Yeniden deneyin. Sorun sürerse { -cortexkit } kendini denetlesin.
fonso_not_made_here = { $computer ->
        [here] Şu anda bu bilgisayarda yaşayan bir Fonso bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
        [unnamed] Şu anda o bilgisayarda yaşayan bir Fonso bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
       *[other] Şu anda { $computer } bilgisayarında yaşayan bir Fonso bu yedekle daha yeni verilerini kaybederdi, bu yüzden hiçbir şey değiştirilmedi.
    }
    .help = Yedeği başka bir bilgisayara geri yükleyin veya önce bu Fonsoyu başka bir bilgisayara taşıyın.
summary_without_model = Şu anda hiçbir yapay zekâ modeli bu sohbeti özetleyemiyor.
summary_approval_changed = Harcama sınırınız kontrol edildikten sonra bu sohbetin özeti için geçerli olan fiyat veya hesap değişti.
    .help = Sınır, bir sonraki özet için yeniden kontrol edilir.
summary_totals_missing = Diğer bilgisayarlarınızdaki harcamalar kontrol edilemediği için bu sohbetin özetleri bekliyor.
    .help = Birkaç dakikada bir yeniden denenir.
database_damaged = { $computer ->
        [here] { -context-and-memory-manager } bölümünün veritabanlarından biri bozulmuş. Bu yüzden bu bilgisayardaki sohbetler devam edemiyor.
        [unnamed] { -context-and-memory-manager } bölümünün veritabanlarından biri bozulmuş. Bu yüzden o bilgisayardaki sohbetler devam edemiyor.
       *[other] { -context-and-memory-manager } bölümünün veritabanlarından biri bozulmuş. Bu yüzden { $computer } bilgisayarındaki sohbetler devam edemiyor.
    }
    .help = Bir yedek seçin. Yedeğiniz yoksa bir tanılama raporu gönderin. Dosyayı silmeyin. İçeriğini kurtarmak hâlâ mümkün olabilir.
database_missing = { $computer ->
        [here] Bellek kayıtlarınızı, notlarınızı ve özetlerinizi içeren veritabanı (mc.db) bulunamıyor. Bu yüzden bu bilgisayardaki sohbetler devam edemiyor.
        [unnamed] Bellek kayıtlarınızı, notlarınızı ve özetlerinizi içeren veritabanı (mc.db) bulunamıyor. Bu yüzden o bilgisayardaki sohbetler devam edemiyor.
       *[other] Bellek kayıtlarınızı, notlarınızı ve özetlerinizi içeren veritabanı (mc.db) bulunamıyor. Bu yüzden { $computer } bilgisayarındaki sohbetler devam edemiyor.
    }
    .help = Dosyayı taşıdıysanız eski yerine koyun. Taşımadıysanız bir yedek seçin. Yedeğiniz yoksa bir tanılama raporu gönderin.
