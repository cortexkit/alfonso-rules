start = Yeni Fonso…
start_detail = Çalışma alanını ve projeyi seçin, ardından Fonsoyu işe alın
create = Oluştur
new_fonso = Yeni Fonso
choose_folder = Proje klasörünü seçin
pick = Seç
back = Geri
made_new = { $name } (yeni)

pick_workspace = Bir çalışma alanı seçin veya yenisinin adını yazın
pick_project = Bir proje seçin veya yenisinin adını yazın
pick_listed_workspace = Bir çalışma alanı seçin
pick_listed_project = Bir proje seçin
which_workspace = { $project ->
    [unnamed] Bu proje hangi çalışma alanına eklensin?
   *[other] { $project } hangi çalışma alanına eklensin?
}
reading_workspaces = Çalışma alanları yükleniyor…
workspaces_unread = Çalışma alanları şu anda yüklenemiyor.
reading_projects = Projeler yükleniyor…
projects_unread = Projeler şu anda yüklenemiyor.

no_workspace = Çalışma alanı dışında
unnamed_workspace = Adsız çalışma alanı
unnamed_project = Adsız proje
project_count = { NUMBER($count) } proje
fonso_count = { NUMBER($count) } Fonso
counts = { $projects } · { $fonsos }
known_by = { $names } · { $counts }
new_workspace = Yeni çalışma alanı…
type_name = Adını yazın
create_workspace = “{ $name }” çalışma alanını oluştur
first_project_next = Sonra ilk projesini oluşturun
first_project_is = { $project ->
    [unnamed] Bu, çalışma alanının ilk projesi olacak
   *[other] İlk projesi: { $project }
}

no_project = Projesiz
no_project_detail = Bir projeye ait olmayan işler için
no_project_search = hiçbiri proje yok
projects = Projeler
other_projects = Diğer projeler
becomes_head = Henüz sorumlu yok, yönetimi yeni Fonso üstlenecek
joins_head = { $head ->
    [unnamed] Yeni Fonso, sorumlu Fonsoya bağlı olacak
   *[other] Yeni Fonso, { $head } adlı Fonsoya bağlı olacak
}
in_workspace = { $workspace ->
    [missing] Çalışma alanı dışında
   *[other] { $workspace } çalışma alanında
}
in_workspace_becomes_head = { $workspace ->
    [missing] Çalışma alanı dışında · Henüz sorumlu yok, yönetimi yeni Fonso üstlenecek
   *[other] { $workspace } çalışma alanında · Henüz sorumlu yok, yönetimi yeni Fonso üstlenecek
}
in_workspace_joins_head = { $workspace ->
    [missing] { $head ->
        [unnamed] Çalışma alanı dışında · Yeni Fonso, sorumlu Fonsoya bağlı olacak
       *[other] Çalışma alanı dışında · Yeni Fonso, { $head } adlı Fonsoya bağlı olacak
    }
   *[other] { $head ->
        [unnamed] { $workspace } çalışma alanında · Yeni Fonso, sorumlu Fonsoya bağlı olacak
       *[other] { $workspace } çalışma alanında · Yeni Fonso, { $head } adlı Fonsoya bağlı olacak
    }
}
from_folder = Klasörden yeni proje…
opens_folder_picker = Klasör seçme penceresini açar
without_folder = Klasörsüz yeni proje…
new_project = Yeni proje…
create_project = “{ $name }” projesini oluştur
without_folder_detail = Klasörsüz: kod veya dosya içermeyen işler için
workspace = Çalışma alanı
workspace_head = { $workspace ->
    [unnamed] Çalışma alanının sorumlusu
   *[other] { $workspace } çalışma alanının sorumlusu
}
leads = { $workspace ->
    [unnamed] Bu çalışma alanındaki tüm projeleri yönetir ve size bağlıdır
   *[other] { $workspace } çalışma alanındaki tüm projeleri yönetir ve size bağlıdır
}

another_computer = Başka bir bilgisayarda…
project_on_computer = Önce projeyi { $computer } bilgisayarında oluşturun
project_on_other_computers = Önce projeyi diğer bilgisayarlarınızdan birinde oluşturun
another_computer_search = sunucu

own_project = { $name } için aynı adla ayrı bir proje oluşturulacak.
own_project_unnamed = Yeni Fonso için aynı adla ayrı bir proje oluşturulacak.
making_project = Proje oluşturuluyor…
making_both = Çalışma alanı ve proje oluşturuluyor…
project_taken = “{ $name }” adlı bir proje zaten var. Onu seçin veya başka bir ad kullanın.
workspace_taken = “{ $name }” adlı bir çalışma alanı zaten var. Onu seçin veya başka bir ad kullanın.
no_project_taken = “{ $name }” adlı bir proje zaten var. Fonsoya başka bir ad verin veya bir proje seçin.
no_project_too_long = Proje adı en fazla { $count } karakter olabilir. Fonsoya daha kısa bir ad verin veya bir proje seçin.
workspace_gone = Bu çalışma alanı artık yok. Başka birini seçin.
name_characters = Bu adda kullanılamayan karakterler var.
maybe_made = Projenin oluşturulup oluşturulmadığı henüz bilinmiyor. Yeniden deneyin; proje ikinci kez oluşturulmaz.
not_made = Kimliğiniz doğrulanamadı. Hiçbir şey oluşturulmadı.
made_not_hired = “{ $name }” projesi oluşturuldu, ancak henüz kimse işe alınmadı.
