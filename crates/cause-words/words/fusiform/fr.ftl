cannot_read_data = « { -model-catalog } » n’a pas le droit d’ouvrir ses données, donc aucun modèle n’est disponible.
    .help = Vérifiez que votre compte utilisateur peut ouvrir et modifier ces fichiers. Redémarrez ensuite « { -model-catalog } ».
catalog_installing = « { -model-catalog } » vérifie et charge son catalogue. En attendant, aucun modèle n’est disponible.
    .help = Si cela dure plus de 15 minutes, redémarrez « { -model-catalog } ».
catalog_problem = « { -model-catalog } » a trouvé un problème dans son catalogue. La vérification se poursuit automatiquement.
    .help = Si cela continue, redémarrez « { -model-catalog } ».
catalog_rechecking = « { -model-catalog } » vérifie à nouveau son catalogue. Vos modèles restent disponibles.
    .help = Si cela dure plus de 15 minutes, redémarrez « { -model-catalog } ».
catalog_reloaded = « { -model-catalog } » a trouvé une erreur dans ses données et a rechargé le catalogue.
    .help = Vérifiez qu’il ne manque aucune de vos évaluations.
catalog_trust_problem = « { -model-catalog } » n’a pas pu vérifier si son catalogue est toujours fiable. Les essais se poursuivent automatiquement.
    .help = Si cela continue, redémarrez « { -model-catalog } ».
catalog_update_slow = La mise à jour du catalogue prend plus de temps que d’habitude. Vos modèles restent disponibles.
    .help = Si cela dure plus de 15 minutes, redémarrez « { -model-catalog } ».
catalog_update_unusable = « { -model-catalog } » n’a pas pu utiliser la dernière mise à jour du catalogue. Les essais se poursuivent automatiquement.
    .help = Si cela dure plus d’un jour, regardez s’il existe une version plus récente.
catalog_withdrawn = Ce catalogue a été retiré par sécurité, donc aucun modèle n’est disponible. Dès qu’un catalogue corrigé existera, il sera chargé automatiquement.
checking = « { -model-catalog } » cherche de nouveaux modèles et de nouveaux prix. Ceux que vous avez restent disponibles.
checks_stopped = « { -model-catalog } » ne cherche plus de nouveaux modèles ni de nouveaux prix. Ceux que vous avez restent disponibles.
    .help = Redémarrez « { -model-catalog } ».
clock_behind = { $computer ->
        [here] L’horloge de cet ordinateur retarde de { $behind }, donc les nouveaux prix risquent de s’y appliquer trop tard.
        [unnamed] L’horloge d’un ordinateur retarde de { $behind }, donc les nouveaux prix risquent de s’y appliquer trop tard.
       *[other] L’horloge de { $computer } retarde de { $behind }, donc les nouveaux prix risquent de s’y appliquer trop tard.
    }
    .help = Mettez l’horloge à l’heure.
clock_or_certificate_date = { $computer ->
        [here] « { -model-catalog } » n’arrive pas à se connecter. La date ou l’heure de cet ordinateur est peut-être fausse.
        [unnamed] « { -model-catalog } » n’arrive pas à se connecter. La date ou l’heure de l’ordinateur est peut-être fausse.
       *[other] « { -model-catalog } » n’arrive pas à se connecter. La date ou l’heure de { $computer } est peut-être fausse.
    }
    .help = Mettez l’horloge à l’heure. La connexion se fera ensuite automatiquement.
connection_not_secure = « { -model-catalog } » n’arrive pas à établir une connexion sécurisée.
    .help = Si ce réseau a une page de connexion, ouvrez-la dans votre navigateur. Sur un réseau d’entreprise, votre service informatique peut vous aider.
could_not_start = « { -model-catalog } » n’a pas pu démarrer, donc aucun modèle n’est disponible.
    .help = Redémarrez « { -model-catalog } ».
data_damaged = Les données de « { -model-catalog } » sont peut-être endommagées.
    .help = Restaurez une sauvegarde ou repartez de données vides. Le catalogue se recharge automatiquement. Seules vos évaluations, vos marques et vos corrections viennent de la sauvegarde.
data_damaged_closed = Les données de « { -model-catalog } » sont endommagées, donc aucun modèle n’est disponible.
    .help = Restaurez une sauvegarde ou repartez de données vides. Le catalogue se recharge automatiquement. Seules vos évaluations, vos marques et vos corrections viennent de la sauvegarde.
data_from_newer_version = La version de « { -model-catalog } » est plus ancienne que ses données, donc aucun modèle n’est disponible.
    .help = Installez la dernière version.
data_wont_open = « { -model-catalog } » n’arrive pas à ouvrir ses données en ce moment, donc aucun modèle n’est disponible. Les essais se poursuivent automatiquement.
    .help = Si cela continue, vérifiez qu’il reste de la place sur le disque, ou redémarrez l’ordinateur.
disk_full = Le disque est trop plein pour de nouveaux modèles et de nouveaux prix.
    .help = Libérez de la place. Un nouvel essai se fera ensuite automatiquement.
disk_full_closed = Le disque est plein. « { -model-catalog } » ne peut donc pas démarrer, et aucun modèle n’est disponible.
    .help = Libérez de la place. Le démarrage se fera automatiquement dans la minute.
file_not_saved = « { -model-catalog } » n’arrive pas à enregistrer un de ses fichiers. Les essais se poursuivent automatiquement.
    .help = Vérifiez que votre compte utilisateur peut modifier les fichiers de son dossier de données.
first_catalog_loading = « { -model-catalog } » charge son catalogue pour la première fois. Les modèles sont généralement là en moins d’une minute.
news_delayed = En ce moment, les nouveautés sur les modèles et les prix peuvent arriver un peu plus tard dans les autres parties de CortexKit.
own_entries_not_backed_up = Vos évaluations, vos marques et vos corrections ne sont peut-être pas sauvegardées en ce moment.
    .help = Vérifiez qu’il reste de la place sur le disque et que votre compte utilisateur peut modifier les fichiers de « { -model-catalog } ». Redémarrez ensuite « { -model-catalog } ».
price_history_delayed = Les modèles et les prix actuels sont là, mais l’historique des prix n’est pas encore arrivé. « { -model-catalog } » continue automatiquement d’essayer de le télécharger.
proxy_unreachable = « { -model-catalog } » n’arrive pas à passer par le proxy de ce réseau.
    .help = Vérifiez l’adresse du proxy dans les réglages. Sur un réseau d’entreprise, votre service informatique peut vous aider.
restore_needs_update = Les données de la sauvegarde viennent d’une version plus récente de « { -model-catalog } ». La version en cours d’utilisation ne peut pas les utiliser. { -cortexkit } est en train de remettre vos données précédentes en place.
    .help = Installez la dernière version, puis relancez la restauration.
restore_not_confirmed = « { -model-catalog } » a déjà repris les données de la sauvegarde, mais n’arrive pas à terminer la restauration. Les essais se poursuivent automatiquement.
    .help = Vérifiez que votre compte utilisateur peut modifier les fichiers de « { -model-catalog } ».
restore_unreadable = « { -model-catalog } » ne peut pas utiliser les données de la sauvegarde. { -cortexkit } est en train de remettre vos données précédentes en place.
server_answer_unusable = « { -model-catalog } » ne reçoit pas de réponse utilisable de son serveur. Les essais se poursuivent automatiquement.
    .help = Si ce réseau a une page de connexion, ouvrez-la dans votre navigateur. Sinon, il suffit d’attendre.
server_unreachable = « { -model-catalog } » n’arrive pas à joindre son serveur. Les essais se poursuivent automatiquement.
    .help = Vérifiez votre connexion à Internet. Si d’autres sites web fonctionnent, il suffit d’attendre.
starting = « { -model-catalog } » démarre. Les modèles seront là dans un instant.
vault_locked = Le service « { -credential-vault } » est verrouillé, donc « { -model-catalog } » ne peut pas vérifier son catalogue et ne propose aucun modèle.
    .help = { $computer ->
        [here] Ouvrez votre session sur cet ordinateur ou déverrouillez le coffre. Les modèles reviennent ensuite d’eux-mêmes.
        [unnamed] Ouvrez votre session sur l’autre ordinateur ou déverrouillez le coffre. Les modèles reviennent ensuite d’eux-mêmes.
       *[other] Ouvrez votre session sur { $computer } ou déverrouillez le coffre. Les modèles reviennent ensuite d’eux-mêmes.
    }
vault_not_answering = « { -model-catalog } » attend « { -credential-vault } ». Tant que le coffre ne répond pas, le catalogue ne propose aucun modèle.
    .help = Si cela continue, redémarrez « { -credential-vault } » ou l’ordinateur.
