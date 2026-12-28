# Title for a new pick for a named Fonso. Do not imply the change already happened.
pick-fonso = Changer le modèle de { $fonso } pour { $model } ?

# Title for a new pick in a chat without a named Fonso. Do not invent a name.
pick-chat = Changer le modèle de cette discussion pour { $model } ?

# Title and row when the accepted change waits for all the current work. Not the next step.
wait-turn = { $model } à la fin du tour

# Title and row when the accepted change waits for the next model request. Not the next turn.
wait-step = { $model } à partir de la prochaine étape

# Title when an accepted change was tried but did not happen. The old model is still running.
failed-title = Le passage à { $model } n’a pas eu lieu

# Row after a failed change. The reason is a whole sentence; the next turn tries, not necessarily succeeds.
failed-row = Le passage à { $model } n’a pas eu lieu. { $why } Un nouvel essai aura lieu au prochain tour.

# First line of a failed change for which the reason could not be read. Do not guess why.
failed-unknown = La raison de cet échec est inconnue.

# While the cost reading is pending. Do not say that the change itself is underway.
checking = Vérification du coût du changement…

# When the reading is replaced because another turn began. Do not show earlier costs.
checking-new-turn = Un nouveau tour a commencé. Vérification du coût du changement…

# If there are no readable cost lines. Unknown is not free.
unknown = Le coût du changement est inconnu.

# Past thoughts for a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-fonso = Les réflexions menées jusqu’ici par { $fonso } sont perdues, car { $model } ne peut pas les lire. Ce qui a été dit et fait est conservé.

# Past thoughts in a chat without a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-chat = Les réflexions menées jusqu’ici par le modèle sont perdues, car { $model } ne peut pas les lire. Ce qui a été dit et fait est conservé.

# Additional thoughts about the open step; only below the button for the next model request. Not loss of work.
turn-reasoning = Les réflexions sur le travail en cours sont également perdues.

# If rereading is needed and billing is unknown. The number is an upper bound, not a charge.
cache = La discussion est relue une fois : jusqu’à { $tokens } tokens.

# If rereading uses a named plan. The number is an upper bound, not a charge.
cache-named-plan = La discussion est relue une fois : jusqu’à { $tokens } tokens de votre abonnement { $plan }.

# If rereading uses a plan without a name. The number is an upper bound, not a charge.
cache-plan = La discussion est relue une fois : jusqu’à { $tokens } tokens de votre abonnement.

# If rereading is billed and its price is known. Keep both “up to” and “about”; neither is an exact charge.
cache-price = La discussion est relue une fois : jusqu’à { $tokens } tokens, soit environ { $price }.

# If rereading is billed but the price is unknown. Do not guess a price or omit the upper bound.
cache-paid = La discussion est relue une fois : vous payez jusqu’à { $tokens } tokens.

# If rereading is needed, but nobody knows how much it is. Billing is unknown, too. Do not say that it is little or free.
cache-no-size = La discussion est relue une fois.

# If rereading uses a named plan, but nobody knows how much it is.
cache-no-size-named-plan = La discussion est relue une fois, ce qui est décompté de votre abonnement { $plan }.

# If rereading uses a plan without a name, but nobody knows how much it is.
cache-no-size-plan = La discussion est relue une fois, ce qui est décompté de votre abonnement.

# If rereading is billed, but nobody knows how much it is. The person must read that it costs money.
cache-no-size-paid = La discussion est relue une fois, à vos frais.

# When the chat is too long for the new model. Do not promise a summary or loss of the person's work.
too-long = La discussion est d’abord raccourcie, car { $model } ne peut pas la lire en entier d’un coup.

# Cost when only pictures are unreadable. Do not say that they are deleted.
pictures = { $pictures ->
    [one] { $model } ne peut pas lire { $pictures } image de cette discussion.
   *[other] { $model } ne peut pas lire { $pictures } images de cette discussion.
}

# Cost when only files are unreadable. Do not say that they are deleted.
files = { $files ->
    [one] { $model } ne peut pas lire { $files } fichier de cette discussion.
   *[other] { $model } ne peut pas lire { $files } fichiers de cette discussion.
}

# Cost when both pictures and files are unreadable. Do not say that they are deleted.
pictures-and-files = { $pictures ->
    [one] { $files ->
        [one] { $model } ne peut pas lire { $pictures } image et { $files } fichier de cette discussion.
       *[other] { $model } ne peut pas lire { $pictures } image et { $files } fichiers de cette discussion.
    }
   *[other] { $files ->
        [one] { $model } ne peut pas lire { $pictures } images et { $files } fichier de cette discussion.
       *[other] { $model } ne peut pas lire { $pictures } images et { $files } fichiers de cette discussion.
    }
}

# Cost when the picked effort isn't offered. Quote both effort names; do not imply the model was changed.
effort = { $model } ne propose pas le niveau de réflexion « { $from } ». Il utilise « { $to } » à la place.

# Unavailable cost followed by the reason as its own sentence. Do not make it sound permanent.
unavailable = { $model } ne peut pas travailler pour le moment. { $why }

# Unavailable cost without a readable reason. Do not invent one.
unavailable-unknown = { $model } ne peut pas travailler pour le moment.

# First sheet line if the turn is held by the current model's limit. The time may include a date.
limit-at = Ce tour attend la réinitialisation de la limite de { $model }. Réinitialisation prévue : { $when }.

# First sheet line for a limit with no reset time. Do not promise when the turn resumes.
limit-unknown = Ce tour attend la réinitialisation de la limite de { $model }.

# Button for the next model request. It does not interrupt a request already on its way.
now = Appliquer maintenant

# First below Apply now or Try again now unless held by a limit. The current step, not the whole turn, finishes first.
now-step = L’étape en cours se termine d’abord.

# Below Apply now when the current model is held by a limit. Promise an attempt, not that the new model can work.
now-tries = Le tour n’attend plus : un essai est fait maintenant avec { $model }.

# Button to change when all the current work ends. Not the next message or step.
after-turn = Appliquer à la fin du tour

# Below Apply at the end of the turn in the ordinary case. Do not say the old model is interrupted.
after-finishes = { $model } termine le travail en cours.

# Below Apply at the end of the turn when held by a known reset. Do not put this below Apply now.
after-waits-at = Le tour reste en attente. Fin de l’attente : { $when }.

# Below Apply at the end of the turn when the reset time is unknown. Do not guess a time.
after-waits = Le tour attend la réinitialisation de la limite.

# Below Apply at the end of the turn when the picked model is unavailable then. Do not promise success.
after-tries = Au prochain tour, un essai sera fait avec { $model }.

# Button if the turn ended while the sheet was open. Do not imply that anything has been sent.
change = Passer à { $model }

# Button and direct spoken row action to take back a waiting change. Name the model that is still running.
keep = Garder { $model }

# Button to read the costs again. It must not sound like it applies the change.
try-again = Vérifier à nouveau le coût

# Button for retrying the failed change at the next model request. Not a button to read the costs.
try-again-now = Réessayer maintenant

# Button to dismiss an unsent pick without changing anything.
cancel = Annuler

# Button to dismiss the sheet without changing the existing choice.
close = Fermer

# Below Close after a failed change. Do not say that closing cancels it or promise success next turn.
tries-again = Un nouvel essai aura lieu au prochain tour.
