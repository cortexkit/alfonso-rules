check_command_did = { $count ->
    [one] { $count } commande vérifiée
    [many] { $count } de commandes vérifiées
   *[other] { $count } commandes vérifiées
}
check_command_now = { $thing ->
    [missing] Vérifie une commande
   *[other] Vérifie { $thing }
}
list_folder_did = { $count ->
    [one] Contenu listé pour { $count } dossier
    [many] Contenu listé pour { $count } de dossiers
   *[other] Contenu listé pour { $count } dossiers
}
list_folder_now = { $thing ->
    [missing] Liste le contenu d’un dossier
   *[other] Liste le contenu du dossier : { $thing }
}
read_file_did = { $count ->
    [one] { $count } fichier lu
    [many] { $count } de fichiers lus
   *[other] { $count } fichiers lus
}
read_file_now = { $thing ->
    [missing] Lit un fichier
   *[other] Lit { $thing }
}
read_issue_did = { $count ->
    [one] { $count } issue lue
    [many] { $count } d’issues lues
   *[other] { $count } issues lues
}
read_issue_now = { $thing ->
    [missing] Lit une issue
   *[other] Lit { $thing }
}
read_pull_request_did = { $count ->
    [one] { $count } pull request lue
    [many] { $count } de pull requests lues
   *[other] { $count } pull requests lues
}
read_pull_request_now = { $thing ->
    [missing] Lit une pull request
   *[other] Lit { $thing }
}
search_did = { $count ->
    [one] { $count } recherche
    [many] { $count } de recherches
   *[other] { $count } recherches
}
search_now = { $thing ->
    [missing] Fait une recherche
   *[other] Cherche { $thing }
}
stop_command_did = { $count ->
    [one] { $count } commande arrêtée
    [many] { $count } de commandes arrêtées
   *[other] { $count } commandes arrêtées
}
stop_command_now = { $thing ->
    [missing] Arrête une commande
   *[other] Arrête { $thing }
}
try_read_file_did = { $count ->
    [one] { $count } lecture de fichier tentée
    [many] { $count } de lectures de fichiers tentées
   *[other] { $count } lectures de fichiers tentées
}
try_read_file_now = { $thing ->
    [missing] Lit un fichier
   *[other] Lit { $thing }
}
try_stop_command_did = { $count ->
    [one] { $count } arrêt de commande tenté
    [many] { $count } d’arrêts de commandes tentés
   *[other] { $count } arrêts de commandes tentés
}
try_stop_command_now = { $thing ->
    [missing] Arrête une commande
   *[other] Arrête { $thing }
}
wait_command_did = { $count ->
    [one] { $count } commande suivie
    [many] { $count } de commandes suivies
   *[other] { $count } commandes suivies
}
wait_command_now = { $thing ->
    [missing] Suit une commande
   *[other] Suit la commande : { $thing }
}
change_automation_did = { $count ->
    [one] { $count } automatisation modifiée
    [many] { $count } d’automatisations modifiées
   *[other] { $count } automatisations modifiées
}
change_automation_now = { $thing ->
    [missing] Modifie une automatisation
   *[other] Modifie { $thing }
}
check_automation_did = { $count ->
    [1] Automatisations consultées
    [many] Automatisations consultées { $count } de fois
   *[other] Automatisations consultées { $count } fois
}
check_automation_now = { $thing ->
    [missing] Consulte les automatisations
   *[other] Consulte les automatisations : { $thing }
}
preview_automation_did = { $count ->
    [one] { $count } automatisation prévisualisée
    [many] { $count } d’automatisations prévisualisées
   *[other] { $count } automatisations prévisualisées
}
preview_automation_now = { $thing ->
    [missing] Prévisualise une automatisation
   *[other] Prévisualise { $thing }
}
run_program_did = { $count ->
    [one] { $count } programme exécuté
    [many] { $count } de programmes exécutés
   *[other] { $count } programmes exécutés
}
run_program_now = { $thing ->
    [missing] Exécute un programme
   *[other] Exécute { $thing }
}
read_result_did = { $count ->
    [one] { $count } partie de résultat lue
    [many] { $count } de parties de résultat lues
   *[other] { $count } parties de résultat lues
}
read_result_now = { $thing ->
    [missing] Lit la suite d’un résultat
   *[other] Lit { $thing }
}
search_code_did = { $count ->
    [one] { $count } recherche dans le code
    [many] { $count } de recherches dans le code
   *[other] { $count } recherches dans le code
}
search_code_now = { $thing ->
    [missing] Cherche dans le code
   *[other] Cherche dans le code : { $thing }
}
search_web_did = { $count ->
    [one] { $count } recherche sur le Web
    [many] { $count } de recherches sur le Web
   *[other] { $count } recherches sur le Web
}
search_web_now = { $thing ->
    [missing] Cherche sur le Web
   *[other] Cherche sur le Web : { $thing }
}
