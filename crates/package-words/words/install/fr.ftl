pkg_a_file = Un fichier

pkg_a_permission = Une autorisation

pkg_access_erases = Cette automatisation effacera ses données enregistrées à sa première exécution après la mise à jour.

pkg_access_no_more = Aucun accès supplémentaire.

pkg_access_unchecked = Impossible de vérifier quels accès changent dans cette version.

pkg_action_unavailable = Indisponible dans cette version.

pkg_action_unnamed = Une action

pkg_actions_changed = Changements dans les actions de l’extension

pkg_after = Après

pkg_also_destinations = Les champs qui servent à identifier les destinations ont changé.

pkg_also_inputs = Les informations à fournir ont changé.

pkg_also_other = D’autres détails ont changé.

pkg_also_preview = L’aperçu avant l’approbation a changé.

pkg_also_risk_source = L’origine de l’évaluation du risque a changé.

pkg_also_wording = Le texte de la demande d’approbation a changé.

pkg_and_more = et { NUMBER($count) } de plus

pkg_approve_before_all = Vous pouvez donner votre accord avant la connexion des services. Chacun fonctionne dès qu’il est connecté.

pkg_asks_first = Demande votre accord à chaque fois

pkg_asks_not = Sans demander votre accord

pkg_asks_once_more = { $computer ->
    [unnamed] L’ordinateur vous demande ensuite une nouvelle confirmation, car tout ne vient pas de CortexKit.
   *[other] { $computer } vous demande ensuite une nouvelle confirmation, car tout ne vient pas de CortexKit.
}

pkg_aspect_access = Accès

pkg_aspect_checks = Vérifications

pkg_aspect_files = Fichiers

pkg_aspect_package = Paquet

pkg_aspect_publisher = Éditeur

pkg_aspect_signins = Sessions

pkg_aspect_skills = Compétences incluses

pkg_aspect_version = Version

pkg_aspect_warnings = Avertissements

pkg_aspect_words = Titre et résumé

pkg_before = Avant

pkg_blocked = Bloquée

pkg_can_change = Peut modifier

pkg_can_read = Peut lire

pkg_cancel = Annuler

pkg_cant_compare = Impossible de comparer ces versions ligne par ligne sur { WORDS($device, -this-device) }.

pkg_change_added = Ajouté

pkg_change_changed = Modifié

pkg_change_other = Autre modification

pkg_change_removed = Retiré

pkg_changes = Changements

pkg_check_again = Vérifier à nouveau

pkg_check_status = Vérifier l’état

pkg_checking_status = Vérification de l’état…

pkg_checksum = Somme de contrôle

pkg_choice_unnamed = Un choix

pkg_choices_heading = Choix

pkg_close = Fermer

pkg_compare_cut = Comparaison incomplète. Des modifications de fichiers ne sont pas affichées.

pkg_compare_title = Comparer les fichiers

pkg_connect_heading = Connecter les services nécessaires

pkg_connection_goes = { $service ->
    [missing] Cette version retire la connexion. Votre session et ses autorisations restent en place.
   *[other] Cette version retire la connexion. Votre session { $service } et ses autorisations restent en place.
}

pkg_connection_removed_title = Connexion retirée

pkg_details = Détails

pkg_done_approval = L’approbation a été enregistrée.

pkg_earlier_missing = Il manque peut-être des modifications antérieures.

pkg_end_not_known = On ne sait pas quand ce récapitulatif expire.

pkg_explanation = Explication

pkg_fail_compare = Impossible de comparer ces versions.

pkg_fail_source = Impossible de charger le code source de cette version.

pkg_failure_no_answer = { $computer ->
    [unnamed] Impossible de vérifier sur l’ordinateur.
   *[other] Impossible de vérifier sur { $computer }.
}

pkg_failure_old = { $computer ->
    [unnamed] L’ordinateur a envoyé un récapitulatif plus ancien. Vérifiez à nouveau.
   *[other] { $computer } a envoyé un récapitulatif plus ancien. Vérifiez à nouveau.
}

pkg_file_changes = Changements dans les fichiers

pkg_file_mismatch = Ce fichier ne correspond pas au récapitulatif. Vérifiez à nouveau les paquets.

pkg_flow_allow_first = Autorisez d’abord les nouveaux accès ci-dessus.

pkg_flow_allow_more = Autoriser les nouveaux accès pour « { $flow } »

pkg_flow_can_more = Après cette mise à jour, « { $flow } » aura davantage d’accès

pkg_flow_erases = Cette mise à jour supprime ce que l’automatisation a enregistré. Approuvez-la dans Alfonso sur un ordinateur.

pkg_flow_not_compared = { $computer ->
    [unnamed] L’ordinateur n’a pas pu comparer les effets possibles de cette mise à jour. Approuvez-la dans Alfonso sur un ordinateur.
   *[other] { $computer } n’a pas pu comparer les effets possibles de cette mise à jour. Approuvez-la dans Alfonso sur un ordinateur.
}

pkg_for_proposal = Ce récapitulatif se rapporte à une proposition.

pkg_grows_change_data = Peut désormais modifier des données avec { $operation }

pkg_grows_claims = Demande l’attribution de l’élément { $kind } à { $fonso }. « Coordination des agents » ne tient pas compte de cette demande.

pkg_grows_claims_audience = Demande l’attribution de l’élément { $kind } aux Fonsos auxquels cette automatisation s’adresse. « Coordination des agents » ne tient pas compte de cette demande.

pkg_grows_claims_self = Demande l’attribution de l’élément { $kind } au Fonso qui exécute cette automatisation. « Coordination des agents » ne tient pas compte de cette demande.

pkg_grows_event = Peut démarrer quand { $source } signale un événement.

pkg_grows_folder = Peut accéder à un dossier supplémentaire : { $folder }

pkg_grows_folder_wider = Dispose de droits plus étendus sur ce dossier : { $folder }

pkg_grows_folder_write = Peut désormais écrire dans ce dossier : { $folder }

pkg_grows_mentions = Peut mentionner d’autres Fonsos dans le salon { $room }.

pkg_grows_operation = Peut effectuer une nouvelle action : { $operation }

pkg_grows_private_provider = Peut envoyer du contenu privé à un autre fournisseur de modèles : { $provider }

pkg_grows_site = Peut contacter un autre site : { $site }

pkg_grows_site_method = Peut désormais utiliser { $method } sur { $site }

pkg_grows_spend_with = Peut dépenser de l’argent en requêtes à un modèle avec { $operation }

pkg_grows_use_on_behalf = Peut utiliser { $operation } au nom d’un autre Fonso.

pkg_incomplete_title = Certains paquets n’ont pas pu être vérifiés.

pkg_keeps_access = Les Fonsos qui peuvent utiliser cette extension actuellement le pourront encore après la mise à jour.

pkg_limited_inputs = L’extension fixe ou limite certaines informations à fournir.

pkg_line_no_answer = { $computer ->
    [unnamed] L’ordinateur n’a pas répondu.
   *[other] { $computer } n’a pas répondu.
}

pkg_loaded = { $here } sur { $total }

pkg_loading_compare = Comparaison des fichiers…

pkg_loading_source = Chargement du code source…

pkg_loses_plugin = Les Fonsos ne pourront plus accéder à ce service via l’extension.

pkg_mark_kept = Conservé

pkg_mark_new = Nouveau

pkg_mark_removed = Retiré

pkg_more_aud_agent = Peut s’adresser à un autre Fonso.

pkg_more_aud_global = Peut s’adresser aux Fonsos de tous les espaces de travail.

pkg_more_aud_ws = Peut s’adresser aux Fonsos d’un nouvel espace de travail.

pkg_more_break = Peut réveiller { $fonso } pendant ses heures de silence.

pkg_more_break_audience = Peut réveiller les Fonsos auxquels elle s’adresse pendant leurs heures de silence.

pkg_more_break_self = Peut réveiller le Fonso qui exécute cette automatisation pendant ses heures de silence.

pkg_more_cap_removed = Une limite de dépenses pour les modèles a été supprimée.

pkg_more_cap_run = Peut dépenser plus par exécution pour des requêtes aux modèles.

pkg_more_cap_usd = Peut dépenser plus pour des requêtes aux modèles.

pkg_more_cap_window = Peut dépenser à nouveau le montant autorisé plus tôt.

pkg_more_digest_piggy = Peut joindre un résumé à un autre message sans réveiller le Fonso.

pkg_more_digest_silent = Peut enregistrer un résumé sans le signaler.

pkg_more_digest_wake = Peut réveiller un Fonso pour lui remettre un résumé.

pkg_more_facts = Peut lire des informations sur des Fonsos.

pkg_more_facts_target = Peut lire des informations sur { $fonso }.

pkg_more_facts_target_audience = Peut lire des informations sur les Fonsos auxquels cette automatisation s’adresse.

pkg_more_facts_target_self = Peut lire des informations sur le Fonso qui exécute cette automatisation.

pkg_more_facts_text = Peut lire le texte privé de ces informations.

pkg_more_max_targets = Peut désormais agir sur { NUMBER($count) } Fonsos au maximum par exécution.

pkg_more_notice_louder = Peut signaler que des avis demandent votre attention.

pkg_more_notice_sink = Peut envoyer des avis au propriétaire.

pkg_more_secret_added = Peut utiliser une clé supplémentaire.

pkg_more_secret_changed = Peut utiliser une clé pour davantage de types de requêtes.

pkg_more_sink_digest = Peut envoyer des résumés à un destinataire supplémentaire.

pkg_more_sink_room = Peut écrire dans un salon supplémentaire.

pkg_more_sink_wait = Peut mettre fin à des attentes sur un tableau.

pkg_more_spend_money = Peut dépenser pour des requêtes aux modèles.

pkg_more_target_board = Peut agir sur des tableaux supplémentaires.

pkg_more_target_board_read = Peut lire des tableaux supplémentaires.

pkg_more_target_status = Peut vérifier l’état de Fonsos supplémentaires.

pkg_more_template_body = Le modèle d’automatisation a changé.

pkg_more_template_params = Les réglages du modèle d’automatisation ont changé.

pkg_needs_newer_app = Mettez Alfonso à jour sur { WORDS($device, -this-device) } pour voir ce récapitulatif.

pkg_needs_permission_again = Après la mise à jour, les Fonsos auront à nouveau besoin d’une autorisation pour utiliser cette extension.

pkg_never_arrived = { $computer ->
    [unnamed] L’ordinateur n’a aucune trace de cette demande. Vérifiez à nouveau avant de l’installer.
   *[other] { $computer } n’a aucune trace de cette demande. Vérifiez à nouveau avant de l’installer.
}

pkg_new_in = Nouveautés de la version { $version }

pkg_no_computer = { WORDS($device, -this-device-first) } ne sait pas de quel ordinateur il s’agit et ne peut donc rien installer ici.

pkg_no_connection = N’ajoute aucune connexion à un service.

pkg_no_diff_lines = Les lignes modifiées ne s’affichent pas ici. Comparez-les sur un ordinateur.

pkg_no_notes = Aucune note de version disponible.

pkg_no_notes_compare = Aucune note de version disponible. Ouvrez « Détails » pour comparer les fichiers.

pkg_no_yes_hidden = Ce récapitulatif contient des caractères invisibles. Ils sont signalés.

pkg_no_yes_incomplete = { $count ->
    [one] { $computer ->
        [unnamed] L’ordinateur n’a pas pu tout vérifier : il manque { NUMBER($count) } paquet.
       *[other] { $computer } n’a pas pu tout vérifier : il manque { NUMBER($count) } paquet.
    }
    [many] { $computer ->
        [unnamed] L’ordinateur n’a pas pu tout vérifier : il manque { NUMBER($count) } de paquets.
       *[other] { $computer } n’a pas pu tout vérifier : il manque { NUMBER($count) } de paquets.
    }
   *[other] { $computer ->
        [unnamed] L’ordinateur n’a pas pu tout vérifier : il manque { NUMBER($count) } paquets.
       *[other] { $computer } n’a pas pu tout vérifier : il manque { NUMBER($count) } paquets.
    }
}

pkg_no_yes_not_clear = Certaines parties de ce récapitulatif ne concordent pas. Il ne peut donc pas être approuvé ici. Vérifiez à nouveau.

pkg_no_yes_update_app = Cette version d’Alfonso ne peut pas afficher une partie de ce récapitulatif. Mettez à jour Alfonso, puis vérifiez à nouveau.

pkg_not_accepted = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } n’est pas encore configuré pour approuver sur l’ordinateur.
   *[other] { WORDS($device, -this-device-first) } n’est pas encore configuré pour approuver sur { $computer }.
}

pkg_not_sent_over = Demande non envoyée : le récapitulatif avait expiré. Rien n’a été installé.

pkg_not_sent_stored = Demande non envoyée : { WORDS($device, -this-device) } n’a pas pu l’enregistrer d’abord. Rien n’a été installé.

pkg_not_sent_way = { $computer ->
    [unnamed] Demande non envoyée : l’ordinateur était injoignable. Rien n’a été installé.
   *[other] Demande non envoyée : { $computer } était injoignable. Rien n’a été installé.
}

pkg_nothing_installed = Rien n’a été installé.

pkg_nothing_value = Rien

pkg_only_on = { $computer ->
    [unnamed] Seulement sur l’ordinateur
   *[other] Seulement sur { $computer }
}

pkg_outside_publisher = { $count ->
    [one] Ce paquet vient d’un éditeur externe.
    [many] Ces paquets viennent d’éditeurs externes.
   *[other] Ces paquets viennent d’éditeurs externes.
}

pkg_overview = Vue d’ensemble

pkg_package_of = { $package } { $version }

pkg_package_version = { $package } · { $version }

pkg_parent = Requis par : { $parent }

pkg_part_of_request = Fait partie d’une demande

pkg_permissions_changed = Les autorisations ont changé entre-temps. Rien n’a été installé.

pkg_permissions_count = { $count ->
    [one] { NUMBER($count) } autorisation
    [many] { NUMBER($count) } d’autorisations
   *[other] { NUMBER($count) } autorisations
}

pkg_permissions_size = Elles occupent { $size }

pkg_permissions_too_many = { NUMBER($count) } autorisations, alors qu’un seul accord peut en signer { NUMBER($most) } au maximum.

pkg_persona_note = S’installe sur vos ordinateurs. Le recrutement d’un Fonso est une étape distincte.

pkg_pick_at_least_in = Choisissez-en au moins { NUMBER($count) } dans « { $heading } »

pkg_pick_between_in = Choisissez-en entre { NUMBER($low) } et { NUMBER($high) } dans « { $heading } »

pkg_pick_exactly_in = Choisissez-en { NUMBER($count) } dans « { $heading } »

pkg_pick_none_in = Ne choisissez rien dans « { $heading } »

pkg_pick_one_or_two_in = Choisissez-en 1 ou 2 dans « { $heading } »

pkg_pick_up_to_in = Choisissez-en { NUMBER($count) } au maximum dans « { $heading } »

pkg_reads_fact = Lectures

pkg_refusal_applying = Une autre demande pour ce récapitulatif est encore en cours.

pkg_refusal_changed = Le récapitulatif a changé. Vérifiez à nouveau les paquets.

pkg_refusal_held = Un autre paquet installé a besoin de la version actuelle de ce paquet. Modifiez d’abord cet autre paquet sur l’ordinateur.

pkg_refusal_key = Cette demande a déjà été envoyée. Vérifiez à nouveau pour continuer.

pkg_refusal_mod_broken = « { $service } » a envoyé une réponse inutilisable.

pkg_refusal_mod_broken_unknown = Un service a envoyé une réponse inutilisable.

pkg_refusal_mod_refused = « { $service } » n’a pas accepté les paquets.

pkg_refusal_mod_refused_unknown = Un service n’a pas accepté les paquets.

pkg_refusal_mod_silent = « { $service } » n’a pas répondu pendant la vérification de ce paquet.

pkg_refusal_mod_silent_unknown = Un service n’a pas répondu pendant la vérification de ce paquet.

pkg_refusal_nobody = L’ordinateur ne peut pas vérifier votre identité pour le moment.

pkg_refusal_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } n’est pas autorisé à faire cela sur l’ordinateur.
   *[other] { WORDS($device, -this-device-first) } n’est pas autorisé à faire cela sur { $computer }.
}

pkg_refusal_not_needed = { $computer ->
    [unnamed] Cette version n’a plus besoin d’approbation sur l’ordinateur.
   *[other] Cette version n’a plus besoin d’approbation sur { $computer }.
}

pkg_refusal_not_there = Ce récapitulatif n’est plus sur l’ordinateur. Vérifiez à nouveau.

pkg_refusal_over = Le récapitulatif a expiré. Vérifiez à nouveau les paquets.

pkg_refusal_permissions = Les autorisations qui correspondent aux cases cochées ont changé entre-temps.

pkg_refusal_too_large = Ce récapitulatif est trop volumineux. Choisissez moins de paquets.

pkg_refusal_wrong_choice = Ce qui a été choisi ne fait pas partie de ce que propose l’ordinateur. Vérifiez les choix.

pkg_refused_request = Cette demande a été refusée.

pkg_reply_missing = Aucune réponse pour le moment. Vérifiez l’état avant de réessayer.

pkg_requested_by = Demandé par { $fonso }

pkg_requested_by_unknown = Demandé par un Fonso

pkg_returns_keys = Bloquée, car elle peut renvoyer des mots de passe ou des clés.

pkg_review_mismatch = Le récapitulatif ne correspond pas aux versions choisies pour les paquets.

pkg_review_replaced = Le récapitulatif a changé. Lisez la nouvelle liste avant de décider à nouveau.

pkg_review_unreadable = Impossible de vérifier. L’ordinateur a renvoyé des informations que cette application ne peut pas utiliser.

pkg_risk_destructive = Suppression

pkg_risk_other = Risque inconnu

pkg_risk_read = Lecture

pkg_risk_write = Modification

pkg_runs = S’exécute

pkg_saved_no_hire = Aucun Fonso n’a été recruté.

pkg_saved_version = La version { $version } est choisie pour vos ordinateurs.

pkg_saving_approval = Enregistrement de l’approbation…

pkg_saving_selection = Enregistrement du choix…

pkg_scopes_asked = Autorisations demandées pour le compte

pkg_scopes_changed = Changements d’accès au compte

pkg_scopes_fewer = { $service ->
    [missing] L’extension demande moins d’accès. Cette mise à jour ne révoque pas les autorisations dans votre compte.
   *[other] L’extension demande moins d’accès. Cette mise à jour ne révoque pas les autorisations dans votre compte { $service }.
}

pkg_scopes_new = { $count ->
    [one] Mettre à jour l’extension ne lui accorde pas la nouvelle autorisation.
    [many] Mettre à jour l’extension ne lui accorde pas les nouvelles autorisations.
   *[other] Mettre à jour l’extension ne lui accorde pas les nouvelles autorisations.
}

pkg_scopes_note = Voici les autorisations que l’extension demande. L’installer ne les accorde pas.

pkg_scopes_same = L’extension demande les mêmes autorisations qu’avant.

pkg_scopes_untouched = { $service ->
    [missing] Cette mise à jour n’accorde et ne révoque aucune autorisation dans votre compte.
   *[other] Cette mise à jour n’accorde et ne révoque aucune autorisation dans votre compte { $service }.
}

pkg_sends_email = Envoie des e-mails. Nécessite « Envoyer une fois » ou une règle qui autorise cet envoi.

pkg_service_label = Connexion à un service

pkg_signin_fallback = Une session

pkg_signin_label = Connexion

pkg_signin_method_changed = Le mode de connexion a changé.

pkg_source_title = Code source

pkg_state_checking = Vérification du paquet et de ce qu’il lui faut…

pkg_status_there = Déjà installé

pkg_status_will_go = À retirer

pkg_status_will_install = Sera installé

pkg_status_will_update = Sera mis à jour

pkg_target_email = Adresse e-mail

pkg_target_other = Autre cible

pkg_target_web = Site web

pkg_targets = { $count ->
    [one] Cible : { $targets }
    [many] Cibles : { $targets }
   *[other] Cibles : { $targets }
}

pkg_ticks_too_large = Les autorisations prennent plus de place qu’il n’y en a. Cochez moins de cases.

pkg_title_approval = Vérifier la demande d’approbation

pkg_title_install = Vérifier l’installation

pkg_title_update = Vérifier la mise à jour

pkg_tools_from_server = Le serveur fournit la liste d’outils.

pkg_tools_label = Outils

pkg_tools_other = On ne sait pas d’où viennent ses outils.

pkg_tools_reviewed_label = Vérifiées

pkg_unchecked = { $package } n’a pas pu être vérifié.

pkg_unchecked_dependency = { $package } n’a pas été vérifié, car un paquet dont il a besoin n’a pas pu l’être.

pkg_unchecked_no_answer = « { $service } » n’a pas répondu au sujet du paquet { $package }. Relancez la vérification dans un instant.

pkg_unchecked_no_role = { $computer ->
    [unnamed] Aucun service sur l’ordinateur ne fournit ce dont { $package } a besoin.
   *[other] Aucun service sur { $computer } ne fournit ce dont { $package } a besoin.
}

pkg_unchecked_no_service = { $computer ->
    [unnamed] Aucun service sur l’ordinateur ne peut exécuter { $package }.
   *[other] Aucun service sur { $computer } ne peut exécuter { $package }.
}

pkg_unchecked_off = { $computer ->
    [unnamed] « { $service } » est désactivé sur l’ordinateur. Le paquet { $package } n’a donc pas pu être vérifié.
   *[other] « { $service } » est désactivé sur { $computer }. Le paquet { $package } n’a donc pas pu être vérifié.
}

pkg_unchecked_on = { $computer ->
    [unnamed] { $package } n’a pas pu être vérifié sur l’ordinateur.
   *[other] { $package } n’a pas pu être vérifié sur { $computer }.
}

pkg_unchecked_too_old = { $computer ->
    [unnamed] « { $service } » sur l’ordinateur est trop ancien pour vérifier { $package }. Mettez à jour « { $service } », puis relancez la vérification.
   *[other] « { $service } » sur { $computer } est trop ancien pour vérifier { $package }. Mettez à jour « { $service } », puis relancez la vérification.
}

pkg_url_label = URL

pkg_usage_not_reported = Utilisation non communiquée.

pkg_used_by = Utilisé par

pkg_used_by_fonsos = { $count ->
    [one] Utilisé par { NUMBER($count) } Fonso
    [many] Utilisé par { NUMBER($count) } de Fonsos
   *[other] Utilisé par { NUMBER($count) } Fonsos
}

pkg_used_by_nobody = Aucun Fonso

pkg_detach_auto = Automatique
pkg_detach_other = Autre

pkg_uses_unlisted = { $count ->
    [one] { NUMBER($count) } autre utilisation n’est pas affichée.
    [many] { NUMBER($count) } d’utilisations ne sont pas affichées.
   *[other] { NUMBER($count) } autres utilisations ne sont pas affichées.
}

pkg_verify_incomplete = La confirmation de votre identité n’a pas abouti.

pkg_version_change = Version { $before } → { $after }

pkg_what_changed = Ce qui a changé

pkg_whats_new = Nouveautés

pkg_writes_fact = Modifications

pkg_written_by = Rédigé par { $publisher }

pkg_written_by_publisher = Rédigé par son éditeur

pkg_wrong_contradicts = Deux parties du récapitulatif se contredisent.

pkg_wrong_hidden = Un élément contient des caractères invisibles.

pkg_wrong_newer = Un élément est plus récent que cette version d’Alfonso.

pkg_wrong_unreadable = Une partie du récapitulatif est illisible.

pkg_yes_approve = { $check_by ->
    [icon] { $computer ->
        [unnamed] Approuver pour l’ordinateur
       *[other] Approuver pour { $computer }
    }
    [then_verify] { $computer ->
        [unnamed] Approuver pour l’ordinateur, puis confirmer que c’est vous
       *[other] Approuver pour { $computer }, puis confirmer que c’est vous
    }
   *[other] { $computer ->
        [unnamed] Approuver pour l’ordinateur avec { WORDS($check_by, -check-method) }
       *[other] Approuver pour { $computer } avec { WORDS($check_by, -check-method) }
    }
}

pkg_yes_install = { $check_by ->
    [icon] Installer
    [then_verify] Installer, puis confirmer que c’est vous
   *[other] Installer avec { WORDS($check_by, -check-method) }
}

pkg_yes_update = { $check_by ->
    [icon] Mettre à jour
    [then_verify] Mettre à jour, puis confirmer que c’est vous
   *[other] Mettre à jour avec { WORDS($check_by, -check-method) }
}

pkg_you_can_close = Vous pouvez maintenant fermer cette page.
