account_not_enabled = « { -remote-builds } » n’est pas disponible pour ce compte.
    .help = Connectez-vous avec un compte qui y a accès.
account_permission_missing = « { -remote-builds } » n’a pas l’autorisation d’utiliser votre compte { -cortexkit }.
    .help = Vérifiez l’installation de « { -remote-builds } ».
account_unavailable = Le service des comptes n’a pas pu confirmer votre session pour « { -remote-builds } ».
    .help = Vérifiez la connexion au réseau. « { -remote-builds } » continuera d’essayer.
build_service_unavailable = Le service de compilation n’est pas disponible, donc votre compte n’a pas pu être vérifié. L’échec de cette vérification n’arrête pas les compilations déjà en cours.
    .help = Vérifiez la connexion au réseau. « { -remote-builds } » continuera d’essayer.
checking_sign_in = « { -remote-builds } » vérifie votre session. Cette vérification n’arrête pas les compilations déjà en cours.
clock_behind = { $computer ->
        [here] Aucune nouvelle compilation ne peut démarrer, car l’horloge de cet ordinateur retarde.
        [unnamed] Aucune nouvelle compilation ne peut démarrer, car l’horloge d’un ordinateur retarde.
       *[other] Aucune nouvelle compilation ne peut démarrer, car l’horloge de { $computer } retarde.
    }
    .help = Réglez la date et l’heure.
job_records_kept = « { -remote-builds } » a commencé un nouvel historique des compilations, car le fichier principal manquait.
    .help = { $folder ->
        [missing] Les autres fichiers sont dans un dossier à part, à l’intérieur du dossier de données de « { -remote-builds } ». Gardez-les si vous avez besoin des anciennes données.
       *[other] Les autres fichiers sont dans le dossier { $folder }, à l’intérieur du dossier de données de « { -remote-builds } ». Gardez-les si vous avez besoin des anciennes données.
    }
job_store_missing = Le fichier principal de l’historique des compilations est introuvable.
    .help = Au prochain démarrage, « { -remote-builds } » mettra les autres fichiers dans un dossier à part et commencera un nouvel historique. Les compilations précédentes n’y figureront pas.
job_store_newer = L’historique des compilations a été écrit par une version plus récente de « { -remote-builds } ». La version en cours d’utilisation ne peut pas l’ouvrir.
    .help = Mettez « { -remote-builds } » à jour.
job_store_not_created = { $computer ->
        [here] Il n’y a pas encore d’historique des compilations à vérifier sur cet ordinateur.
        [unnamed] Il n’y a pas encore d’historique des compilations à vérifier sur l’ordinateur.
       *[other] Il n’y a pas encore d’historique des compilations à vérifier sur { $computer }.
    }
job_store_unreadable = « { -remote-builds } » ne peut pas démarrer, car son historique des compilations est illisible.
    .help = Gardez les fichiers. Préparez un rapport de diagnostic et relisez-le avant de le partager.
low_disk_space = { $computer ->
        [here] Il ne reste que { $free } pour les fichiers de compilation sur cet ordinateur. Les envois volumineux risquent d’échouer.
        [unnamed] Il ne reste que { $free } pour les fichiers de compilation sur un ordinateur. Les envois volumineux risquent d’échouer.
       *[other] Il ne reste que { $free } pour les fichiers de compilation sur { $computer }. Les envois volumineux risquent d’échouer.
    }
    .help = Libérez de la place jusqu’à avoir au moins { $minimum }.
module_not_ready = « { -remote-builds } » n’est pas prêt à lancer des compilations.
    .help = Attendez un instant. Si cela continue, redémarrez « { -remote-builds } ».
sign_in_required = Vous devez vous connecter à { -cortexkit } pour lancer des compilations.
    .help = Connectez-vous pour lancer de nouvelles compilations.
sign_in_unconfirmed = « { -remote-builds } » n’a pas pu confirmer votre session.
    .help = Vérifiez la connexion au réseau et assurez-vous que votre session { -cortexkit } est ouverte.
update_required = Les serveurs de compilation n’acceptent plus cette version de « { -remote-builds } ».
    .help = Mettez « { -remote-builds } » à jour.
vault_locked = Aucune nouvelle compilation ne peut démarrer, car le coffre n’arrive pas à ouvrir la clé du compte.
    .help = { $computer ->
        [here] Regardez l’état du coffre sur cet ordinateur.
        [unnamed] Regardez l’état du coffre sur l’ordinateur.
       *[other] Regardez l’état du coffre sur { $computer }.
    }
