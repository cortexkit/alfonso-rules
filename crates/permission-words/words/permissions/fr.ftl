a_computer = un ordinateur

a_computer_marked = { $mark } (ordinateur sans nom)

a_fonso = un Fonso

a_fonso_first = Un Fonso

a_service = un service sans nom

a_service_first = Un service sans nom

alone = { $name }

another_computer = Un autre ordinateur

another_computer_inside = un autre ordinateur

another_computer_marked = { $mark } (autre ordinateur)

beside = { $left } · { $right }

comma = { $left }, { $right }

computer_unnamed = Ordinateur sans nom

holder_project = Tout le monde dans « { $project } »

holder_unknown = Fonso inconnu

holder_with_workers = { $name } et ses agents auxiliaires

holder_with_workers_unknown = Fonso inconnu et ses agents auxiliaires

one_worker = { $fonso ->
    [unnamed] Un des agents auxiliaires d’un Fonso
   *[other] Un des agents auxiliaires de { $fonso }
}

perm_a_project = Tout le monde dans un projet

perm_again = Autoriser à nouveau…

perm_again_not = Impossible d’autoriser cela à nouveau. Ce n’est toujours pas autorisé.

perm_again_not_known = On ne sait pas si c’est de nouveau autorisé. C’est peut-être déjà le cas. La liste l’indiquera.

perm_again_not_reached = { $computer ->
    [unnamed] Impossible de joindre l’ordinateur. Ce n’est toujours pas autorisé sur cet ordinateur. Réessayez quand il sera de nouveau joignable.
   *[other] Impossible de joindre { $computer }. Ce n’est toujours pas autorisé sur cet ordinateur. Réessayez quand il sera de nouveau joignable.
}

perm_again_pending = { $computer } n’a pas encore retiré ce refus. D’ici là, ce n’est toujours pas autorisé.

perm_all_computers = Sur tous les ordinateurs

perm_also_allowed = Également autorisé, d’après les autres ordinateurs

perm_also_denied = Également non autorisé, d’après les autres ordinateurs

perm_also_ends = Ces autorisations prennent aussi fin :

perm_linked = Ces autorisations prennent fin en même temps que celle du dessus.

perm_linked_bot = Ces autorisations prennent fin quand le bot perd l’accès au dépôt.

perm_any_fonso = N’importe quel Fonso

perm_ask_again = Autoriser à nouveau ?

perm_ask_cant_sign = Cette version d’Alfonso ne peut pas confirmer cela. Faites-le sur un ordinateur.

perm_ask_changed = Cette règle a changé entre-temps.

perm_ask_counts_again = Ce que vous aviez autorisé auparavant redevient valable, sauf si un autre « Ne pas autoriser » s’y applique.

perm_ask_for = Pour : { $holder }

perm_ask_gone = Cette règle n’existe déjà plus.

perm_ask_module_away = { $computer ->
    [unnamed] { $service } ne répond pas sur l’ordinateur. Réessayez dans un instant.
   *[other] { $service } ne répond pas sur { $computer }. Réessayez dans un instant.
}

perm_ask_must_ask = { $fonso } devra demander à nouveau.

perm_ask_must_ask_something = Un élément de l’ordinateur devra demander à nouveau.

perm_ask_must_ask_unknown = Un Fonso devra demander à nouveau.

perm_ask_must_ask_with_workers = { $fonso } et ses agents auxiliaires devront demander à nouveau.

perm_ask_must_ask_with_workers_unknown = Un Fonso et ses agents auxiliaires devront demander à nouveau.

perm_ask_no_answer = { $computer ->
    [unnamed] Impossible de joindre l’ordinateur. Rien n’a été modifié.
   *[other] Impossible de joindre { $computer }. Rien n’a été modifié.
}

perm_ask_not_before = Ce refus ne pourra être retiré qu’à partir de ce moment : { $time }. L’appareil qui a refusé n’est pas à l’heure.

perm_ask_not_ready = Ce refus pourra être retiré dans un instant. Réessayez.

perm_ask_not_yet = Ce refus ne peut pas encore être retiré. L’appareil qui a refusé n’est pas à l’heure.

perm_ask_over = Cette question n’est plus d’actualité.

perm_ask_revoke = Révoquer cette autorisation ?

perm_ask_will_ask = { $fonso } vous le demandera la prochaine fois.

perm_ask_will_ask_unknown = La personne ou le programme concerné vous demandera l’autorisation la prochaine fois.

perm_broad = Accès étendu

perm_by_itself = Prend fin automatiquement

perm_changed = Cela a changé entre-temps, rien n’a donc été fait. Regardez à nouveau.

perm_checked_days = { $count ->
    [one] Vérifié il y a { NUMBER($count) } jour
    [many] Vérifié il y a { NUMBER($count) } de jours
   *[other] Vérifié il y a { NUMBER($count) } jours
}

perm_checked_hours = Vérifié il y a { NUMBER($count) } h

perm_checked_minutes = Vérifié il y a { NUMBER($count) } min

perm_checked_now = Dernière vérification : à l’instant

perm_confirm = Confirmer…

perm_confirm_all = Tout confirmer…

perm_count = { $count ->
    [one] { NUMBER($count) } autorisation
    [many] { NUMBER($count) } d’autorisations
   *[other] { NUMBER($count) } autorisations
}

perm_doesnt_count = Sans effet pour le moment

perm_effect_unknown = Cette application ne peut pas dire ce que cela autorise

perm_elsewhere_not_known = { WORDS($device, -this-device-first) } ne sait pas si l’autre ordinateur figure parmi ceux affichés ici.

perm_elsewhere_not_paired = L’autre ordinateur n’est pas associé à { WORDS($device, -this-device) }.

perm_elsewhere_not_paired_allowed = L’autre ordinateur n’est pas associé à { WORDS($device, -this-device) }. Révoquez l’autorisation là-bas.

perm_elsewhere_not_paired_refused = L’autre ordinateur n’est pas associé à { WORDS($device, -this-device) }. Modifiez ce refus là-bas.

perm_elsewhere_not_read = { WORDS($device, -this-device-first) } ne peut pas vérifier l’autre ordinateur pour le moment.

perm_flows = Automatisations

perm_heading_fonsos = Fonsos

perm_heading_other = Autres

perm_here_not_accepted = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } n’est pas encore configuré pour approuver des autorisations sur l’ordinateur.
   *[other] { WORDS($device, -this-device-first) } n’est pas encore configuré pour approuver des autorisations sur { $computer }.
}

perm_installed = Extension installée

perm_intro = Ce que vos Fonsos peuvent faire sans vous demander votre accord.

perm_keeps = Cette autorisation reste en vigueur sur { $computers }.

perm_latest = Au plus tard : { $time }

perm_left = { $computer ->
    [unnamed] { $other_computer ->
        [unnamed] L’autorisation est restée sur l’ordinateur. { $fonso } fonctionne désormais sur un autre ordinateur.
       *[other] L’autorisation est restée sur l’ordinateur. { $fonso } fonctionne désormais sur { $other_computer }.
    }
   *[other] { $other_computer ->
        [unnamed] L’autorisation est restée sur { $computer }. { $fonso } fonctionne désormais sur un autre ordinateur.
       *[other] L’autorisation est restée sur { $computer }. { $fonso } fonctionne désormais sur { $other_computer }.
    }
}

perm_mail_account = Compte : { $address }

perm_mail_anyone = N’importe qui

perm_mail_anyone_at = Toute adresse du domaine { $site }

perm_mail_from = De : { $address }

perm_mail_replies = Uniquement les réponses aux e-mails envoyés à { $address }

perm_mail_rule_id = ID de la règle : { $id }

perm_mail_same = Une autre règle a le même texte, mais elle utilise une autre session Google.

perm_mail_sent_from = { $computer ->
    [unnamed] Envoyé depuis l’ordinateur
   *[other] Envoyé depuis { $computer }
}

perm_mail_sent_from_unknown = Envoyé depuis un autre ordinateur

perm_mail_sent_from_unknown_with_id = Envoyé depuis un autre ordinateur · { $id }

perm_mail_to = À : { $recipient }

perm_mail_unreadable = Expéditeur et destinataires indisponibles.

perm_needs_confirm = { $computer ->
    [unnamed] Votre confirmation est nécessaire pour l’ordinateur
   *[other] Votre confirmation est nécessaire pour { $computer }
}

perm_no_match = Aucune autorisation ne correspond à « { $query } »

perm_no_matches = Aucune autorisation correspondante

perm_none = Aucune autorisation.

perm_none_here = Aucune autorisation ne figure ici.

perm_not_checked = Pas encore vérifié

perm_not_counting_yet = { $computer ->
    [unnamed] Pas encore valable sur l’ordinateur
   *[other] Pas encore valable sur { $computer }
}

perm_not_known = On ne sait pas si cette autorisation a été révoquée. C’est peut-être encore autorisé.

perm_not_known_only = On ne sait pas si cette autorisation a été révoquée.

perm_not_reached = { $computer ->
    [unnamed] Impossible de joindre l’ordinateur, rien n’y a donc été révoqué.
   *[other] Impossible de joindre { $computer }, rien n’y a donc été révoqué.
}

perm_not_revoked = Impossible de révoquer. C’est toujours autorisé.

perm_not_revoked_only = Impossible de révoquer.

perm_not_since = Dernière vérification : { $time }

perm_not_verified = Rien n’a été modifié. La confirmation de votre identité n’a pas abouti.

perm_note_from = Dernier relevé de ses autorisations : { $time }.

perm_note_incomplete = { $service ->
    [unnamed] { $computer ->
        [unnamed] Certaines autorisations d’un service sans nom sur l’ordinateur n’ont pas pu être lues. Elles restent sans effet tant qu’elles sont illisibles.
       *[other] Certaines autorisations d’un service sans nom sur { $computer } n’ont pas pu être lues. Elles restent sans effet tant qu’elles sont illisibles.
    }
   *[other] { $computer ->
        [unnamed] Certaines autorisations du service « { $service } » sur l’ordinateur n’ont pas pu être lues. Elles restent sans effet tant qu’elles sont illisibles.
       *[other] Certaines autorisations du service « { $service } » sur { $computer } n’ont pas pu être lues. Elles restent sans effet tant qu’elles sont illisibles.
    }
}

perm_note_not_allowed = { $computer ->
    [unnamed] { WORDS($device, -this-device-first) } n’est pas autorisé à voir les autorisations sur l’ordinateur.
   *[other] { WORDS($device, -this-device-first) } n’est pas autorisé à voir les autorisations sur { $computer }.
}

perm_note_not_kept = { $count ->
    [one] { $computer ->
        [unnamed] Il manque ici { NUMBER($count) } règle sur les e-mails tant que l’ordinateur n’a pas répondu.
       *[other] Il manque ici { NUMBER($count) } règle sur les e-mails tant que { $computer } n’a pas répondu.
    }
    [many] { $computer ->
        [unnamed] Il manque ici { NUMBER($count) } de règles sur les e-mails tant que l’ordinateur n’a pas répondu.
       *[other] Il manque ici { NUMBER($count) } de règles sur les e-mails tant que { $computer } n’a pas répondu.
    }
   *[other] { $computer ->
        [unnamed] Il manque ici { NUMBER($count) } règles sur les e-mails tant que l’ordinateur n’a pas répondu.
       *[other] Il manque ici { NUMBER($count) } règles sur les e-mails tant que { $computer } n’a pas répondu.
    }
}

perm_note_not_yet = { $computer } n’a pas encore répondu

perm_note_off = { $service ->
    [unnamed] { $computer ->
        [unnamed] Un service sans nom est désactivé sur l’ordinateur
       *[other] Un service sans nom est désactivé sur { $computer }
    }
   *[other] { $computer ->
        [unnamed] Le service « { $service } » est désactivé sur l’ordinateur
       *[other] Le service « { $service } » est désactivé sur { $computer }
    }
}

perm_note_off_from = Dernier relevé de ces autorisations : { $time }.

perm_note_quiet = { $computer } ne répond pas

perm_note_rows = { $count ->
    [one] { $computer ->
        [unnamed] { NUMBER($count) } autorisation ne peut pas s’afficher. Consultez-la sur l’ordinateur.
       *[other] { NUMBER($count) } autorisation ne peut pas s’afficher. Consultez-la sur { $computer }.
    }
    [many] { $computer ->
        [unnamed] { NUMBER($count) } d’autorisations ne peuvent pas s’afficher. Consultez-les sur l’ordinateur.
       *[other] { NUMBER($count) } d’autorisations ne peuvent pas s’afficher. Consultez-les sur { $computer }.
    }
   *[other] { $computer ->
        [unnamed] { NUMBER($count) } autorisations ne peuvent pas s’afficher. Consultez-les sur l’ordinateur.
       *[other] { NUMBER($count) } autorisations ne peuvent pas s’afficher. Consultez-les sur { $computer }.
    }
}

perm_note_silent = { $computer } ne répond pas, ses autorisations ne sont donc pas affichées ici.

perm_note_silent_many = Ces ordinateurs ne répondent pas, leurs autorisations ne figurent donc pas ici : { $computers }.

perm_note_starting = { $computer } est encore en train de démarrer, il manque donc peut-être ici certaines de ses autorisations.

perm_note_starting_long = { $computer } n’a pas encore tout démarré, il manque donc peut-être ici certaines de ses autorisations.

perm_note_unread = { $service ->
    [unnamed] { $computer ->
        [unnamed] Impossible de lire ce qu’un service sans nom autorise sur l’ordinateur. Il manque donc peut-être des autorisations ici.
       *[other] Impossible de lire ce qu’un service sans nom autorise sur { $computer }. Il manque donc peut-être des autorisations ici.
    }
   *[other] { $computer ->
        [unnamed] Impossible de lire ce que « { $service } » autorise sur l’ordinateur. Il manque donc peut-être des autorisations ici.
       *[other] Impossible de lire ce que « { $service } » autorise sur { $computer }. Il manque donc peut-être des autorisations ici.
    }
}

perm_note_unread_older = { $service ->
    [unnamed] { $computer ->
        [unnamed] Impossible de lire ce qu’un service sans nom autorise sur l’ordinateur. Ce qui s’affiche ici pour ce service n’est donc peut-être plus à jour.
       *[other] Impossible de lire ce qu’un service sans nom autorise sur { $computer }. Ce qui s’affiche ici pour ce service n’est donc peut-être plus à jour.
    }
   *[other] { $computer ->
        [unnamed] Impossible de lire ce que « { $service } » autorise sur l’ordinateur. Ce qui s’affiche ici pour ce service n’est donc peut-être plus à jour.
       *[other] Impossible de lire ce que « { $service } » autorise sur { $computer }. Ce qui s’affiche ici pour ce service n’est donc peut-être plus à jour.
    }
}

perm_nothing = Rien n’est autorisé sans vous demander d’abord.

perm_on_computer = Modifiez cela sur un ordinateur.

perm_only_on = { $computer ->
    [unnamed] Seulement sur l’ordinateur
   *[other] Seulement sur { $computer }
}

perm_others = Autres

perm_pending = Révocation en attente. L’accès est peut-être encore autorisé.

perm_programs = Programmes

perm_reading = Chargement des autorisations…

perm_refused = Non autorisé

perm_removal_unreadable = Impossible de lire où en est le retrait.

perm_removed_failed = { $computer ->
    [unnamed] Retiré sur l’ordinateur. Impossible de le confirmer sur d’autres ordinateurs. Retirez-le sur chaque ordinateur ci-dessous où il est encore actif.
   *[other] Retiré sur { $computer }. Impossible de le confirmer sur d’autres ordinateurs. Retirez-le sur chaque ordinateur ci-dessous où il est encore actif.
}

perm_removed_everywhere = Retiré sur tous les ordinateurs.

perm_removed_here = { $computer ->
    [unnamed] Retiré sur l’ordinateur.
   *[other] Retiré sur { $computer }.
}

perm_removed_not_confirmed = { $computer ->
    [unnamed] Retiré sur l’ordinateur. Impossible de le confirmer sur d’autres ordinateurs.
   *[other] Retiré sur { $computer }. Impossible de le confirmer sur d’autres ordinateurs.
}

perm_removed_only_here = { $computer ->
    [unnamed] Retiré seulement sur l’ordinateur.
   *[other] Retiré seulement sur { $computer }.
}

perm_removing = { $computer ->
    [unnamed] Retiré sur l’ordinateur. Retrait en cours sur d’autres ordinateurs…
   *[other] Retiré sur { $computer }. Retrait en cours sur d’autres ordinateurs…
}

perm_revoke = Révoquer

perm_revoke_unreadable = Impossible de lire où en est la révocation.

perm_revoked = Révoquée

perm_revoked_everywhere = Révoquée sur tous les ordinateurs.

perm_revoked_everywhere_stopping = Révoquée sur tous les ordinateurs. Le travail qui l’utilisait est en cours d’arrêt.

perm_revoked_failed = { $computer ->
    [unnamed] Révoquée sur l’ordinateur. Impossible de le confirmer sur d’autres ordinateurs. Révoquez l’autorisation sur chaque ordinateur ci-dessous où elle est encore active.
   *[other] Révoquée sur { $computer }. Impossible de le confirmer sur d’autres ordinateurs. Révoquez l’autorisation sur chaque ordinateur ci-dessous où elle est encore active.
}

perm_revoked_here = { $computer ->
    [unnamed] Révoquée sur l’ordinateur.
   *[other] Révoquée sur { $computer }.
}

perm_revoked_not_confirmed = { $computer ->
    [unnamed] Révoquée sur l’ordinateur. Impossible de le confirmer sur d’autres ordinateurs.
   *[other] Révoquée sur { $computer }. Impossible de le confirmer sur d’autres ordinateurs.
}

perm_revoked_only_here = { $computer ->
    [unnamed] Révoquée seulement sur l’ordinateur.
   *[other] Révoquée seulement sur { $computer }.
}

perm_revoked_stopping = Révoquée. Le travail qui l’utilisait est en cours d’arrêt.

perm_revoked_stopping_on = { $computer ->
    [unnamed] Révoquée sur l’ordinateur. Le travail qui l’utilisait est en cours d’arrêt.
   *[other] Révoquée sur { $computer }. Le travail qui l’utilisait est en cours d’arrêt.
}

perm_revoked_stopping_only_on = { $computer ->
    [unnamed] Révoquée seulement sur l’ordinateur. Le travail qui l’utilisait est en cours d’arrêt.
   *[other] Révoquée seulement sur { $computer }. Le travail qui l’utilisait est en cours d’arrêt.
}

perm_revoking = Révocation…

perm_revoking_elsewhere = { $computer ->
    [unnamed] Révoquée sur l’ordinateur. Révocation en cours sur d’autres ordinateurs…
   *[other] Révoquée sur { $computer }. Révocation en cours sur d’autres ordinateurs…
}

perm_says = { $computer } :

perm_search = Rechercher une autorisation

perm_services = Services de CortexKit

perm_sheet_again = Laisser { $fonso } refaire la demande ?

perm_sheet_again_unknown = Laisser un Fonso refaire la demande ?

perm_sheet_older = S’il y existe une autorisation plus ancienne pour cela, { $fonso } peut l’utiliser sans demander.

perm_sheet_older_unknown = S’il y existe une autorisation plus ancienne pour cela, elle s’y applique à nouveau sans vous poser la question.

perm_sheet_again_yes = { $check_by ->
    [icon] Autoriser à nouveau
    [then_verify] Autoriser à nouveau, puis vérifier que c’est vous
   *[other] Autoriser à nouveau avec { WORDS($check_by, -check-method) }
}

perm_sheet_confirm_title = { $count ->
    [1] Confirmer cette autorisation ?
    [many] Confirmer { NUMBER($count) } d’autorisations ?
   *[other] Confirmer ces { NUMBER($count) } autorisations ?
}

perm_sheet_confirm_yes = { $check_by ->
    [icon] Confirmer
    [then_verify] Confirmer, puis vérifier que c’est vous
   *[other] Confirmer avec { WORDS($check_by, -check-method) }
}

perm_sheet_goes_away_all = Ce refus cessera de s’appliquer sur tous vos ordinateurs.

perm_sheet_goes_away_on = Ce refus cessera de s’appliquer sur { $computers }.

perm_sheet_not_signed = { WORDS($device, -this-device-first) } n’a pas pu signer. Rien n’a changé. Réessayez.

perm_sheet_scroll = Faites défiler jusqu’en bas pour pouvoir confirmer

perm_sheet_scroll_again = Faites défiler jusqu’en bas pour autoriser à nouveau

perm_sheet_some = { NUMBER($count) } sur { NUMBER($total) }

perm_sheet_whole_again = Cela forme un tout et ne peut être autorisé à nouveau qu’en bloc.

perm_sheet_whole_confirm = Cela forme un tout et ne peut être confirmé qu’en bloc.

perm_signed_again = Envoyé. Les ordinateurs doivent encore l’appliquer.

perm_signed_confirmed = Autorisation confirmée. { $computer } doit encore l’appliquer.

perm_signed_not_confirmed = { $computer ->
    [unnamed] Impossible de confirmer cette autorisation. Elle reste sans effet sur l’ordinateur.
   *[other] Impossible de confirmer cette autorisation. Elle reste sans effet sur { $computer }.
}

perm_signed_not_known = On ne sait pas si cela est arrivé. Alfonso ne le renverra pas de lui-même.

perm_signed_unsure = On ne sait pas encore si cela est arrivé. Alfonso continue d’essayer.

perm_state_active = Active

perm_state_changing = Modification en cours

perm_state_expired = Expirée

perm_state_not_confirmed = Non confirmée

perm_state_not_there_yet = Pas encore reçu

perm_state_on = { $computer } : { $state }

perm_state_other = État indisponible

perm_state_pending = Retrait en cours

perm_state_queued = En attente de l’ordinateur

perm_state_refused = Refusée

perm_state_removed = Retiré

perm_state_replaced = Remplacée

perm_state_revoking = Révocation en cours

perm_still_allowed = Toujours autorisé sur { $computers } (impossible à joindre).

perm_still_counts = Cette règle reste en vigueur sur { $computers } tant que la modification n’y est pas confirmée.

perm_still_counts_and_another = Cette règle reste en vigueur sur { $computers } et un autre ordinateur tant que la modification n’y est pas confirmée.

perm_still_counts_another = Cette règle reste en vigueur sur un autre ordinateur tant que la modification n’y est pas confirmée.

perm_still_not = Toujours non autorisé sur { $computers }.

perm_still_refused = Toujours non autorisé sur { $computers } (impossible à joindre).

perm_stopped_by = Bloquée par « { $rule } »

perm_stopped_by_other = Bloquée par une autre règle

perm_these_computers = Sur ces ordinateurs

perm_time_over = Sa durée est écoulée

perm_title = Autorisations

perm_unavailable = { $computer } ne peut pas faire cela pour le moment, rien n’a donc été modifié. Réessayez plus tard.

perm_until_worker = Jusqu’à la fin du travail de cet agent auxiliaire

perm_unread = { $service ->
    [unnamed] { $computer ->
        [unnamed] Impossible de lire ce qu’un service sans nom autorise sur l’ordinateur.
       *[other] Impossible de lire ce qu’un service sans nom autorise sur { $computer }.
    }
   *[other] { $computer ->
        [unnamed] Impossible de lire ce que « { $service } » autorise sur l’ordinateur.
       *[other] Impossible de lire ce que « { $service } » autorise sur { $computer }.
    }
}

perm_went_back = { $computer ->
    [unnamed] Les autorisations sur l’ordinateur ont été rétablies dans leur état du { DAY($date) }. Certaines de celles que vous avez révoquées depuis cette date sont peut-être de nouveau actives.
   *[other] Les autorisations sur { $computer } ont été rétablies dans leur état du { DAY($date) }. Certaines de celles que vous avez révoquées depuis cette date sont peut-être de nouveau actives.
}

perm_went_back_dismiss = Masquer

perm_yes_again_all = Autoriser à nouveau sur tous les ordinateurs

perm_yes_again_on = { $computer ->
    [unnamed] Autoriser à nouveau sur l’ordinateur
   *[other] Autoriser à nouveau sur { $computer }
}

perm_yes_again_these = Autoriser à nouveau sur ces ordinateurs

perm_yes_all = Révoquer sur tous les ordinateurs

perm_yes_on = { $computer ->
    [unnamed] Révoquer sur l’ordinateur
   *[other] Révoquer sur { $computer }
}

perm_yes_these = Révoquer sur ces ordinateurs

perm_yours = Les vôtres

state_with_reason = { $state } · { $reason }

the_computer = L’ordinateur
