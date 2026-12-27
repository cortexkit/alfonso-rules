check_command_did = { $count } komutu kontrol etti
check_command_now = { $thing ->
    [missing] Bir komutu kontrol ediyor
   *[other] Kontrol ediyor: { $thing }
}
list_folder_did = { $count } klasörü listeledi
list_folder_now = { $thing ->
    [missing] Klasör içeriğini okuyor
   *[other] Okuyor: { $thing }
}
read_file_did = { $count } dosya okudu
read_file_now = { $thing ->
    [missing] Dosya okuyor
   *[other] Okuyor: { $thing }
}
read_issue_did = { $count } “issue” kaydı okudu
read_issue_now = { $thing ->
    [missing] “Issue” kaydı okuyor
   *[other] Okuyor: { $thing }
}
read_pull_request_did = { $count } “pull request” kaydı okudu
read_pull_request_now = { $thing ->
    [missing] “Pull request” kaydı okuyor
   *[other] Okuyor: { $thing }
}
search_did = { $count ->
    [one] Arama yaptı
   *[other] { $count } kez arama yaptı
}
search_now = { $thing ->
    [missing] Arama yapıyor
   *[other] Arıyor: { $thing }
}
stop_command_did = { $count } komutu durdurdu
stop_command_now = { $thing ->
    [missing] Bir komutu durduruyor
   *[other] Durduruyor: { $thing }
}
try_read_file_did = { $count } dosyayı okumayı denedi
try_read_file_now = { $thing ->
    [missing] Dosya okumayı deniyor
   *[other] Okumayı deniyor: { $thing }
}
try_stop_command_did = { $count } komutu durdurmayı denedi
try_stop_command_now = { $thing ->
    [missing] Bir komutu durdurmayı deniyor
   *[other] Durdurmayı deniyor: { $thing }
}
wait_command_did = { $count } komutu bekledi
wait_command_now = { $thing ->
    [missing] Bir komutu bekliyor
   *[other] Şunu bekliyor: { $thing }
}
change_automation_did = { $count } otomasyonu değiştirdi
change_automation_now = { $thing ->
    [missing] Bir otomasyonu değiştiriyor
   *[other] Değiştiriyor: { $thing }
}
check_automation_did = { $count ->
    [one] Otomasyonlara baktı
   *[other] Otomasyonlara { $count } kez baktı
}
check_automation_now = { $thing ->
    [missing] Otomasyonlara bakıyor
   *[other] Otomasyonlara bakıyor: { $thing }
}
preview_automation_did = { $count } otomasyonun ön izlemesini yaptı
preview_automation_now = { $thing ->
    [missing] Bir otomasyonun ön izlemesini yapıyor
   *[other] Ön izlemesini yapıyor: { $thing }
}
run_program_did = { $count } program çalıştırdı
run_program_now = { $thing ->
    [missing] Program çalıştırıyor
   *[other] Çalıştırıyor: { $thing }
}
read_result_did = { $count } sonuç parçası okudu
read_result_now = { $thing ->
    [missing] Program sonucunu okuyor
   *[other] Okuyor: { $thing }
}
search_code_did = { $count ->
    [one] Kodda arama yaptı
   *[other] Kodda { $count } kez arama yaptı
}
search_code_now = { $thing ->
    [missing] Kodda arama yapıyor
   *[other] Kodda arıyor: { $thing }
}
search_web_did = { $count ->
    [one] İnternette arama yaptı
   *[other] İnternette { $count } kez arama yaptı
}
search_web_now = { $thing ->
    [missing] İnternette arama yapıyor
   *[other] İnternette arıyor: { $thing }
}
