quoted = « { $text } »

beside = { $left } · { $right }

comma = { $left }, { $right }

cat_a_fonso = Un Fonso

cat_a_fonso_inside = un Fonso

cat_a_package = Un paquet

cat_a_project = Un projet

cat_action_tools = Outils d’action

cat_another_service = un autre service

cat_came_by_itself = Mise à jour automatique effectuée : { DAY($date) }

cat_can_label = Actions possibles

cat_certified = Version officielle vérifiée

cat_changes_label = Actions de modification

cat_check_incomplete = La dernière recherche de mises à jour n’a pas porté sur tous les paquets.

cat_check_invalid = La liste des mises à jour d’une source de paquets n’a pas pu être vérifiée.

cat_check_no_registry = Un éditeur n’a pas de source de paquets configurée.

cat_check_other = Une source de paquets n’a pas pu être lue.

cat_check_toomany = Une source de paquets a plus de versions que l’ordinateur ne peut en examiner.

cat_check_unreachable = Une source de paquets était injoignable.

cat_checking = Vérification…

cat_checksum = Somme de contrôle

cat_chosen_unknown = On ne sait pas quelle version est choisie

cat_computer_by_key = Ordinateur · Clé { $key }

cat_computer_not_yet = { $computer ->
    [unnamed] L’ordinateur n’a pas encore répondu.
   *[other] { $computer } n’a pas encore répondu.
}

cat_computer_partial = Les résultats des ordinateurs sont incomplets.

cat_computer_refused = { $computer ->
    [unnamed] L’ordinateur n’indique pas à { WORDS($device, -this-device) } ce qui est installé.
   *[other] { $computer } n’indique pas à { WORDS($device, -this-device) } ce qui est installé.
}

cat_computer_silent = { $computer ->
    [unnamed] L’ordinateur ne répond pas.
   *[other] { $computer } ne répond pas.
}

cat_computer_silent_at = { $computer ->
    [unnamed] L’ordinateur ne répond pas. Dernier état connu : { $time }.
   *[other] { $computer } ne répond pas. Dernier état connu : { $time }.
}

cat_computer_stale = Résultats antérieurs pour certains ordinateurs.

cat_earlier_results = Derniers résultats connus des ordinateurs.

cat_filter_abilities = Capacités

cat_filter_all = Tout

cat_filter_flows = Automatisations

cat_filter_memory_packs = Packs de mémoire

cat_filter_personas = Personas

cat_filter_plugins = Extensions

cat_filter_skills = Compétences

cat_here_label = Ici

cat_how_by_itself = Peut être mis à jour automatiquement

cat_kind_ability = Capacité

cat_kind_flow = Automatisation

cat_kind_memory_pack = Pack de mémoire

cat_kind_package = Paquet

cat_kind_persona = Persona

cat_kind_plugin = Extension

cat_kind_skill = Compétence

cat_label_publisher = Éditeur

cat_latest_version = Dernière version

cat_no_button_no_answer = Aucun ordinateur ne répond pour le moment.

cat_no_button_no_computer = Ajoutez un ordinateur pour installer des paquets.

cat_no_button_not_listed = Ce paquet n’est plus dans le Catalogue.

cat_no_button_not_phone = Mettez CortexKit à jour sur votre ordinateur pour faire l’installation depuis { WORDS($device, -this-device) }.

cat_no_button_not_understood = Mettez à jour Alfonso pour faire cette installation ici.

cat_no_button_old = Ce paquet pourra être installé une fois le Catalogue rechargé.

cat_no_button_unclear = La réponse de l’ordinateur est incomplète. Rien ne peut donc être installé d’ici pour le moment.

cat_no_match = Rien dans le Catalogue ne correspond à « { $query } ».

cat_not_found = Il n’y a pas de « { $name } » dans le Catalogue.

cat_no_packages = Aucun paquet à afficher.

cat_not_in_use = Installé · Non utilisé

cat_not_installed = Non installé

cat_not_selected = Non sélectionné

cat_on_computers = Sur vos ordinateurs

cat_only_dependency = Présent seulement parce que d’autres paquets en ont besoin

cat_package_unavailable = Les détails du paquet sont indisponibles.

cat_personal_on = { $computer ->
    [unnamed] Usage personnel sur l’ordinateur
   *[other] Usage personnel sur { $computer }
}

cat_personal_unknown = Usage personnel sur un ordinateur

cat_platform_other = Autre

cat_public_partial = Les résultats du Catalogue sont incomplets.

cat_public_reading = Chargement du Catalogue…

cat_public_stale = Impossible d’actualiser le Catalogue. Voici les résultats précédents.

cat_public_unreachable = Le Catalogue est injoignable pour le moment.

cat_publisher_warning = Ne vient pas de CortexKit. { $publisher } a publié ce paquet et a rédigé sa description. CortexKit ne l’a pas vérifié.

cat_read_tools = Outils de lecture

cat_reads_label = Actions de lecture

cat_reason_access = Nouvel accès : votre accord est nécessaire

cat_reason_choices = Choix nécessaires

cat_reason_connection = Nouvelle connexion nécessaire

cat_reason_incomplete = Vérification incomplète

cat_reason_major = Changement de version majeure

cat_reason_person = Décision humaine requise

cat_reason_publisher = L’éditeur doit d’abord être approuvé

cat_reason_removes = Retire un paquet

cat_reason_too_new = Mise à jour automatique possible après : { $time }

cat_reason_tried = Déjà essayé

cat_removal_pending = Retrait en attente

cat_remove_ability = Retirez cette capacité dans Alfonso sur un ordinateur.

cat_remove_on_computer = Retirez-le dans Alfonso sur un ordinateur.

cat_remove_persona = Pour retirer ce persona, faites d’abord passer { $people } à un autre persona dans Alfonso sur un ordinateur.

cat_repository = Dépôt

cat_review_install = Vérifier l’installation…

cat_review_on = { $computer ->
    [unnamed] Vérifier sur l’ordinateur…
   *[other] Vérifier sur { $computer }…
}

cat_review_update = Vérifier la mise à jour…

cat_role = Rôle

cat_role_base = Mémoire de base

cat_role_fonsos = Pour les Fonsos

cat_role_other = Cette application ne connaît pas son rôle.

cat_role_project = Pour les projets

cat_row_changes = Modification : { NUMBER($count) }

cat_row_reads = Lecture : { NUMBER($count) }

cat_search = Rechercher dans le Catalogue

cat_section_find = Trouver une extension

cat_section_in_use = Utilisés

cat_selected = Sélectionné

cat_selected_versions = Choix actuel : { $version }

cat_selection_unknown = Choix non communiqué

cat_show_all = Tout afficher ({ NUMBER($count) })

cat_state_needs_approval = Approbation nécessaire

cat_state_not_available = Indisponible

cat_state_not_ready = Pas encore utilisable

cat_state_offline = Hors ligne

cat_state_ready = Utilisable

cat_state_unknown = État inconnu

cat_switch_access = Les mises à jour de CortexKit peuvent élargir les accès. Celles des autres éditeurs ne le peuvent pas et exigent une approbation préalable sur cet ordinateur.

cat_switch_checking = Vérification du réglage…

cat_switch_elsewhere = Votre modification n’a pas été appliquée. Ce réglage a d’abord été changé sur un autre appareil.

cat_switch_not_changed = Non modifié.

cat_switch_not_ready = Rien n’a été modifié. Les ordinateurs ne sont pas encore connectés entre eux. Réessayez dans un instant.

cat_switch_not_verified = Rien n’a été modifié. La confirmation de votre identité n’a pas abouti.

cat_switch_scope = S’applique à tous les ordinateurs. Les mises à jour peuvent s’installer 24 heures après leur publication.

cat_switch_title = Mises à jour automatiques des paquets

cat_switch_unavailable = Réglage indisponible

cat_switch_unconfirmed = Impossible de confirmer la modification.

cat_there_at = Dernier état connu : { $time }

cat_title = Catalogue

cat_tools_from_server = Ses outils viennent de son serveur

cat_tools_later = Les actions s’affichent une fois la connexion établie.

cat_topic_ai_models = Modèles d’IA

cat_topic_browser = Navigateur et bureau

cat_topic_calendar = Calendrier

cat_topic_code = Code

cat_topic_communication = Messages et e-mails

cat_topic_data = Données

cat_topic_design = Design

cat_topic_documents = Documents et fichiers

cat_topic_finance = Argent

cat_topic_infrastructure = Serveurs et cloud

cat_topic_lifestyle = Vie quotidienne

cat_topic_media = Photos, vidéo et musique

cat_topic_meetings = Réunions

cat_topic_observability = Surveillance

cat_topic_other = Autres

cat_topic_sales = Vente et marketing

cat_topic_search = Recherche et documentation

cat_topic_tasks = Tâches et projets

cat_trouble_chosen = Entre-temps, la version choisie sur l’ordinateur indiqué a changé. Le prochain essai portera sur la nouvelle version.

cat_trouble_other = Ce paquet n’est pas encore utilisable sur l’ordinateur indiqué. Un nouvel essai se fera automatiquement.

cat_trouble_other_package = Le paquet { $package } n’est pas encore prêt sur l’ordinateur indiqué. L’ordinateur réessaiera automatiquement.

cat_trouble_publisher = L’éditeur n’est pas encore approuvé sur l’ordinateur indiqué.

cat_trouble_refused = « { $service } » n’a pas accepté ce paquet. Un nouvel essai se fera automatiquement.

cat_trouble_refused_package = « { $service } » n’a pas accepté le paquet { $package }. L’ordinateur réessaiera automatiquement.

cat_trouble_refused_unknown = Un service n’a pas accepté ce paquet. Un nouvel essai se fera automatiquement.

cat_trouble_refused_unknown_package = Un service n’a pas accepté le paquet { $package }. L’ordinateur réessaiera automatiquement.

cat_trouble_registry = La source de paquets n’a pas répondu à temps. Un nouvel essai se fera automatiquement.

cat_trouble_silent = « { $service } » n’a pas répondu au sujet de ce paquet. Un nouvel essai se fera automatiquement.

cat_trouble_silent_package = « { $service } » n’a pas répondu au sujet du paquet { $package }. L’ordinateur réessaiera automatiquement.

cat_trouble_silent_unknown = Un service n’a pas répondu au sujet de ce paquet. Un nouvel essai se fera automatiquement.

cat_trouble_silent_unknown_package = Un service n’a pas répondu au sujet du paquet { $package }. L’ordinateur réessaiera automatiquement.

cat_trouble_unclear = « { $service } » a donné une réponse inutilisable. Un nouvel essai se fera automatiquement.

cat_trouble_unclear_package = « { $service } » a donné une réponse inutilisable au sujet du paquet { $package }. L’ordinateur réessaiera automatiquement.

cat_trouble_unclear_unknown = Un service a donné une réponse inutilisable. Un nouvel essai se fera automatiquement.

cat_trouble_unclear_unknown_package = Un service a donné une réponse inutilisable au sujet du paquet { $package }. L’ordinateur réessaiera automatiquement.

cat_turn_on_for = Activer pour un Fonso…

cat_turn_on_title = Activer pour un Fonso

cat_update_available = Mise à jour disponible

cat_update_unknown = On ne sait pas s’il existe une version plus récente

cat_update_version = Mise à jour disponible · { $version }

cat_use_unknown = Usage inconnu

cat_used_at_least = Utilisé au moins par { $fonso }

cat_used_at_least_fonsos = { $count ->
    [one] Utilisé par au moins { NUMBER($count) } Fonso
    [many] Utilisé par au moins { NUMBER($count) } de Fonsos
   *[other] Utilisé par au moins { NUMBER($count) } Fonsos
}

cat_used_at_least_fonsos_and_projects = { $projects ->
    [one] Utilisé par au moins { NUMBER($fonsos) } Fonsos et { NUMBER($projects) } projet
    [many] Utilisé par au moins { NUMBER($fonsos) } Fonsos et { NUMBER($projects) } de projets
   *[other] Utilisé par au moins { NUMBER($fonsos) } Fonsos et { NUMBER($projects) } projets
}

cat_used_at_least_name_and_projects = { $count ->
    [one] Utilisé au moins par { $fonso } et { NUMBER($count) } projet
    [many] Utilisé au moins par { $fonso } et { NUMBER($count) } de projets
   *[other] Utilisé au moins par { $fonso } et { NUMBER($count) } projets
}

cat_used_at_least_one_fonso_and_projects = { $count ->
    [one] Utilisé par au moins 1 Fonso et { NUMBER($count) } projet
    [many] Utilisé par au moins 1 Fonso et { NUMBER($count) } de projets
   *[other] Utilisé par au moins 1 Fonso et { NUMBER($count) } projets
}

cat_used_at_least_projects = { $count ->
    [one] Utilisé par au moins { NUMBER($count) } projet
    [many] Utilisé par au moins { NUMBER($count) } de projets
   *[other] Utilisé par au moins { NUMBER($count) } projets
}

cat_used_by = Utilisé par { $fonso }

cat_used_by_fonsos = { $count ->
    [one] Utilisé par { NUMBER($count) } Fonso
    [many] Utilisé par { NUMBER($count) } de Fonsos
   *[other] Utilisé par { NUMBER($count) } Fonsos
}

cat_used_by_fonsos_and_projects = { $projects ->
    [one] Utilisé par { NUMBER($fonsos) } Fonsos et { NUMBER($projects) } projet
    [many] Utilisé par { NUMBER($fonsos) } Fonsos et { NUMBER($projects) } de projets
   *[other] Utilisé par { NUMBER($fonsos) } Fonsos et { NUMBER($projects) } projets
}

cat_used_by_name_and_projects = { $count ->
    [one] Utilisé par { $fonso } et { NUMBER($count) } projet
    [many] Utilisé par { $fonso } et { NUMBER($count) } de projets
   *[other] Utilisé par { $fonso } et { NUMBER($count) } projets
}

cat_used_by_one_fonso_and_projects = { $count ->
    [one] Utilisé par 1 Fonso et { NUMBER($count) } projet
    [many] Utilisé par 1 Fonso et { NUMBER($count) } de projets
   *[other] Utilisé par 1 Fonso et { NUMBER($count) } projets
}

cat_used_by_projects = { $count ->
    [one] Utilisé par { NUMBER($count) } projet
    [many] Utilisé par { NUMBER($count) } de projets
   *[other] Utilisé par { NUMBER($count) } projets
}

cat_version_label = Version { $version }

cat_version_published = { $version }, publication : { DAY($date) }

cat_waiting_for_services = En attente : { $services }

cat_works_on = Compatible avec
