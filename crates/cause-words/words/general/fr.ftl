sign_in = « { $module } » a un problème avec une session ou une clé.
vault_locked = « { $module } » ne peut pas lire vos clés enregistrées tant que vous ne les avez pas déverrouillées.
permission = Il manque une autorisation à « { $module } ».
settings = « { $module } » a un problème avec un réglage.
limit = « { $module } » a atteint une limite.
connection = « { $module } » n’arrive pas à joindre un ordinateur ou un service nécessaire.
provider = Un service externe n’a pas fait ce que « { $module } » lui demandait.
wait = « { $module } » a besoin d’un instant. Vous n’avez rien à faire.
update = « { $module } » a un problème avec une ancienne version ou une mise à jour inachevée.
disk = « { $module } » n’arrive pas à lire ou à enregistrer quelque chose. Le disque est peut-être plein.
input = « { $module } » ne peut pas utiliser ce qui a été saisi ou choisi.
not_found = « { $module } » ne trouve pas un élément. Il a peut-être été supprimé.
defect = Un problème est survenu dans « { $module } ». L’erreur vient de nous, pas de vous.
other = « { $module } » a un problème.

names_and_more = { $names } et { $count ->
        [one] { $count } autre
        [many] { $count } d’autres
       *[other] { $count } autres
    }
doubt = C’est peut-être fait malgré tout. Vérifiez avant de réessayer.
doubt_same_again = C’est peut-être fait. Vous pouvez réessayer sans risque : cela ne se fera pas deux fois.
command_title = { $computer ->
        [here] Dans un terminal sur cet ordinateur :
        [unnamed] Dans un terminal sur l’ordinateur :
       *[other] Dans un terminal sur { $computer } :
    }
link_title = Ouvrir la page
next_try = Prochain essai : { $time }.
answer_not_accepted = { $computer ->
        [here] Cet ordinateur n’a pas accepté votre réponse.
        [unnamed] L’ordinateur n’a pas accepté votre réponse.
       *[other] { $computer } n’a pas accepté votre réponse.
    }
a_fonso = un Fonso
a_fonso_first = Un Fonso
a_computer = un ordinateur
a_computer_first = Un ordinateur
a_project = un projet
a_project_first = Un projet
unnamed_device = Appareil sans nom

github_admin_left = L’application GitHub de CortexKit n’est plus connectée à { $account }, car vous n’y avez plus les droits d’administration. Une personne qui administre { $account } peut la connecter.
github_app_removed = L’application GitHub de CortexKit a été supprimée de { $account } sur GitHub. Réinstallez-la pour recevoir les notifications de ses dépôts.
github_moved = { $account } est maintenant connecté à un autre compte CortexKit.
github_disconnected = La connexion entre { $account } et l’application GitHub de CortexKit a été interrompue. Rétablissez-la pour recevoir les notifications de ses dépôts.
github_ended = L’application GitHub de CortexKit n’est plus connectée à { $account }.
