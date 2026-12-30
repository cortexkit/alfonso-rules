stop_title = Envoi impossible

stop_not_reached = Non reçu par { $recipient }

stop_not_reached_sender_unknown = Non reçu dans la discussion

stop_not_reached_room = { $room ->
     [missing] Non reçu dans le salon
    *[other] Non reçu dans le salon { $room }
}

stop_maybe = Réception non confirmée

stop_maybe_text = { $computer ->
     [here] Cet ordinateur a peut-être déjà reçu ce message. Il disparaîtra d’ici quand l’ordinateur confirmera sa réception.
     [unnamed] L’autre ordinateur a peut-être déjà reçu ce message. Il disparaîtra d’ici quand l’ordinateur confirmera sa réception.
    *[other] { $computer } a peut-être déjà reçu ce message. Il disparaîtra d’ici quand l’ordinateur confirmera sa réception.
}

stop_busy_account = Le compte du Fonso était occupé par d’autres réponses.

stop_no_account_now = Aucun compte n’a pu traiter ce message.

stop_busy = { $computer ->
     [here] Un service sur cet ordinateur démarrait ou était occupé.
     [unnamed] Un service sur l’autre ordinateur démarrait ou était occupé.
    *[other] Un service sur { $computer } démarrait ou était occupé.
}

stop_models_unchecked = { $computer ->
     [here] Cet ordinateur n’a pas pu vérifier la liste des modèles d’IA.
     [unnamed] L’autre ordinateur n’a pas pu vérifier la liste des modèles d’IA.
    *[other] { $computer } n’a pas pu vérifier la liste des modèles d’IA.
}

stop_models_changed = La liste des modèles d’IA a changé avant l’envoi de ce message.

stop_until = { $reason } Vous pourrez renvoyer le message après { $time }.

stop_taken_back = Envoi annulé

stop_taken_back_text = { $recipient } ne recevra pas ce message. Le texte et les fichiers sont toujours ici.

stop_too_long = { WORDS($device, -this-device-first) } a essayé en vain d’envoyer ce message pendant une semaine, puis a arrêté. Vous pouvez le renvoyer.

stop_moved = { $recipient } a changé d’ordinateur, et { WORDS($device, -this-device) } ne peut pas joindre le nouveau.

stop_not_there = { $computer ->
     [here] { $recipient } n’est plus sur cet ordinateur.
     [unnamed] { $recipient } n’est plus sur l’autre ordinateur.
    *[other] { $recipient } n’est plus sur { $computer }.
}

stop_not_paired = L’ordinateur n’est plus associé

stop_not_paired_text = Ce message était destiné à un ordinateur qui n’est plus associé à { WORDS($device, -this-device) }. Modifiez-le pour le renvoyer, ou supprimez-le.

stop_not_running = { $recipient } est désormais à l’arrêt.

stop_paused = { $recipient } est en pause.

stop_spending_placement_changed = La vérification des dépenses portait sur une autre clé ou un autre coût. Renvoyez le message pour vérifier le coût actuel.

stop_spend_check_unavailable = Vos dépenses n’ont pas pu être vérifiées. Ce message n’a donc pas été envoyé.

stop_no_program = { $program ->
     [missing] { $computer ->
             [here] Le programme de cette discussion n’est pas installé sur cet ordinateur. Installez-le, puis renvoyez le message.
             [unnamed] Le programme de cette discussion n’est pas installé sur l’autre ordinateur. Installez-le, puis renvoyez le message.
            *[other] Le programme de cette discussion n’est pas installé sur { $computer }. Installez-le, puis renvoyez le message.
        }
    *[other] { $computer ->
             [here] { $program } n’est pas installé sur cet ordinateur. Installez-le, puis renvoyez le message.
             [unnamed] { $program } n’est pas installé sur l’autre ordinateur. Installez-le, puis renvoyez le message.
            *[other] { $program } n’est pas installé sur { $computer }. Installez-le, puis renvoyez le message.
        }
}

stop_program_switched_off = { $program ->
     [missing] { $computer ->
             [here] Le programme de cette discussion est désactivé sur cet ordinateur. Activez-le, puis renvoyez le message.
             [unnamed] Le programme de cette discussion est désactivé sur l’autre ordinateur. Activez-le, puis renvoyez le message.
            *[other] Le programme de cette discussion est désactivé sur { $computer }. Activez-le, puis renvoyez le message.
        }
    *[other] { $computer ->
             [here] { $program } est désactivé sur cet ordinateur. Activez-le, puis renvoyez le message.
             [unnamed] { $program } est désactivé sur l’autre ordinateur. Activez-le, puis renvoyez le message.
            *[other] { $program } est désactivé sur { $computer }. Activez-le, puis renvoyez le message.
        }
}

stop_program_broken = { $program ->
     [missing] { $computer ->
             [here] Le programme de cette discussion ne fonctionne pas sur cet ordinateur. Réparez-le, puis renvoyez le message.
             [unnamed] Le programme de cette discussion ne fonctionne pas sur l’autre ordinateur. Réparez-le, puis renvoyez le message.
            *[other] Le programme de cette discussion ne fonctionne pas sur { $computer }. Réparez-le, puis renvoyez le message.
        }
    *[other] { $computer ->
             [here] { $program } ne fonctionne pas sur cet ordinateur. Réparez-le, puis renvoyez le message.
             [unnamed] { $program } ne fonctionne pas sur l’autre ordinateur. Réparez-le, puis renvoyez le message.
            *[other] { $program } ne fonctionne pas sur { $computer }. Réparez-le, puis renvoyez le message.
        }
}

stop_no_folder = { $path ->
     [missing] Le dossier de cette discussion n’est plus là. Remettez-le en place, puis renvoyez le message.
    *[other] Cette discussion utilise le dossier { $path }, qui n’est plus là. Remettez-le en place, puis renvoyez le message.
}

stop_vault = { $computer ->
     [here] Le « { -credential-vault } » sur cet ordinateur n’a pas pu être joint à temps.
     [unnamed] Le « { -credential-vault } » sur l’autre ordinateur n’a pas pu être joint à temps.
    *[other] Le « { -credential-vault } » sur { $computer } n’a pas pu être joint à temps.
}

stop_restarted = { $recipient } redémarrait et n’était pas disponible à temps.

stop_host_file = Le programme du Fonso ne peut pas lire un fichier de ce message.

stop_host_setup = Le programme du Fonso n’est pas configuré correctement.

stop_host_version = La version du programme du Fonso n’est pas prise en charge.

stop_host_policy = Une règle du programme du Fonso n’autorise pas ce message.

stop_host_other = Le programme utilisé par { $recipient } a refusé le message.

stop_archived = { $recipient } se trouve dans les archives.

stop_released = Cette discussion prend fin. Elle n’accepte plus de nouveaux messages.

stop_released_at = Cette discussion se termine et n’accepte plus de nouveaux messages. Suppression : { $time }.

stop_not_allowed = { $computer ->
     [here] Cet ordinateur n’autorise pas Alfonso à envoyer des messages à ce Fonso.
     [unnamed] L’autre ordinateur n’autorise pas { WORDS($device, -this-device) } à envoyer des messages à ce Fonso.
    *[other] { $computer } n’autorise pas { WORDS($device, -this-device) } à envoyer des messages à ce Fonso.
}

stop_not_allowed_room = Vous n’avez pas l’autorisation de faire cela ici.

stop_runner = Le programme qui exécute ce Fonso a refusé le message.

stop_invalid = { $computer ->
     [here] Cet ordinateur n’a pas pu accepter le texte ou les pièces jointes de ce message.
     [unnamed] L’autre ordinateur n’a pas pu accepter le texte ou les pièces jointes de ce message.
    *[other] { $computer } n’a pas pu accepter le texte ou les pièces jointes de ce message.
}

stop_too_large = Message trop volumineux

stop_too_large_text = Ce message est trop volumineux pour être envoyé. Raccourcissez-le ou retirez une pièce jointe.

message_too_long = { $computer ->
     [here] Trop long : { $size }. Cet ordinateur accepte au maximum { $most }. Placez le texte dans un fichier et joignez-le.
     [unnamed] Trop long : { $size }. L’autre ordinateur accepte au maximum { $most }. Placez le texte dans un fichier et joignez-le.
    *[other] Trop long : { $size }. { $computer } accepte au maximum { $most }. Placez le texte dans un fichier et joignez-le.
}

stop_conflict = { $computer ->
     [here] Cet ordinateur a refusé ce message : il l’a déjà, avec un autre texte ou d’autres pièces jointes. Modifiez-le pour l’envoyer comme nouveau message.
     [unnamed] L’autre ordinateur a refusé ce message : il l’a déjà, avec un autre texte ou d’autres pièces jointes. Modifiez-le pour l’envoyer comme nouveau message.
    *[other] { $computer } a refusé ce message : il l’a déjà, avec un autre texte ou d’autres pièces jointes. Modifiez-le pour l’envoyer comme nouveau message.
}

stop_files = Pièce jointe refusée

stop_files_text = { $computer ->
     [here] Cet ordinateur a refusé une pièce jointe.
     [unnamed] L’autre ordinateur a refusé une pièce jointe.
    *[other] { $computer } a refusé une pièce jointe.
}

stop_file_too_large = Fichier trop volumineux

stop_file_too_large_text = Une pièce jointe est trop volumineuse.

stop_file_too_large_limit = { $computer ->
     [here] Cet ordinateur accepte des fichiers de { $size } au maximum.
     [unnamed] L’autre ordinateur accepte des fichiers de { $size } au maximum.
    *[other] { $computer } accepte des fichiers de { $size } au maximum.
}

stop_file_no_space = { $computer ->
     [here] Cet ordinateur n’a pas assez d’espace pour le fichier.
     [unnamed] L’autre ordinateur n’a pas assez d’espace pour le fichier.
    *[other] { $computer } n’a pas assez d’espace pour le fichier.
}

stop_file_not_taken = Le modèle ne peut pas lire ce type de fichier et la discussion n’a pas de dossier de projet où le placer.

stop_file_damaged = Le fichier est arrivé endommagé plusieurs fois. Ajoutez-le à nouveau avant l’envoi.

stop_file_lost = { $computer ->
     [here] Cet ordinateur n’avait plus le fichier à l’arrivée du message. Renvoyez le message.
     [unnamed] L’autre ordinateur n’avait plus le fichier à l’arrivée du message. Renvoyez le message.
    *[other] { $computer } n’avait plus le fichier à l’arrivée du message. Renvoyez le message.
}

stop_file_not_permitted = { $computer ->
     [here] Cet ordinateur n’est pas autorisé à enregistrer des fichiers dans le dossier du projet. Autorisez-le d’abord pour ce projet.
     [unnamed] L’autre ordinateur n’est pas autorisé à enregistrer des fichiers dans le dossier du projet. Autorisez-le d’abord pour ce projet.
    *[other] { $computer } n’est pas autorisé à enregistrer des fichiers dans le dossier du projet. Autorisez-le d’abord pour ce projet.
}

stop_file_folder_changed = Le projet a maintenant un autre dossier. Ajoutez à nouveau le fichier avant l’envoi.

stop_file_folder_unsafe = { $computer ->
     [here] Cet ordinateur n’enregistre pas de fichiers dans le dossier du projet, car ce dossier n’est pas sûr.
     [unnamed] L’autre ordinateur n’enregistre pas de fichiers dans le dossier du projet, car ce dossier n’est pas sûr.
    *[other] { $computer } n’enregistre pas de fichiers dans le dossier du projet, car ce dossier n’est pas sûr.
}

stop_file_gone = Pièce jointe perdue

stop_file_gone_text = Le fichier n’est plus sur { WORDS($device, -this-device) }. Ajoutez-le à nouveau avant l’envoi.

stop_too_many_files = Trop de fichiers

stop_too_many_files_text = Ce message contient trop de photos ou de fichiers pour ce modèle. Retirez-en une partie, puis renvoyez le message.

stop_files_too_large = Fichiers trop volumineux

stop_files_too_large_text = Ensemble, les fichiers sont trop volumineux. Retirez-en une partie, puis renvoyez le message.

stop_files_too_large_limit = La taille totale des fichiers ne doit pas dépasser { $size }. Retirez-en une partie, puis renvoyez le message.

stop_room_closed = { $room ->
     [missing] Le salon a fermé.
    *[other] Le salon { $room } a fermé.
}

stop_not_in_room = { $room ->
     [missing] Vous ne faites plus partie de ce salon.
    *[other] Vous ne faites plus partie du salon { $room }.
}

stop_unknown = { $computer ->
     [here] Cet ordinateur a refusé ce message.
     [unnamed] L’autre ordinateur a refusé ce message.
    *[other] { $computer } a refusé ce message.
}

stop_model_gone = { $model ->
     [missing] Le modèle de ce Fonso n’est plus disponible. Choisissez un autre modèle, puis renvoyez le message.
    *[other] { $computer ->
             [here] { $model } n’est plus disponible sur cet ordinateur. Choisissez un autre modèle, puis renvoyez le message.
             [unnamed] { $model } n’est plus disponible sur l’autre ordinateur. Choisissez un autre modèle, puis renvoyez le message.
            *[other] { $model } n’est plus disponible sur { $computer }. Choisissez un autre modèle, puis renvoyez le message.
        }
}

stop_model_no_sign_in = { $provider ->
     [missing] { $computer ->
             [here] Il n’y a plus ni clé ni session pour le modèle de ce Fonso. Ajoutez-en une sur cet ordinateur ou choisissez un autre modèle, puis renvoyez le message.
             [unnamed] Il n’y a plus ni clé ni session pour le modèle de ce Fonso. Ajoutez-en une sur l’autre ordinateur ou choisissez un autre modèle, puis renvoyez le message.
            *[other] Il n’y a plus ni clé ni session pour le modèle de ce Fonso. Ajoutez-en une sur { $computer } ou choisissez un autre modèle, puis renvoyez le message.
        }
    *[other] { $computer ->
             [here] Il n’y a plus ni clé ni session pour { $provider } sur cet ordinateur. Ajoutez-y une clé ou une session, ou choisissez un autre modèle, puis renvoyez le message.
             [unnamed] Il n’y a plus ni clé ni session pour { $provider } sur l’autre ordinateur. Ajoutez-y une clé ou une session, ou choisissez un autre modèle, puis renvoyez le message.
            *[other] Il n’y a plus ni clé ni session pour { $provider } sur { $computer }. Ajoutez-y une clé ou une session, ou choisissez un autre modèle, puis renvoyez le message.
        }
}
