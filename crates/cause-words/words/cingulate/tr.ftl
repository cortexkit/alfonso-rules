app_too_old = Bunun için daha yeni bir Alfonso sürümü gerekiyor.
    .help = Alfonso uygulamasını güncelleyip yeniden deneyin.
approvals_unavailable = { $computer ->
        [here] Şu anda hiçbir şey onaylanamıyor. İzinleriniz olduğu gibi kalıyor.
        [unnamed] Bir bilgisayarda şu anda hiçbir şey onaylanamıyor. İzinleriniz olduğu gibi kalıyor.
       *[other] { $computer } bilgisayarında şu anda hiçbir şey onaylanamıyor. İzinleriniz olduğu gibi kalıyor.
    }
database_open_to_others = { $folder ->
        [missing] Bilgisayarda hesabı olan başka kişiler { -approvals } bölümünün verilerini okuyabiliyor.
       *[other] Bilgisayarda hesabı olan başka kişiler { $folder } klasöründeki { -approvals } bölümünün verilerini okuyabiliyor.
    }
    .help = Bu verilerin bulunduğu klasörün erişim izinlerini yalnızca siz açabilecek şekilde değiştirin.
modules_unknown = { -approvals }, CortexKit yazılımının hangi bölümlerinin bulunduğunu öğrenemedi.
    .help = Biraz sonra yeniden deneyin.
never_started = { -approvals } henüz hiç başlatılmadı, bu yüzden kontrol edilecek bir şey yok.
not_verified = Siz olduğunuz doğrulanmadığı için hiçbir şey değiştirilmedi.
    .help = Yeniden deneyin.
permission_too_large = Bu izin onaylanamıyor. Ya çok uzun ya da çok fazla eski iznin yerini almış.
    .help = İzni geri alıp yeniden verin. Mümkünse kapsamını daraltın.
permissions_expired = { $count ->
        [one] Diğer bilgisayarlarınız için verdiğiniz bir iznin süresi, izin gönderilemeden doldu.
       *[other] Diğer bilgisayarlarınız için verdiğiniz { $count } iznin süresi, izinler gönderilemeden doldu.
    }
    .help = O bilgisayarların çevrim içi olduğundan emin olun ve size sorulduğunda yeniden izin verin.
removals_waiting = { $count ->
        [one] Altı günden uzun süre önce bir izni geri aldınız, ama { $module } iznin kalktığını henüz doğrulamadı. O zamana kadar bu izni kullanmaya devam edebilir.
       *[other] Altı günden uzun süre önce { $count } izni geri aldınız, ama { $module } izinlerin kalktığını henüz doğrulamadı. O zamana kadar bu izinleri kullanmaya devam edebilir.
    }
    .help = { $module } bölümünü başlatın, çalışıyorsa yeniden başlatın. Kaldırdıysanız bir şey yapmanız gerekmiyor.
settings_unreadable = { -approvals } kendi ayarlarını okuyamıyor. Bu düzelene kadar gündelik onaylarda da siz olduğunuzu doğrulamanız istenecek.
    .help = { -approvals } bölümünün ayarlarını kontrol edin.
too_many_permissions = Bir kerede onaylanamayacak kadar çok izin seçildi.
    .help = Daha az izin seçin.
