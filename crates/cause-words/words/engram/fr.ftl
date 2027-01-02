account_changed = { $computer ->
        [here] Cet ordinateur n’appartient plus au compte où se trouvent ses sauvegardes. Il a donc cessé d’en faire. Les sauvegardes précédentes restent dans ce compte.
        [unnamed] L’ordinateur concerné n’appartient plus au compte où se trouvent ses sauvegardes. Il a donc cessé d’en faire. Les sauvegardes précédentes restent dans ce compte.
       *[other] { $computer } n’appartient plus au compte où se trouvent ses sauvegardes et a donc cessé d’en faire. Les sauvegardes précédentes restent dans ce compte.
    }
    .short = Sauvegarde arrêtée : compte quitté
    .help = Activez la sauvegarde dans le compte auquel l’ordinateur appartient maintenant. S’il n’appartient à aucun compte, ajoutez-le d’abord à un compte.

account_gone = { $computer ->
        [here] Le compte de sauvegarde et ses copies dans le cloud ont été supprimés. Cet ordinateur ne fait plus de sauvegardes.
        [unnamed] Le compte de sauvegarde et ses copies dans le cloud ont été supprimés. L’ordinateur concerné ne fait plus de sauvegardes.
       *[other] Le compte de sauvegarde et ses copies dans le cloud ont été supprimés. { $computer } ne fait plus de sauvegardes.
    }
    .short = Compte et copies dans le cloud supprimés
    .help = Ne supprimez pas vos fichiers d’origine. Configurez de nouveau les sauvegardes pour protéger les nouvelles modifications.

account_not_confirmed = { $computer ->
        [here] Cet ordinateur est de retour dans le compte où se trouvent ses sauvegardes, mais ce compte ne lui permet pas encore de sauvegarder.
        [unnamed] L’ordinateur concerné est de retour dans le compte où se trouvent ses sauvegardes, mais ce compte ne lui permet pas encore de sauvegarder.
       *[other] { $computer } est de retour dans le compte où se trouvent ses sauvegardes, mais ce compte ne lui permet pas encore de sauvegarder.
    }
    .short = Pas encore autorisé à sauvegarder
    .help = Si l’ordinateur attend une approbation, approuvez-le depuis un autre ordinateur ou un téléphone du même compte.

account_removal_unclear = Plusieurs ordinateurs de cette sauvegarde correspondent à un ordinateur retiré de votre compte.
    .help = Vérifiez vos ordinateurs et retirez le bon de la sauvegarde.

archive_cleanup_pending = Une tâche sur une archive a été interrompue. L’ordinateur n’a pas fini le nettoyage.
    .short = Nettoyage de l’archive non terminé
    .help = L’ordinateur réessaiera. Ne supprimez ni ne déplacez les fichiers d’archive.

archive_in_use = L’archive est en cours d’utilisation.
    .help = Attendez que l’autre tâche se termine.

archive_not_found = L’archive n’est pas disponible.
    .help = Vérifiez si le fichier d’archive est toujours sur l’ordinateur.

archive_protection_unavailable = La protection demandée pour cette archive n’est pas disponible.

archive_ticket_unknown = Le mot de passe de cette archive doit être confirmé à nouveau.
    .help = Saisissez à nouveau le mot de passe.

archive_unreadable = L’archive n’a pas pu être ouverte.
    .help = Ne supprimez pas le fichier. Vérifiez que vous utilisez le bon compte ou le bon mot de passe.

backup_cleanup_halted = Le nettoyage automatique s’est arrêté pour protéger les données sauvegardées. L’espace de stockage dans le cloud risque de se remplir.
    .short = Nettoyage automatique arrêté
    .help = Vérifiez l’espace disponible et contactez l’assistance avant de supprimer quoi que ce soit.

backup_exclusion_refused = L’ordinateur n’a pas pu appliquer une règle indiquant quoi exclure de la sauvegarde.
    .short = Une règle de sauvegarde n’a pas été appliquée
    .help = Vérifiez les règles de sauvegarde pour les données concernées.

backup_files_left_out = { $computer ->
        [here] Certains fichiers n’ont pas été sauvegardés. Leur contenu le plus récent se trouve peut-être uniquement sur cet ordinateur.
        [unnamed] Certains fichiers n’ont pas été sauvegardés. Leur contenu le plus récent se trouve peut-être uniquement sur l’ordinateur concerné.
       *[other] Certains fichiers n’ont pas été sauvegardés. Leur contenu le plus récent se trouve peut-être uniquement sur { $computer }.
    }
    .short = Certains fichiers n’ont pas été sauvegardés
    .help = Vérifiez les fichiers concernés avant de supprimer les originaux.

backup_journal_large = La liste des fichiers et des modifications de cette sauvegarde approche de sa taille maximale.
    .short = Liste de sauvegarde proche de sa taille maximale
    .help = Vérifiez les éléments à sauvegarder avant d’ajouter d’autres dossiers.

backup_list_rejected = Une partie de { -cortexkit } a fourni une liste inutilisable pour la sauvegarde. Des modifications récentes peuvent manquer.
    .short = Une liste de sauvegarde était inutilisable
    .help = Vérifiez la partie concernée et sa liste avant de vous fier à cette sauvegarde.

backup_list_write_failed = L’ordinateur n’a pas pu enregistrer sa liste de sauvegarde.
    .help = Vérifiez qu’il reste de l’espace sur le disque et que vous pouvez y écrire.

backup_not_ready = Une partie de la sauvegarde n’était pas prête.
    .help = Vérifiez quelles données ont été incluses avant de vous fier à cette sauvegarde.

backup_project_over_limit = La sauvegarde a atteint le nombre maximal d’éléments qu’elle peut contenir. Des fichiers du projet peuvent manquer ou ne pas être à jour.
    .short = Sauvegarde du projet à la limite
    .help = Ne supprimez pas les originaux et réduisez la sélection avant la prochaine sauvegarde.

backup_project_skipped = Un dossier de projet n’a pas pu être inclus dans cette sauvegarde.
    .short = Un dossier de projet n’a pas été sauvegardé
    .help = Vérifiez que le dossier est accessible et que l’ordinateur peut lire sa liste de sauvegarde.

backup_retired_cache_kept = « { -backup-and-restore } » n’a pas pu supprimer un ancien cache.
    .short = Impossible de supprimer un ancien cache
    .help = Avant de déplacer quoi que ce soit, vérifiez l’emplacement du cache dans les détails de l’avertissement.

backup_source_missing = { $computer ->
        [here] Des données sauvegardées auparavant n’ont pas été retrouvées sur cet ordinateur.
        [unnamed] Des données sauvegardées auparavant n’ont pas été retrouvées sur l’ordinateur concerné.
       *[other] Des données sauvegardées auparavant n’ont pas été retrouvées sur { $computer }.
    }
    .short = Données à sauvegarder introuvables
    .help = Vérifiez si les fichiers ont été déplacés ou si le disque a été débranché.

backup_verification_failed = La vérification de la sauvegarde dans le cloud a révélé un problème. Certains fichiers pourraient ne pas pouvoir en être restaurés.
    .short = Un problème a été détecté dans la sauvegarde
    .help = Ne supprimez ni les originaux ni les sauvegardes précédentes. Vérifiez un autre point de restauration avant de vous fier à celui-ci.

backup_verification_inconclusive = La dernière vérification n’a pas permis de savoir si les données de sauvegarde étaient intactes.
    .short = Vérification de la sauvegarde non concluante
    .help = Ne supprimez pas vos autres copies. Vérifiez à nouveau la sauvegarde quand le cloud sera accessible.

backup_verification_unknown = Le résultat de la dernière vérification de la sauvegarde n’a pas pu être lu.
    .short = Résultat de la vérification illisible
    .help = Ne supprimez pas les originaux et vérifiez à nouveau la sauvegarde.

busy = L’ordinateur ne peut pas traiter cette demande de sauvegarde pour le moment.
    .help = Vérifiez si une autre tâche est en cours. Si le problème persiste, vérifiez le service.

caller_forbidden = Cette application n’est pas autorisée à le faire.

capture_halted = { $computer ->
        [here] Cet ordinateur ne fait plus de nouvelles sauvegardes.
        [unnamed] L’ordinateur concerné ne fait plus de nouvelles sauvegardes.
       *[other] { $computer } ne fait plus de nouvelles sauvegardes.
    }
    .help = Vérifiez s’il y a des envois en attente ou des échecs de sauvegarde. Réglez le problème avant de lancer une autre sauvegarde.

capture_repeated_failures = { $failures ->
        [missing] { $first_failure ->
            [missing] Les sauvegardes automatiques se sont arrêtées après plusieurs échecs de suite.
           *[other] Les sauvegardes automatiques se sont arrêtées après plusieurs échecs de suite. Premier échec : { $first_failure }.
        }
        [0] { $first_failure ->
            [missing] Les sauvegardes automatiques se sont arrêtées après plusieurs échecs de suite.
           *[other] Les sauvegardes automatiques se sont arrêtées après plusieurs échecs de suite. Premier échec : { $first_failure }.
        }
        [1] { $first_failure ->
            [missing] Les sauvegardes automatiques se sont arrêtées après un échec.
           *[other] Les sauvegardes automatiques se sont arrêtées après un échec. Premier échec : { $first_failure }.
        }
        [many] { $first_failure ->
            [missing] Les sauvegardes automatiques se sont arrêtées après { $failures } d’échecs de suite.
           *[other] Les sauvegardes automatiques se sont arrêtées après { $failures } d’échecs de suite. Premier échec : { $first_failure }.
        }
       *[other] { $first_failure ->
            [missing] Les sauvegardes automatiques se sont arrêtées après { $failures } échecs de suite.
           *[other] Les sauvegardes automatiques se sont arrêtées après { $failures } échecs de suite. Premier échec : { $first_failure }.
        }
    }
    .short = Sauvegardes automatiques arrêtées après des échecs
    .help = Vérifiez la dernière erreur de sauvegarde. Réglez le problème, puis lancez une sauvegarde pour vérifier qu’il est résolu.

capture_waiting_for_uploads = { $computer ->
        [here] { $waiting ->
            [missing] Cet ordinateur ne fait plus de nouvelles sauvegardes car des sauvegardes précédentes attendent d’être envoyées.
            [0] Cet ordinateur ne fait plus de nouvelles sauvegardes car des sauvegardes précédentes attendent d’être envoyées.
            [1] Cet ordinateur ne fait plus de nouvelles sauvegardes car une sauvegarde précédente attend d’être envoyée.
            [many] Cet ordinateur ne fait plus de nouvelles sauvegardes car { $waiting } de sauvegardes précédentes attendent d’être envoyées.
           *[other] Cet ordinateur ne fait plus de nouvelles sauvegardes car { $waiting } sauvegardes précédentes attendent d’être envoyées.
        }
        [unnamed] { $waiting ->
            [missing] L’ordinateur concerné ne fait plus de nouvelles sauvegardes car des sauvegardes précédentes attendent d’être envoyées.
            [0] L’ordinateur concerné ne fait plus de nouvelles sauvegardes car des sauvegardes précédentes attendent d’être envoyées.
            [1] L’ordinateur concerné ne fait plus de nouvelles sauvegardes car une sauvegarde précédente attend d’être envoyée.
            [many] L’ordinateur concerné ne fait plus de nouvelles sauvegardes car { $waiting } de sauvegardes précédentes attendent d’être envoyées.
           *[other] L’ordinateur concerné ne fait plus de nouvelles sauvegardes car { $waiting } sauvegardes précédentes attendent d’être envoyées.
        }
       *[other] { $waiting ->
            [missing] { $computer } ne fait plus de nouvelles sauvegardes car des sauvegardes précédentes attendent d’être envoyées.
            [0] { $computer } ne fait plus de nouvelles sauvegardes car des sauvegardes précédentes attendent d’être envoyées.
            [1] { $computer } ne fait plus de nouvelles sauvegardes car une sauvegarde précédente attend d’être envoyée.
            [many] { $computer } ne fait plus de nouvelles sauvegardes car { $waiting } de sauvegardes précédentes attendent d’être envoyées.
           *[other] { $computer } ne fait plus de nouvelles sauvegardes car { $waiting } sauvegardes précédentes attendent d’être envoyées.
        }
    }
    .short = Les envois en attente bloquent les nouvelles sauvegardes
    .help = Vérifiez la connexion et la limite de stockage. Les sauvegardes automatiques peuvent reprendre quand une place se libère dans la file d’attente.

clock_wrong = L’heure de l’ordinateur est incorrecte. Il ne peut donc pas utiliser la sauvegarde dans le cloud.
    .short = Heure incorrecte : sauvegarde dans le cloud bloquée
    .help = Activez le réglage automatique de la date et de l’heure.

cloud_purged = { $computer ->
        [here] Ces sauvegardes dans le cloud ont été supprimées. Les fichiers qui restent sur cet ordinateur ne constituent pas une sauvegarde complète.
        [unnamed] Ces sauvegardes dans le cloud ont été supprimées. Les fichiers qui restent sur l’ordinateur concerné ne constituent pas une sauvegarde complète.
       *[other] Ces sauvegardes dans le cloud ont été supprimées. Les fichiers qui restent sur { $computer } ne constituent pas une sauvegarde complète.
    }
    .short = Sauvegardes dans le cloud supprimées, pas de copie complète sur le disque
    .help = Ne supprimez ni vos fichiers d’origine ni les copies que vous avez exportées.

cloud_read_error = L’ordinateur n’a pas pu lire une partie de la sauvegarde dans le cloud. À lui seul, cela ne veut pas dire qu’elle est endommagée.
    .short = Impossible de lire une partie de la sauvegarde dans le cloud
    .help = Vérifiez la connexion et l’accès à la sauvegarde.

cloud_unavailable = Le service de sauvegarde était inaccessible ou n’a pas pu répondre.

cloud_unreachable = L’ordinateur n’a pas pu joindre le service de sauvegarde.

control_chain_full = Impossible d’ajouter un autre ordinateur à ce compte : sa liste de modifications est pleine. Votre sauvegarde n’est pas touchée.
    .help = Écrivez à help@cortexkit.io depuis l’adresse e-mail de votre compte pour demander plus de place dans la liste.

export_cloud_not_configured = { $computer ->
        [here] Cet ordinateur n’est pas configuré pour exporter des sauvegardes depuis le cloud.
        [unnamed] L’ordinateur concerné n’est pas configuré pour exporter des sauvegardes depuis le cloud.
       *[other] { $computer } n’est pas configuré pour exporter des sauvegardes depuis le cloud.
    }

export_failed = L’exportation a échoué. Les fichiers à l’emplacement de destination sont peut-être incomplets.
    .short = Exportation échouée, fichiers peut-être incomplets
    .help = Ne supprimez pas la sauvegarde d’origine. Vérifiez la destination avant de relancer l’exportation.

export_incomplete = Il manque des fichiers dans la sauvegarde exportée.
    .help = Ne vous fiez pas à cette copie. Ne supprimez pas la sauvegarde d’origine.

internal_error = « { -backup-and-restore } » a rencontré une erreur.

interrupted_by_restart = Un redémarrage a interrompu la tâche.
    .help = Vérifiez ce qui se trouve déjà à l’emplacement de destination avant de réessayer.

invalid_request = La demande de sauvegarde n’a pas pu être utilisée.

job_cancelled = La tâche a été annulée.

key_change_needs_person = Tant que les clés n’ont pas changé, l’ordinateur retiré pourrait encore lire les nouvelles sauvegardes s’il parvient à y accéder.
    .short = Votre intervention est nécessaire pour changer les clés
    .help = { $computer_name ->
        [missing] Retirez encore une fois des sauvegardes l’ordinateur déjà retiré pour terminer le changement de clés.
       *[other] Retirez à nouveau { $computer_name } des sauvegardes pour terminer le changement de clés.
    }

key_change_owed = Tant que les clés n’ont pas changé, l’ordinateur retiré pourrait encore lire les nouvelles sauvegardes s’il parvient à y accéder.
    .short = Changement des clés de sauvegarde en attente
    .help = Les ordinateurs restants tenteront de terminer automatiquement le changement de clés.

keys_missing = { $computer ->
        [here] Le coffre n’a pas trouvé les clés de sauvegarde de cet ordinateur. Cela ne veut pas dire que les copies dans le cloud ont été supprimées.
        [unnamed] Le coffre n’a pas trouvé les clés de sauvegarde de l’ordinateur concerné. Cela ne veut pas dire que les copies dans le cloud ont été supprimées.
       *[other] Le coffre n’a pas trouvé les clés de sauvegarde de { $computer }. Cela ne veut pas dire que les copies dans le cloud ont été supprimées.
    }
    .short = Clés de sauvegarde introuvables
    .help = Si les clés restent introuvables, utilisez un autre ordinateur inclus dans les sauvegardes ou votre clé de récupération. Ne supprimez pas la sauvegarde.

keys_out_of_date = { $computer ->
        [here] Cet ordinateur a besoin de clés à jour pour faire de nouvelles sauvegardes. Il ne peut pas ouvrir les sauvegardes qui nécessitent les clés manquantes.
        [unnamed] L’ordinateur concerné a besoin de clés à jour pour faire de nouvelles sauvegardes. Il ne peut pas ouvrir les sauvegardes qui nécessitent les clés manquantes.
       *[other] { $computer } a besoin de clés à jour pour faire de nouvelles sauvegardes. Il ne peut pas ouvrir les sauvegardes qui nécessitent les clés manquantes.
    }
    .short = Des clés à jour sont nécessaires pour les nouvelles sauvegardes
    .help = Connectez un autre ordinateur associé qui a les clés à jour. Les ordinateurs demandent les clés automatiquement.

keys_unavailable = L’ordinateur n’a pas pu obtenir les clés de sauvegarde auprès du coffre. Les tâches qui en ont besoin doivent attendre.
    .short = En attente des clés de sauvegarde du coffre
    .help = Vérifiez que le coffre est en service et déverrouillé. L’ordinateur vérifiera à nouveau de lui-même.

keystore_unreadable = { $computer ->
        [here] Cet ordinateur ne peut pas lire ses réglages de sauvegarde. Les copies dans le cloud sont peut-être toujours accessibles depuis un autre ordinateur.
        [unnamed] L’ordinateur concerné ne peut pas lire ses réglages de sauvegarde. Les copies dans le cloud sont peut-être toujours accessibles depuis un autre ordinateur.
       *[other] { $computer } ne peut pas lire ses réglages de sauvegarde. Les copies dans le cloud sont peut-être toujours accessibles depuis un autre ordinateur.
    }
    .short = Réglages de sauvegarde illisibles
    .help = Ne supprimez pas les fichiers de sauvegarde. Vérifiez que l’ordinateur peut lire son disque.

keystore_vault_conflict = { $computer ->
        [here] Les clés du coffre ne correspondent pas aux réglages de sauvegarde de cet ordinateur. Elles ne peuvent pas être utilisées avec ces réglages.
        [unnamed] Les clés du coffre ne correspondent pas aux réglages de sauvegarde de l’ordinateur concerné. Elles ne peuvent pas être utilisées avec ces réglages.
       *[other] Les clés du coffre ne correspondent pas aux réglages de sauvegarde de { $computer }. Elles ne peuvent pas être utilisées avec ces réglages.
    }
    .short = Clés et réglages de sauvegarde incompatibles
    .help = Ne supprimez aucune des deux copies. Vérifiez si le coffre ou les réglages de sauvegarde ont été restaurés depuis un autre ordinateur.

local_read_error = L’ordinateur n’a pas pu lire certains fichiers de sa sauvegarde locale.
    .short = Certains fichiers de sauvegarde sur le disque sont illisibles
    .help = Vérifiez le disque et ne supprimez pas les fichiers d’origine.

network_metered = Les envois automatiques sont en attente, car cette connexion est peut-être facturée selon le volume de données utilisé.
    .short = Envois en attente : les données sont peut-être payantes
    .help = Utilisez un autre réseau ou autorisez les envois sur les réseaux qui peuvent être facturés selon le volume de données.

no_backup = Ce compte n’a aucune sauvegarde dans le cloud.
    .help = Vérifiez que vous êtes connecté au compte dont vous voulez restaurer la sauvegarde.

not_enough_disk_space = { $computer ->
        [here] Il n’y a pas assez de place sur cet ordinateur pour faire la sauvegarde.
        [unnamed] Il n’y a pas assez de place sur l’ordinateur concerné pour faire la sauvegarde.
       *[other] Il n’y a pas assez de place sur { $computer } pour faire la sauvegarde.
    }
    .short = Pas assez de place pour la sauvegarde
    .help = { $free ->
        [missing] { $needed ->
            [missing] Libérez de l’espace sur le disque. Les sauvegardes automatiques seront retentées.
           *[other] La sauvegarde nécessite environ { $needed }. Libérez de l’espace sur le disque. Les sauvegardes automatiques seront retentées.
        }
       *[other] { $needed ->
            [missing] Espace libre : { $free }. Libérez de l’espace sur le disque. Les sauvegardes automatiques seront retentées.
           *[other] Espace libre : { $free }. La sauvegarde nécessite environ { $needed }. Libérez de l’espace sur le disque. Les sauvegardes automatiques seront retentées.
        }
    }

not_enrolled = { $computer ->
        [here] Cet ordinateur ne fait pas partie de la sauvegarde demandée.
        [unnamed] L’ordinateur concerné ne fait pas partie de la sauvegarde demandée.
       *[other] { $computer } ne fait pas partie de la sauvegarde demandée.
    }
    .help = Vérifiez quel compte et quel ordinateur vous avez sélectionnés.

not_in_backup = { $computer ->
        [here] Cet ordinateur a été retiré de vos sauvegardes.
        [unnamed] L’ordinateur concerné a été retiré de vos sauvegardes.
       *[other] { $computer } a été retiré de vos sauvegardes.
    }

object_corrupt = Une partie de la sauvegarde est endommagée ou ne correspond pas aux données attendues.
    .short = Sauvegarde en partie endommagée ou différente des données attendues
    .help = Ne supprimez pas les originaux et essayez un autre point de restauration.

objects_unavailable = Une partie des données nécessaires à cette sauvegarde n’est pas disponible.
    .short = Certaines données de sauvegarde sont indisponibles
    .help = Ne supprimez pas les fichiers d’origine et essayez un autre point de restauration.

operator_carrier_required = Seule une application de confiance peut faire cette demande.

operator_declined = La demande n’a pas été approuvée.

operator_presence_unavailable = L’ordinateur n’a pas pu confirmer que c’était vous.
    .help = Vérifiez que vous pouvez répondre à la demande de vérification sur l’ordinateur.

publish_cloud_not_configured = { $computer ->
        [here] Cet ordinateur n’est pas configuré pour la sauvegarde dans le cloud.
        [unnamed] L’ordinateur concerné n’est pas configuré pour la sauvegarde dans le cloud.
       *[other] { $computer } n’est pas configuré pour la sauvegarde dans le cloud.
    }

publish_cloud_purged = { $computer ->
        [here] Les sauvegardes dans le cloud ont été supprimées. Cet ordinateur ne peut rien y ajouter.
        [unnamed] Les sauvegardes dans le cloud ont été supprimées. L’ordinateur concerné ne peut rien y ajouter.
       *[other] Les sauvegardes dans le cloud ont été supprimées. { $computer } ne peut rien y ajouter.
    }
    .short = Sauvegardes dans le cloud supprimées, aucun ajout possible
    .help = Ne supprimez pas vos fichiers d’origine et configurez de nouveau les sauvegardes.

publish_device_not_enrolled = { $computer ->
        [here] Cet ordinateur ne figure plus dans la liste des ordinateurs à sauvegarder dans le cloud.
        [unnamed] L’ordinateur concerné ne figure plus dans la liste des ordinateurs à sauvegarder dans le cloud.
       *[other] { $computer } ne figure plus dans la liste des ordinateurs à sauvegarder dans le cloud.
    }

publish_stale = { $computer ->
        [here] { $last_upload ->
            [missing] Cet ordinateur n’a pas confirmé de sauvegarde récente dans le cloud. Les modifications récentes se trouvent peut-être uniquement sur cet ordinateur.
           *[other] Cet ordinateur n’a pas confirmé de sauvegarde récente dans le cloud. Les modifications récentes se trouvent peut-être uniquement sur cet ordinateur. Dernier envoi complet confirmé : { $last_upload }.
        }
        [unnamed] { $last_upload ->
            [missing] L’ordinateur concerné n’a pas confirmé de sauvegarde récente dans le cloud. Les modifications récentes se trouvent peut-être uniquement sur cet ordinateur.
           *[other] L’ordinateur concerné n’a pas confirmé de sauvegarde récente dans le cloud. Les modifications récentes se trouvent peut-être uniquement sur cet ordinateur. Dernier envoi complet confirmé : { $last_upload }.
        }
       *[other] { $last_upload ->
            [missing] { $computer } n’a pas confirmé de sauvegarde récente dans le cloud. Les modifications récentes ne se trouvent peut-être que là.
           *[other] { $computer } n’a pas confirmé de sauvegarde récente dans le cloud. Les modifications récentes ne se trouvent peut-être que là. Dernier envoi complet confirmé : { $last_upload }.
        }
    }
    .short = Aucune sauvegarde récente confirmée dans le cloud
    .help = Vérifiez la connexion, les envois en pause et l’espace disponible dans le cloud.

publish_storage_ceiling_exceeded = L’envoi dépasserait votre limite de stockage dans le cloud. Cette nouvelle sauvegarde n’est pas dans le cloud.
    .short = Sauvegarde non envoyée à cause de la limite de stockage
    .help = { $computer ->
        [here] Relevez la limite ou libérez de l’espace dans le cloud. Ne supprimez pas les fichiers de cet ordinateur.
        [unnamed] Relevez la limite ou libérez de l’espace dans le cloud. Ne supprimez pas les fichiers de l’ordinateur concerné.
       *[other] Relevez la limite ou libérez de l’espace dans le cloud. Ne supprimez pas les fichiers de { $computer }.
    }

quota_above_account_limit = { $maximum ->
        [missing] La nouvelle limite de stockage dépasse le maximum actuellement autorisé par compte.
       *[other] Pour le moment, le maximum par compte est de { $maximum }. La nouvelle limite de stockage est plus élevée.
    }
    .help = Choisissez une limite plus basse. S’il vous faut plus d’espace, écrivez à help@cortexkit.io.

quota_below_used = La nouvelle limite de stockage est inférieure à l’espace déjà utilisé.

recovery_lock_wrong = Les informations enregistrées pour votre clé de récupération dans la sauvegarde dans le cloud ne vous appartiennent pas. Quelqu’un contrôle peut-être l’un de vos ordinateurs.
    .help = Vérifiez les ordinateurs de votre sauvegarde et retirez ceux que vous ne connaissez pas.

recovery_key_none = Cet ordinateur n’a pas de clé de récupération. S’il est perdu, ses sessions et ses clés enregistrées ne pourront pas être récupérées depuis la sauvegarde.
    .help = Récupérez votre clé de récupération depuis un autre ordinateur ou saisissez-la ici.

recovery_key_wrong = La clé de récupération n’a pas ouvert cette sauvegarde.
    .help = Vérifiez que la clé correspond à cette sauvegarde.

restore_database_check_problem = Une base de données était endommagée ou n’a pas pu être vérifiée.
    .help = Ne supprimez pas l’original et vérifiez le résultat de la restauration.

restore_database_damaged_as_is = { $module ->
        [missing] Une base de données a été restaurée en l’état. Elle était déjà endommagée au moment de la sauvegarde.
       *[other] La base de données de « { $module } » a été restaurée en l’état. Elle était déjà endommagée au moment de la sauvegarde.
    }
    .short = Base de données endommagée restaurée en l’état
    .help = Ne supprimez aucune autre copie avant d’avoir vérifié les données restaurées.

restore_database_unchecked = { $module ->
        [missing] Une base de données n’a pas été restaurée. Il n’a pas été possible de vérifier si elle était endommagée.
       *[other] La base de données de « { $module } » n’a pas été restaurée. Il n’a pas été possible de vérifier si elle était endommagée.
    }
    .short = Base de données non vérifiée, non restaurée
    .help = Ne supprimez pas l’original et vérifiez un autre point de restauration.

restore_database_unchecked_as_is = { $module ->
        [missing] Une base de données a été restaurée, mais il n’a pas été possible de vérifier si elle était endommagée.
       *[other] La base de données de « { $module } » a été restaurée, mais il n’a pas été possible de vérifier si elle était endommagée.
    }
    .short = Base de données restaurée sans vérification
    .help = Vérifiez les données restaurées avant de supprimer d’autres copies.

restore_failed = La restauration a échoué. Certains fichiers sont peut-être déjà à leur emplacement de destination.
    .short = Restauration échouée, des fichiers sont peut-être en place
    .help = Vérifiez la destination avant de réessayer. Ne supprimez ni les fichiers d’origine ni les copies récupérées.

restore_from_another_machine = Cette sauvegarde a été faite sur un autre ordinateur.

restore_installing = La restauration met déjà les fichiers en place et ne peut plus être annulée.
    .short = Fichiers en cours de restauration, annulation impossible
    .help = Attendez qu’elle se termine avant de vérifier les fichiers.

restore_journal_failed = L’ordinateur n’a pas pu enregistrer les étapes de restauration terminées.
    .short = Étapes de restauration terminées non enregistrées
    .help = Vérifiez la destination et ne supprimez ni les anciennes ni les nouvelles copies tant que vous ne savez pas quels fichiers sont complets.

restore_origin_unknown = Il n’a pas été possible de déterminer quel ordinateur a fait cette sauvegarde.
    .short = Ordinateur d’origine de la sauvegarde inconnu

restore_paths_unmatched = Rien dans votre sélection ne correspond au contenu de cette sauvegarde.
    .help = Vérifiez la date de la sauvegarde et sélectionnez à nouveau les fichiers.

restore_pin_failed = L’ordinateur n’a pas pu maintenir cette sauvegarde accessible pour la restauration.
    .short = Sauvegarde non maintenue à disposition pour la restauration
    .help = Vérifiez que le point de restauration existe toujours et que le cloud est accessible.

restore_plan_changed = Les fichiers ne correspondent plus à l’aperçu de la restauration.
    .help = Vérifiez à nouveau les changements.

restore_point_changed = Le point de restauration sélectionné a changé.
    .help = Vérifiez la liste actuelle avant de choisir à nouveau.

restore_point_deleted = Ce point de restauration a été supprimé.
    .help = Choisissez un autre point de restauration.

restore_point_holds_last_copy = Ce point de restauration protège la dernière sauvegarde de certaines données.
    .short = Le point de restauration protège une dernière sauvegarde
    .help = Vérifiez quelles copies il protège avant de décider quoi supprimer.

restore_point_in_use = Ce point de restauration est en cours d’utilisation.
    .help = Attendez que l’autre tâche se termine.

restore_point_is_newest = Le point de restauration le plus récent est protégé contre la suppression.

restore_prepared_content_changed = Les fichiers mis de côté pour la restauration ont changé avant leur mise en place.
    .short = Fichiers modifiés avant leur mise en place
    .help = Vérifiez la destination avant de lancer une nouvelle restauration.

restore_prepared_expectation_missing = L’ordinateur n’a pas les informations nécessaires pour vérifier les fichiers mis de côté pour cette restauration.
    .short = Informations manquantes pour vérifier les fichiers à restaurer
    .help = Ne supprimez pas les originaux et choisissez à nouveau le point de restauration.

restore_recovery_pending = L’ordinateur ne peut pas terminer ni annuler sans risque une restauration précédente.
    .short = Impossible de terminer ou d’annuler sans risque une restauration précédente
    .help = Ne supprimez aucune copie. Vérifiez les fichiers de la restauration précédente avant de remplacer quoi que ce soit.

restore_target_unsafe = La restauration ne peut pas se faire sans risque à l’emplacement choisi.
    .help = Choisissez un autre dossier.

restored_database_damaged = { $module ->
        [missing] Une base de données n’a pas été restaurée. Elle était déjà endommagée au moment de la sauvegarde.
       *[other] La base de données de « { $module } » n’a pas été restaurée. Elle était déjà endommagée au moment de la sauvegarde.
    }
    .short = Base de données endommagée, non restaurée
    .help = Ne supprimez pas l’original et essayez un autre point de restauration.

store_damaged = La base de données de « Sauvegarde et restauration » est endommagée. Les nouvelles sauvegardes s’arrêtent donc ou risquent d’échouer. Celles qui sont déjà dans le cloud ne sont pas touchées.
    .short = Base de données des sauvegardes endommagée
    .help = Elle peut être réparée.

target_in_use = Un autre programme utilise l’emplacement de destination de la restauration.
    .help = Fermez le programme ou choisissez un autre dossier.

target_unsupported_reparse_point = La destination de la restauration contient un lien qui ne peut pas être utilisé sans risque.
    .short = Le lien à l’emplacement choisi ne peut pas être utilisé sans risque
    .help = Choisissez un dossier sans liens.

unknown_job = L’ordinateur n’a aucune trace de cette tâche.

update_required = Une mise à jour est nécessaire pour continuer.
    .help = Recherchez les mises à jour.

upload_paused_by_person = L’envoi s’est arrêté parce que les sauvegardes ont été mises en pause.
    .help = Reprenez les sauvegardes ou attendez la fin de la pause.

upload_stepped_aside = L’envoi s’est arrêté temporairement. Cela ne supprime pas les sauvegardes déjà présentes dans le cloud.
    .short = Envoi temporairement arrêté
    .help = Vérifiez si les envois sont en pause ou si le réseau peut être facturé selon le volume de données. L’envoi pourra reprendre une fois le blocage levé.

upload_yielded = L’envoi s’est mis en pause pour laisser une autre demande se terminer.
    .help = L’envoi reprendra automatiquement.

waiting_backup_not_uploaded = { $computer ->
        [here] Sur cet ordinateur, une sauvegarde précédente attend d’être envoyée. La sauvegarde du projet ne peut pas continuer tant que la précédente n’a pas été envoyée.
        [unnamed] Sur l’ordinateur concerné, une sauvegarde précédente attend d’être envoyée. La sauvegarde du projet ne peut pas continuer tant que la précédente n’a pas été envoyée.
       *[other] Sur { $computer }, une sauvegarde précédente attend d’être envoyée. La sauvegarde du projet ne peut pas continuer tant que la précédente n’a pas été envoyée.
    }
    .short = Une sauvegarde précédente doit être envoyée d’abord
    .help = Vérifiez ce qui retarde l’envoi précédent.
