account_not_confirmed = Le compte nécessaire pour cela n’a pas pu être confirmé à temps.
    .help = Réessayez.
app_request_unusable = L’application a demandé quelque chose que cette version de « { -voice-and-media } » ne sait pas faire.
    .help = Mettez { -cortexkit } et l’application à jour.
bus_unreachable = « { -voice-and-media } » n’arrive pas à joindre « { -message-bus } ».
    .help = Tout continue de fonctionner, mais les dépenses s’afficheront peut-être plus tard.
call_dropped = { $company ->
        [missing] La connexion de cet appel a été perdue.
       *[other] La connexion de cet appel avec { $company } a été perdue.
    }
    .help = Rappelez.
call_model_needs_app_update = Cette version de l’application ne peut pas utiliser le modèle d’appel choisi.
    .help = Mettez l’application à jour ou choisissez un autre modèle d’appel.
call_model_needs_update = Les appels sont désactivés, car cette version de { -cortexkit } ne peut pas utiliser le modèle d’appel choisi.
    .help = Mettez { -cortexkit } à jour ou choisissez le modèle d’appel par défaut.
call_model_not_ready = Le modèle d’appel choisi n’est pas encore prêt.
    .help = Cela prend en général moins d’une minute.
call_over = Cet appel est déjà terminé.
calls_full = Trop d’appels et de dictées sont en cours en même temps.
    .help = Mettez fin à un appel ou à une dictée, puis réessayez.
certificate_untrusted = { $company ->
        [missing] Impossible d’établir une connexion sécurisée à ce fournisseur : l’ordinateur ne fait pas confiance à son certificat.
       *[other] Impossible d’établir une connexion sécurisée à { $company } : l’ordinateur ne fait pas confiance à son certificat.
    }
    .help = Vérifiez la date et l’heure de l’ordinateur. Si votre réseau ou un antivirus inspecte les connexions, son certificat doit faire partie des certificats de confiance de l’ordinateur.
engine_switched_off = { $model ->
        [missing] Un modèle est désactivé pour un jour au maximum, car ses réponses n’ont pas pu être lues.
       *[other] { $model } est désactivé pour un jour au maximum, car ses réponses n’ont pas pu être lues.
    }
    .help = En attendant, choisissez un autre modèle.
file_kind_unusable = Ce modèle ne peut pas utiliser ce type de fichier.
    .help = Choisissez un autre modèle ou enregistrez le fichier dans un autre format.
fonso_cannot_take_calls = { $fonso ->
        [missing] Ce Fonso ne peut pas encore prendre d’appels.
       *[other] { $fonso } ne peut pas encore prendre d’appels.
    }
fonso_has_no_chat = { $fonso ->
        [missing] { $computer ->
            [here] Ce Fonso n’a ici aucune discussion qu’un appel pourrait rejoindre.
            [unnamed] Ce Fonso n’a sur l’ordinateur aucune discussion qu’un appel pourrait rejoindre.
           *[other] Ce Fonso n’a sur { $computer } aucune discussion qu’un appel pourrait rejoindre.
        }
       *[other] { $computer ->
            [here] { $fonso } n’a ici aucune discussion qu’un appel pourrait rejoindre.
            [unnamed] { $fonso } n’a sur l’ordinateur aucune discussion qu’un appel pourrait rejoindre.
           *[other] { $fonso } n’a sur { $computer } aucune discussion qu’un appel pourrait rejoindre.
        }
    }
fonso_not_ready_for_call = { $fonso ->
        [missing] Ce Fonso ne peut pas prendre d’appels en ce moment.
       *[other] { $fonso } ne peut pas prendre d’appels en ce moment.
    }
    .help = Réessayez dans un instant.
internal_fault = « { -voice-and-media } » n’a pas pu le faire à cause d’une erreur de sa part.
    .help = Si cela se reproduit, laissez { -cortexkit } se vérifier lui-même.
key_not_for_this = { $provider ->
        [missing] La clé enregistrée ne peut pas être utilisée pour cela.
       *[other] La clé enregistrée pour { $provider } ne peut pas être utilisée pour cela.
    }
    .help = Enregistrez une nouvelle clé ou choisissez un modèle d’un autre fournisseur.
key_refused = { $company ->
        [missing] Le fournisseur n’accepte pas la clé enregistrée.
       *[other] { $company } n’accepte pas la clé enregistrée.
    }
    .help = Enregistrez une nouvelle clé.
key_spending_limit_reached = La limite de dépenses de cette clé est atteinte.
    .help = { $resets_at ->
        [missing] Augmentez la limite, attendez la prochaine période ou choisissez un modèle d’un autre fournisseur.
       *[other] Augmentez la limite, choisissez un modèle d’un autre fournisseur ou attendez le début de la prochaine période : { $resets_at }.
    }
keys_unreadable = Les clés enregistrées ne peuvent pas être lues en ce moment.
    .help = Si le coffre est verrouillé, déverrouillez-le.
language_unknown_to_model = Ce modèle ne connaît pas la langue.
    .help = Choisissez un autre modèle.
local_engine_busy = « { -local-ai-engine } » est trop occupé pour cela en ce moment.
    .help = Réessayez dans quelques minutes.
local_engine_unavailable = « { -local-ai-engine } » ne peut pas transformer cela en texte en ce moment.
    .help = Vérifiez qu’il est bien lancé ou utilisez un service en ligne pour les messages vocaux.
model_list_unchecked = Il est impossible de vérifier en ce moment si la liste des modèles est encore valable, donc elle n’est pas utilisée.
    .help = Réessayez dans quelques minutes.
model_list_withdrawn = La liste des modèles a été retirée pour vous protéger et n’est plus utilisée.
    .help = Mettez « { -model-catalog } » à jour.
no_model_available = Aucun modèle ne peut s’en charger en ce moment.
    .help = Réessayez plus tard ou choisissez un autre modèle.
no_words_found = Aucune parole n’a été trouvée dans l’enregistrement.
    .help = Parlez plus près du micro, puis réessayez.
not_allowed_here = Cette application n’a pas l’autorisation de faire cela.
out_of_time = Cela a pris plus de temps que permis.
part_unavailable = Une autre partie de { -cortexkit } ne répond pas en ce moment.
    .help = Réessayez dans un instant.
provider_answer_unusable = { $company ->
        [missing] Le fournisseur n’a pas envoyé de résultat utilisable.
       *[other] { $company } n’a pas envoyé de résultat utilisable.
    }
    .help = Cela a peut-être coûté quelque chose. Vous pouvez choisir un autre modèle.
provider_credit_used_up = { $company ->
        [missing] Le compte chez le fournisseur n’a plus de crédit, ou un paiement a échoué.
       *[other] Le compte chez { $company } n’a plus de crédit, ou un paiement a échoué.
    }
    .help = Ajoutez-y du crédit ou choisissez un modèle d’un autre fournisseur.
provider_limit_reached = { $company ->
        [missing] Pour l’instant, le fournisseur n’accepte plus de demandes de ce compte.
       *[other] Pour l’instant, { $company } n’accepte plus de demandes de ce compte.
    }
    .help = Réessayez dans quelques minutes.
provider_refused = { $company ->
        [missing] Le fournisseur a refusé cela.
       *[other] { $company } a refusé cela.
    }
    .help = Modifiez votre demande ou choisissez un autre modèle.
provider_too_slow = { $company ->
        [missing] Le fournisseur a mis trop de temps, donc cela a été arrêté.
       *[other] { $company } a mis trop de temps, donc cela a été arrêté.
    }
    .help = Cela a peut-être coûté quelque chose.
provider_unavailable = { $company ->
        [missing] Le fournisseur n’est pas joignable ou a un problème en ce moment.
       *[other] { $company } n’est pas joignable ou a un problème en ce moment.
    }
    .help = Réessayez dans quelques minutes ou choisissez un modèle d’un autre fournisseur.
proxy_refused = { $company ->
        [missing] Le proxy de votre réseau ne laisse pas passer cette connexion.
       *[other] Le proxy de votre réseau ne laisse pas passer les connexions à { $company }.
    }
    .help = Demandez à la personne qui gère votre réseau de l’autoriser.
proxy_sign_in = { $company ->
        [missing] Le proxy de votre réseau demande de se connecter avec un compte, donc aucune connexion n’est possible.
       *[other] Le proxy de votre réseau demande de se connecter avec un compte, donc { $company } n’est pas joignable.
    }
    .help = Demandez à la personne qui gère votre réseau d’autoriser { -cortexkit } à se connecter sans avoir à s’identifier auprès du proxy.
proxy_unreachable = { $company ->
        [missing] Le proxy de votre réseau ne répond pas, donc aucune connexion n’est possible.
       *[other] Le proxy de votre réseau ne répond pas, donc { $company } n’est pas joignable.
    }
    .help = Vérifiez son adresse dans les réglages réseau de l’ordinateur ou demandez à la personne qui gère votre réseau.
restarted = La fonction « { -voice-and-media } » s’est arrêtée ou a redémarré avant la fin.
result_gone = Ce résultat n’est plus conservé.
    .help = Les résultats sont conservés pendant un jour.
routing_unavailable = « { -ai-model-routing } » ne répond pas, donc aucun modèle n’a pu être choisi.
    .help = Réessayez dans un instant.
speech_model_missing = { $model ->
        [missing] Le modèle qui transforme les messages vocaux en texte n’est plus installé.
       *[other] { $model }, le modèle qui transforme les messages vocaux en texte, n’est plus installé.
    }
    .help = Téléchargez-le à nouveau ou choisissez-en un autre.
spending_approval_open = Cette demande dépasserait l’une de vos limites de dépenses. Elle attend votre approbation.
    .help = Répondez d’abord à la question, puis refaites votre demande.
spending_limit_reached = L’une de vos limites de dépenses est atteinte.
    .help = { $resets_at ->
        [missing] Augmentez la limite ou attendez la prochaine période.
       *[other] Augmentez la limite ou attendez le début de la prochaine période : { $resets_at }.
    }
spending_not_checked = Vos limites de dépenses n’ont pas pu être vérifiées.
    .help = Réessayez dans un instant.
spending_refused = « { -spending-tracker } » n’a pas autorisé cela.
    .help = Vérifiez vos limites de dépenses.
spending_total_unknown = On ne sait pas en ce moment combien vos autres ordinateurs ont dépensé, donc votre limite ne peut pas être vérifiée.
    .help = Réessayez quand vos autres ordinateurs seront connectés.
spending_unsettled = « { -spending-tracker } » additionne encore ce que vous avez dépensé jusqu’ici. Vos limites ne peuvent donc pas encore être vérifiées.
    .help = Réessayez dans un instant.
starting = « { -voice-and-media } » démarre.
    .help = Réessayez dans un instant.
stays_on_devices = { $kind ->
        [missing] D’après vos réglages de confidentialité, cela reste sur vos propres appareils.
        [voice_message] D’après vos réglages de confidentialité, les messages vocaux restent sur vos propres appareils.
        [dictation] D’après vos réglages de confidentialité, les dictées restent sur vos propres appareils.
        [speech] D’après vos réglages de confidentialité, les textes à lire à voix haute restent sur vos propres appareils.
        [image] D’après vos réglages de confidentialité, vos demandes d’images restent sur vos propres appareils.
        [video] D’après vos réglages de confidentialité, vos demandes de vidéos restent sur vos propres appareils.
       *[other] D’après vos réglages de confidentialité, cela reste sur vos propres appareils.
    }
    .help = Pour utiliser un service en ligne, modifiez ce réglage.
too_large_for_model = C’est trop volumineux ou trop long pour ce modèle.
    .help = Choisissez un autre modèle ou divisez le contenu.
too_many_waiting = Trop de demandes sont en attente.
    .help = Réessayez dans quelques minutes.
upload_incomplete = L’enregistrement ou le fichier n’est pas arrivé en entier.
    .help = Envoyez-le à nouveau.
