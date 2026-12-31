access_add = Ajouter l’extension « { $name } » ?
access_asked_name = Elle a demandé le nom « { $name } ».
access_can = Votre accord lui permettra de :
access_give = Donner plus d’accès à l’extension « { $name } » ?
access_give_part = { $module ->
    [aft] Donner plus d’accès à « { -agent-foundational-toolkit } » ?
    [astrocyte] Donner plus d’accès à « { -spending-tracker } » ?
    [basal] Donner plus d’accès à « { -automations } » ?
    [broca] Donner plus d’accès à « { -model-runner } » ?
    [callosum] Donner plus d’accès à « { -connected-devices } » ?
    [cerebellum] Donner plus d’accès à « { -browser-and-computer-use } » ?
    [cingulate] Donner plus d’accès à « { -approvals } » ?
    [ckbus] Donner plus d’accès à « { -message-bus } » ?
    [claustrum] Donner plus d’accès à « { -credential-vault } » ?
    [colliculus] Donner plus d’accès à « { -voice-and-media } » ?
    [core] Donner plus d’accès à { -cortexkit } ?
    [engram] Donner plus d’accès à « { -backup-and-restore } » ?
    [entorhinal] Donner plus d’accès à « { -fonsos-and-projects } » ?
    [fusiform] Donner plus d’accès à « { -model-catalog } » ?
    [inspect] Donner plus d’accès à « { -process-inspector } » ?
    [insula] Donner plus d’accès à « { -usage-limits } » ?
    [magic_context] Donner plus d’accès à « { -context-and-memory-manager } » ?
    [motor] Donner plus d’accès à « { -remote-builds } » ?
    [nats_hub] Donner plus d’accès à « { -message-bus-hub } » ?
    [nats_server] Donner plus d’accès à « { -message-bus-server } » ?
    [occipital] Donner plus d’accès à « { -chat-views } » ?
   *[other_service] Donner plus d’accès à { -unnamed-service(form: "inside") } ?
    [plexus] Donner plus d’accès à « { -service-connections } » ?
    [prefrontal] Donner plus d’accès à « { -agent-coordination } » ?
    [striatum] Donner plus d’accès à « { -ai-model-routing } » ?
    [mcp] Donner plus d’accès à « { -mcp-gateway } » ?
    [synapse] Donner plus d’accès à « { -local-ai-engine } » ?
    [thalamus] Donner plus d’accès à « { -third-party-harnesses } » ?
    [wernicke] Donner plus d’accès à « { -chat-bots } » ?
}
access_give_unknown = Donner plus d’accès à « { $name } » ?
access_list_all = Voir quels secrets se trouvent dans « { $name } », sans pouvoir les lire
access_list_one = Voir que « { $name } » existe, sans pouvoir le lire
access_nothing = Elle ne demande aucun accès. Vous pourrez lui en donner plus tard.
access_read_all = Lire tous les secrets dans « { $name } »
access_read_one = Lire « { $name } »
act_allow_revoked = Autoriser jusqu’à révocation
another_computer = un autre ordinateur
asked_from = { $home ->
    [unnamed] Demande faite depuis un autre ordinateur
   *[other] Demande faite depuis { $home }
}
asker_not_yours = Ce n’est pas l’un de vos Fonsos.
check_everywhere = sur tous les ordinateurs
code_changed = Quelque chose a changé sur l’ordinateur depuis la création de cette carte. Recommencez là où vous aviez lancé l’opération.
code_decided = Cette demande a déjà reçu une réponse.
code_expired = Cette demande a expiré. Le Fonso doit demander à nouveau.
code_grant_conflict = Une autre autorisation empêche celle-ci. Regardez dans « Autorisations ».
code_home_elsewhere = Les secrets sont conservés sur un autre ordinateur.
code_invalid = L’ordinateur n’a pas accepté l’approbation. La demande a peut-être expiré ou déjà reçu une réponse.
code_key_unproven = L’ordinateur n’a pas encore confirmé la clé d’approbation de { WORDS($device, -this-device) }. Réessayez dans un instant.
code_name_used = Une autre extension porte déjà ce nom. Recommencez avec un autre nom.
code_no_keys = L’ordinateur n’a pas encore les clés de { WORDS($device, -this-device) }. Réessayez.
code_no_pairing = L’ordinateur n’a pas pu vérifier l’association de { WORDS($device, -this-device) } à l’instant. Réessayez.
code_no_programs = { $home ->
    [unnamed] L’ordinateur n’accepte pas encore les mots de passe sudo.
   *[other] { $home } n’accepte pas encore les mots de passe sudo.
}
code_not_found = L’ordinateur n’a pas ce secret, ou n’autorise pas { WORDS($device, -this-device) } à utiliser des secrets.
code_not_genuine = Seule une version publiée d’Alfonso peut approuver cela.
code_not_understood = L’ordinateur n’a pas accepté la demande. Cette version d’Alfonso ne correspond peut-être pas à celle de l’ordinateur.
code_other = L’ordinateur a refusé la demande.
code_other_keys = L’ordinateur a d’autres clés pour { WORDS($device, -this-device) }. { WORDS($device, -this-device-first) } ne peut ni enregistrer ni approuver de secrets tant qu’il n’est pas associé à nouveau.
code_remote_setup = L’ordinateur ne sait pas quel ordinateur conserve les secrets.
code_replaced = La clé enregistrée a changé ou a été retirée.
code_revoking = L’ordinateur est encore en train de révoquer d’autres autorisations. Réessayez dans un instant.
code_setup = L’ordinateur n’est pas encore configuré pour enregistrer des secrets.
code_store = L’ordinateur n’a pas pu enregistrer cela. Rien n’a changé. Réessayez.
code_sync_not_ready = { $home ->
    [unnamed] L’ordinateur ne partage pas encore de clés avec vos autres ordinateurs.
   *[other] { $home } ne partage pas encore de clés avec vos autres ordinateurs.
}
code_too_large = C’est plus volumineux que ce que l’ordinateur accepte.
covers_fonso = S’applique seulement à ce Fonso, pas à ses agents auxiliaires.
covers_what_asked = S’applique seulement à l’auteur de cette demande.
covers_worker = S’applique seulement à cet agent auxiliaire.
covers_workers = S’applique au Fonso et à tous ses agents auxiliaires.
effect_change = Modifier
effect_read = Lire
effect_send = Envoyer
expects_in_words = { $fonso ->
    [unnamed] Résultat prévu par le Fonso
   *[other] Résultat prévu par { $fonso }
}
far_text = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agent auxiliaire lancé par un Fonso pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
       *[other] Un agent auxiliaire lancé par { $fonso } pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
       *[other] { $fonso } pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    }
    [unknown_worker] Un agent auxiliaire pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } ne connaît pas pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    [program_on_home] { $home ->
        [unnamed] Un programme sur l’ordinateur pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
       *[other] Un programme sur { $home } pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    }
    [something_on_home] { $home ->
        [unnamed] Quelque chose sur l’ordinateur pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
       *[other] Quelque chose sur { $home } pourra utiliser « { $secret } » jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    }
}
far_text_many = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agent auxiliaire lancé par un Fonso pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
       *[other] Un agent auxiliaire lancé par { $fonso } pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
       *[other] { $fonso } pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    }
    [unknown_worker] Un agent auxiliaire pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } ne connaît pas pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    [program_on_home] { $home ->
        [unnamed] Un programme sur l’ordinateur pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
       *[other] Un programme sur { $home } pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    }
    [something_on_home] { $home ->
        [unnamed] Quelque chose sur l’ordinateur pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
       *[other] Quelque chose sur { $home } pourra utiliser ces secrets jusqu’à ce que vous révoquiez cette autorisation. C’est plus que ce que cette demande nécessite pour le moment. Vous pourrez la révoquer dans « Autorisations ».
    }
}
far_title = Autorisation valable jusqu’à ce que vous la révoquiez
here_away = { $home ->
    [unnamed] L’ordinateur est injoignable.
   *[other] { $home } est injoignable.
}
here_confirm = { $home ->
    [unnamed] Confirmez d’abord { WORDS($device, -this-device) } sur l’ordinateur. D’ici là, les secrets de l’ordinateur ne peuvent pas être utilisés depuis { WORDS($device, -this-device) }. Sur l’ordinateur, ouvrez « Ordinateurs » et autorisez { WORDS($device, -this-device) } à utiliser le coffre, ou exécutez la commande ci-dessous.
   *[other] Confirmez d’abord { WORDS($device, -this-device) } sur { $home }. D’ici là, les secrets qui s’y trouvent ne peuvent pas être utilisés depuis { WORDS($device, -this-device) }. Sur { $home }, ouvrez « Ordinateurs » et autorisez { WORDS($device, -this-device) } à utiliser le coffre, ou exécutez la commande ci-dessous.
}
here_elsewhere = Cela concerne un ordinateur auquel { WORDS($device, -this-device) } n’est pas associé. Répondez sur un ordinateur.
here_no_finger = Pour approuver cela, enregistrez votre empreinte ou votre visage dans { WORDS($device, -device-settings) }. Sur { WORDS($device, -this-device) }, { WORDS($device, -screen-lock-the) } seul ne suffit pas.
here_no_lock = Pour approuver cela, définissez { WORDS($device, -screen-lock) } sur { WORDS($device, -this-device) }.
here_no_phones = { $home ->
    [unnamed] L’accès depuis un téléphone est désactivé pour le coffre sur l’ordinateur.
   *[other] L’accès depuis un téléphone est désactivé pour le coffre sur { $home }.
}
here_no_sensor = { WORDS($device, -this-device-first) } ne peut pas approuver cela. Il faut une empreinte ou votre visage pour confirmer que c’est vous, et cet appareil n’a de capteur ni pour les empreintes ni pour le visage. Approuvez sur un autre appareil.
here_not_accepted = { $home ->
    [unnamed] { WORDS($device, -this-device-first) } n’est pas encore configuré pour approuver sur l’ordinateur. Vous pouvez quand même refuser.
   *[other] { WORDS($device, -this-device-first) } n’est pas encore configuré pour approuver sur { $home }. Vous pouvez quand même refuser.
}
here_preparing = { $home ->
    [unnamed] Configuration des approbations depuis { WORDS($device, -this-device) } pour l’ordinateur…
   *[other] Configuration des approbations depuis { WORDS($device, -this-device) } pour { $home }…
}
here_refused = { WORDS($device, -this-device-first) } ne peut pas approuver pour ce coffre. Utilisez un ordinateur.
holder_automation = L’automatisation « { $flow } », version { $version }
holder_computer = Chaque ordinateur
holder_package = Le paquet « { $package } »
holder_project = Tout le monde dans « { $project } »
holder_fonso = { $workers ->
    [with_workers] { $fonso ->
        [unnamed] Un Fonso que { WORDS($device, -this-device) } ne connaît pas, avec tous ses agents auxiliaires
       *[other] { $fonso } et tous ses agents auxiliaires
    }
    [only] { $fonso ->
        [unnamed] Seulement un Fonso que { WORDS($device, -this-device) } ne connaît pas, sans ses agents auxiliaires
       *[other] { $fonso } seulement
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso que { WORDS($device, -this-device) } ne connaît pas
       *[other] { $fonso }
    }
}
how_long = Durée
install_runs_elsewhere = S’exécute sur un autre ordinateur
install_runs_on = { $home ->
    [unnamed] S’exécute sur l’ordinateur
   *[other] S’exécute sur { $home }
}
install_says_itself = Ce que l’automatisation dit d’elle-même
install_text = Votre accord installe cette version de l’automatisation et lui donne accès à tout ce qui figure dans la liste. Cet accès prend fin si l’automatisation est désinstallée ou si sa version change.
install_title = Installer l’automatisation « { $flow } » ?
install_version = Version { $version }
key_basic = Connexion avec ce jeton sous le compte « { $name } »
key_bearer = La clé se place dans l’en-tête Authorization, comme jeton Bearer
key_header = La clé se place dans l’en-tête « { $name } »
key_json = La clé se place dans le corps JSON, au chemin « { $name } »
key_place_unknown = La clé se place à un endroit que cette application ne connaît pas.
key_query = La clé se place dans le paramètre d’URL « { $name } »
lasts_day = Pendant un jour
lasts_hour = Pendant une heure
lasts_hour_from_now = Pendant une heure après votre autorisation
lasts_installed = Tant que cette version est installée
lasts_once = Une fois
lasts_revoked = Jusqu’à ce que vous la révoquiez
lasts_until = Expiration : { $time }
login_never_seen = Le Fonso ne voit jamais le mot de passe. L’ordinateur le saisit dans le formulaire de connexion.
login_pressed = Le Fonso ne voit jamais le mot de passe. L’ordinateur le saisit dans le formulaire de connexion et appuie sur le bouton de connexion.
login_presses = L’ordinateur appuie aussi sur le bouton de connexion
neither_never_seen = Le Fonso ne voit jamais ces secrets.
no_contradicts = Cette demande contient des informations contradictoires. Elle ne peut donc pas être autorisée. Refusez-la.
no_fonso = Cette demande n’indique pas quel Fonso l’a faite. Elle ne peut donc pas être autorisée.
no_hidden_value = Une valeur de cette demande est masquée, et { WORDS($device, -this-device) } ne peut pas savoir si elle change. La demande ne peut donc pas être autorisée ici.
no_more_than_shown = Cette version d’Alfonso ne peut pas afficher la demande en entier. Elle ne peut donc pas être autorisée ici.
no_needs_more = Votre approbation ne suffit pas pour cette demande : il faut autre chose, que cette version d’Alfonso ne peut pas vous demander.
no_newer = Cette demande nécessite une version plus récente d’Alfonso. Mettez l’application à jour, ou répondez sur un autre appareil.
no_other_computer = Cette automatisation est prévue pour un autre ordinateur. Elle ne peut donc pas être autorisée ici.
no_other_vault = Cette demande concerne le coffre d’un autre ordinateur. Vous pouvez donc seulement la refuser.
no_request_over = Cette demande a expiré. Le Fonso doit demander à nouveau.
no_too_many = { $count ->
    [one] Cette demande nécessite { $count } signature. Répondez sur un ordinateur.
   *[other] Cette demande nécessite { $count } signatures. Répondez sur un ordinateur.
}
no_unreadable = Cette demande est illisible ici. Elle ne peut donc pas être autorisée.
no_words_unreadable = Impossible de lire ce que cette automatisation dit d’elle-même. Elle ne peut donc pas être autorisée ici.
nothing_allowed = Rien n’a été autorisé. { $reason }
on_no_length = Les demandes sélectionnées n’ont pas de durée en commun. Désélectionnez-en une pour pouvoir autoriser les autres.
on_none = Sélectionnez au moins une demande avant de pouvoir l’autoriser.
on_not_usable = Cette demande a changé. Ouvrez-la à nouveau.
only_methods = Seulement les requêtes { $methods }
open_settings = Ouvrir les réglages
perm_sheet_on = Sur { $computers }
permission_install = Installer cette automatisation ?
permission_install_use = Installer l’automatisation et autoriser cet accès ?
permission_keep = Garder cette autorisation déjà accordée ?
permission_many = { $count ->
    [1] Accorder cette autorisation ?
   *[other] Accorder ces { $count } autorisations ?
}
permission_many_install = { $count ->
    [one] Installer l’automatisation et accorder { $count } autorisation ?
   *[other] Installer l’automatisation et accorder { $count } autorisations ?
}
permission_many_keep = { $count ->
    [1] Garder cette autorisation déjà accordée ?
   *[other] Garder ces { $count } autorisations déjà accordées ?
}
permission_replaces = { $count ->
    [1] Remplace une autorisation précédente
    [one] Remplace { $count } autorisation précédente
    [many] Remplace { $count } d’autorisations précédentes
   *[other] Remplace { $count } autorisations précédentes
}
permission_use = Autoriser cet accès ?
reach_only = { $home ->
    [unnamed] Seulement sur l’ordinateur
   *[other] Seulement sur { $home }
}
resource_account = Compte
resource_email = E-mail
resource_folder = Dossier
resource_host = Hôte
resource_mail_domain = Domaine de messagerie
resource_repository = Dépôt
resource_target = Cible
resource_website = Site web
secret_never_seen = Le Fonso ne voit jamais le secret. L’ordinateur l’ajoute aux requêtes du Fonso.
secret_sent_only = Envoi uniquement à
secret_signs_in = Connexion à
secret_sudo_on = { $home ->
    [unnamed] Utilisé par sudo sur l’ordinateur
   *[other] Utilisé par sudo sur { $home }
}
secrets_never_seen = Le Fonso ne voit jamais les secrets. L’ordinateur les ajoute aux requêtes du Fonso.
settings_change = { $count ->
    [0] Modification de réglages de CortexKit
    [1] Modification d’un réglage de CortexKit
    [many] Modification de { $count } de réglages de CortexKit
   *[other] Modification de { $count } réglages de CortexKit
}

settings_changed_in_files = { $count ->
    [0] Modification de réglages dans les fichiers de CortexKit
    [1] Un réglage a été modifié dans les fichiers de CortexKit
    [many] { $count } de réglages ont été modifiés dans les fichiers de CortexKit
   *[other] { $count } réglages ont été modifiés dans les fichiers de CortexKit
}
settings_not_yet = { $count ->
    [0] La modification ne s’applique pas tant que vous ne l’avez pas approuvée.
    [1] Il ne s’applique pas tant que vous ne l’avez pas approuvé.
   *[other] Ils ne s’appliquent pas tant que vous ne les avez pas approuvés.
}
settings_on = { $home ->
    [unnamed] Réglages sur l’ordinateur
   *[other] Réglages sur { $home }
}
sign_settings_title = Approuver ce changement de réglages
signed_cannot = Impossible d’approuver cela sur { WORDS($device, -this-device) }.
signed_changed = La demande a changé. Rien n’a été envoyé.
signed_check_clock = Vérifiez la date et l’heure sur { WORDS($device, -this-device) }.
signed_delivery_over = Le délai d’envoi est dépassé.
signed_not_verified = L’approbation n’a pas pu être vérifiée. Rien n’a été modifié.
signed_permission_over = Cette autorisation a expiré.
signed_tap_not_set_up = { $home ->
    [unnamed] Impossible de configurer cela sur l’ordinateur. Réessayez.
   *[other] Impossible de configurer cela sur { $home }. Réessayez.
}
signed_vault_away = Le coffre n’a pas pu être joint à temps. Rien n’a été autorisé.
signed_vault_not_all = Le coffre n’a pas accordé toutes les autorisations nécessaires. L’automatisation n’a donc pas été installée.
signed_vault_refused = Le coffre n’a pas autorisé cela. Rien n’a changé.
signed_wrong = La signature n’a pas fonctionné. Rien n’a été envoyé.
subject_ability = Capacité
subject_bot = Bot
subject_connection = Connexion
subject_credential = Clé enregistrée
subject_package = Paquet
subject_secret = Secret
thing_left_out = Pas incluse. L’ordinateur n’autorisera pas cette demande.
thing_over = Le délai pour cette demande est dépassé.
undo_no = { $fonso ->
    [unnamed] Selon le Fonso, cette action est irréversible
   *[other] Selon { $fonso }, cette action est irréversible
}
undo_unknown = { $fonso ->
    [unnamed] Le Fonso ne sait pas s’il sera possible de revenir en arrière
   *[other] { $fonso } ne sait pas s’il sera possible de revenir en arrière
}
undo_yes = { $fonso ->
    [unnamed] Selon le Fonso, il sera possible de revenir en arrière
   *[other] Selon { $fonso }, il sera possible de revenir en arrière
}
unnamed_thing = Cet élément n’a pas de nom que { WORDS($device, -this-device) } puisse vérifier.
wants_login = Se connecter à { $site } avec l’identifiant enregistré « { $login } » ?
wants_login_quoted_site = Se connecter à « { $site } » avec l’identifiant enregistré « { $login } » ?
wants_login_several = Se connecter avec l’identifiant enregistré « { $login } » ?
wants_secret = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agent auxiliaire lancé par un Fonso veut utiliser un secret
       *[other] Un agent auxiliaire lancé par { $fonso } veut utiliser un secret
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso veut utiliser un secret
       *[other] { $fonso } veut utiliser un secret
    }
    [unknown_worker] Un agent auxiliaire veut utiliser un secret
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } ne connaît pas veut utiliser un secret
    [program_on_home] { $home ->
        [unnamed] Un programme sur l’ordinateur veut utiliser un secret
       *[other] Un programme sur { $home } veut utiliser un secret
    }
    [something_on_home] { $home ->
        [unnamed] Quelque chose sur l’ordinateur veut utiliser un secret
       *[other] Quelque chose sur { $home } veut utiliser un secret
    }
}
wants_secrets = { $asker ->
    [worker] { $fonso ->
        [unnamed] { $count ->
            [one] Un agent auxiliaire lancé par un Fonso veut utiliser { $count } secret
           *[other] Un agent auxiliaire lancé par un Fonso veut utiliser { $count } secrets
        }
       *[other] { $count ->
            [one] Un agent auxiliaire lancé par { $fonso } veut utiliser { $count } secret
           *[other] Un agent auxiliaire lancé par { $fonso } veut utiliser { $count } secrets
        }
    }
   *[other] { $fonso ->
        [unnamed] { $count ->
            [one] Un Fonso veut utiliser { $count } secret
           *[other] Un Fonso veut utiliser { $count } secrets
        }
       *[other] { $count ->
            [one] { $fonso } veut utiliser { $count } secret
           *[other] { $fonso } veut utiliser { $count } secrets
        }
    }
    [unknown_worker] { $count ->
        [one] Un agent auxiliaire veut utiliser { $count } secret
       *[other] Un agent auxiliaire veut utiliser { $count } secrets
    }
    [unknown_fonso] { $count ->
        [one] Un Fonso que { WORDS($device, -this-device) } ne connaît pas veut utiliser { $count } secret
       *[other] Un Fonso que { WORDS($device, -this-device) } ne connaît pas veut utiliser { $count } secrets
    }
    [program_on_home] { $home ->
        [unnamed] { $count ->
            [one] Un programme sur l’ordinateur veut utiliser { $count } secret
           *[other] Un programme sur l’ordinateur veut utiliser { $count } secrets
        }
       *[other] { $count ->
            [one] Un programme sur { $home } veut utiliser { $count } secret
           *[other] Un programme sur { $home } veut utiliser { $count } secrets
        }
    }
    [something_on_home] { $home ->
        [unnamed] { $count ->
            [one] Quelque chose sur l’ordinateur veut utiliser { $count } secret
           *[other] Quelque chose sur l’ordinateur veut utiliser { $count } secrets
        }
       *[other] { $count ->
            [one] Quelque chose sur { $home } veut utiliser { $count } secret
           *[other] Quelque chose sur { $home } veut utiliser { $count } secrets
        }
    }
}
wants_ssh = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agent auxiliaire lancé par un Fonso veut se connecter à « { $host } »
       *[other] Un agent auxiliaire lancé par { $fonso } veut se connecter à « { $host } »
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso veut se connecter à « { $host } »
       *[other] { $fonso } veut se connecter à « { $host } »
    }
    [unknown_worker] Un agent auxiliaire veut se connecter à « { $host } »
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } ne connaît pas veut se connecter à « { $host } »
    [program_on_home] { $home ->
        [unnamed] Un programme sur l’ordinateur veut se connecter à « { $host } »
       *[other] Un programme sur { $home } veut se connecter à « { $host } »
    }
    [something_on_home] { $home ->
        [unnamed] Quelque chose sur l’ordinateur veut se connecter à « { $host } »
       *[other] Quelque chose sur { $home } veut se connecter à « { $host } »
    }
}
wants_program = { $home ->
    [unnamed] L’ordinateur concerné par cette demande n’est pas connu ici
   *[other] { $asker ->
        [worker] { $fonso ->
            [unnamed] Un agent auxiliaire lancé par un Fonso veut exécuter { $program } sur { $home }
           *[other] Un agent auxiliaire lancé par { $fonso } veut exécuter { $program } sur { $home }
        }
        [unknown_worker] Un agent auxiliaire veut exécuter { $program } sur { $home }
        [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } ne connaît pas veut exécuter { $program } sur { $home }
        [program_on_home] Un programme sur { $home } veut exécuter { $program }
       *[other] { $fonso ->
            [unnamed] Un Fonso veut exécuter { $program } sur { $home }
           *[other] { $fonso } veut exécuter { $program } sur { $home }
        }
    }
}
program_gets_password = { $program } reçoit le mot de passe nommé « { $password } ». CortexKit ne peut pas vérifier ce que { $program } en fait.
program_path = Programme
program_file = Fichier réel du programme
program_arguments = Arguments
program_no_arguments = Arguments : aucun
program_computer = Ordinateur
wants_sudo = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agent auxiliaire lancé par un Fonso veut exécuter une commande en tant qu’administrateur
       *[other] Un agent auxiliaire lancé par { $fonso } veut exécuter une commande en tant qu’administrateur
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso veut exécuter une commande en tant qu’administrateur
       *[other] { $fonso } veut exécuter une commande en tant qu’administrateur
    }
    [unknown_worker] Un agent auxiliaire veut exécuter une commande en tant qu’administrateur
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } ne connaît pas veut exécuter une commande en tant qu’administrateur
    [program_on_home] { $home ->
        [unnamed] Un programme sur l’ordinateur veut exécuter une commande en tant qu’administrateur
       *[other] Un programme sur { $home } veut exécuter une commande en tant qu’administrateur
    }
    [something_on_home] { $home ->
        [unnamed] Quelque chose sur l’ordinateur veut exécuter une commande en tant qu’administrateur
       *[other] Quelque chose sur { $home } veut exécuter une commande en tant qu’administrateur
    }
}
wants_sudo_as = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agent auxiliaire lancé par un Fonso veut exécuter une commande sous le compte « { $user } »
       *[other] Un agent auxiliaire lancé par { $fonso } veut exécuter une commande sous le compte « { $user } »
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso veut exécuter une commande sous le compte « { $user } »
       *[other] { $fonso } veut exécuter une commande sous le compte « { $user } »
    }
    [unknown_worker] Un agent auxiliaire veut exécuter une commande sous le compte « { $user } »
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } ne connaît pas veut exécuter une commande sous le compte « { $user } »
    [program_on_home] { $home ->
        [unnamed] Un programme sur l’ordinateur veut exécuter une commande sous le compte « { $user } »
       *[other] Un programme sur { $home } veut exécuter une commande sous le compte « { $user } »
    }
    [something_on_home] { $home ->
        [unnamed] Quelque chose sur l’ordinateur veut exécuter une commande sous le compte « { $user } »
       *[other] Quelque chose sur { $home } veut exécuter une commande sous le compte « { $user } »
    }
}
confirm_action = { $action ->
    [use_new] { $check_by ->
        [icon] Utiliser les nouveaux réglages
        [then_verify] Utiliser les nouveaux réglages, puis confirmer que c’est vous
       *[other] Utiliser les nouveaux réglages (avec { WORDS($check_by, -check-method) })
    }
    [approve] { $check_by ->
        [icon] Approuver
        [then_verify] Approuver, puis confirmer que c’est vous
       *[other] Approuver avec { WORDS($check_by, -check-method) }
    }
    [allow_some] { $check_by ->
        [icon] Autoriser { NUMBER($selected) } sur { NUMBER($total) }
        [then_verify] Autoriser { NUMBER($selected) } sur { NUMBER($total) }, puis confirmer que c’est vous
       *[other] Autoriser { $selected } sur { $total } avec { WORDS($check_by, -check-method) }
    }
    [allow_both] { $check_by ->
        [icon] Autoriser les deux
        [then_verify] Autoriser les deux, puis confirmer que c’est vous
       *[other] Autoriser les deux avec { WORDS($check_by, -check-method) }
    }
    [allow_all] { $check_by ->
        [icon] { $total ->
            [1] Autoriser la demande
           *[other] Autoriser les { $total } demandes
        }
        [then_verify] { $total ->
            [1] Autoriser la demande, puis confirmer que c’est vous
           *[other] Autoriser les { $total } demandes, puis confirmer que c’est vous
        }
       *[other] { $total ->
            [1] Autoriser la demande avec { WORDS($check_by, -check-method) }
           *[other] Autoriser les { $total } demandes avec { WORDS($check_by, -check-method) }
        }
    }
    [allow_once] { $check_by ->
        [icon] Autoriser une fois
        [then_verify] Autoriser une fois, puis confirmer que c’est vous
       *[other] Autoriser une fois avec { WORDS($check_by, -check-method) }
    }
   *[allow] { $check_by ->
        [icon] Autoriser
        [then_verify] Autoriser, puis confirmer que c’est vous
       *[other] Autoriser avec { WORDS($check_by, -check-method) }
    }
}
requester_label = { $asker ->
    [worker] { $fonso ->
        [unnamed] Un agent auxiliaire lancé par un Fonso
       *[other] Un agent auxiliaire lancé par { $fonso }
    }
   *[other] { $fonso ->
        [unnamed] Un Fonso
       *[other] { $fonso }
    }
    [unknown_worker] Un agent auxiliaire
    [unknown_fonso] Un Fonso que { WORDS($device, -this-device) } ne connaît pas
    [program_on_home] { $home ->
        [unnamed] Un programme sur l’ordinateur
       *[other] Un programme sur { $home }
    }
    [something_on_home] { $home ->
        [unnamed] Quelque chose sur l’ordinateur
       *[other] Quelque chose sur { $home }
    }
}
