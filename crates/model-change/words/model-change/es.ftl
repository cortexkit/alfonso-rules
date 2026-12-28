# Title for a new pick for a named Fonso. Do not imply the change already happened.
pick-fonso = ¿Cambiar el modelo de { $fonso } a { $model }?

# Title for a new pick in a chat without a named Fonso. Do not invent a name.
pick-chat = ¿Cambiar el modelo de este chat a { $model }?

# Title and row when the accepted change waits for all the current work. Not the next step.
wait-turn = { $model } cuando termine el turno

# Title and row when the accepted change waits for the next model request. Not the next turn.
wait-step = { $model } a partir del siguiente paso

# Title when an accepted change was tried but did not happen. The old model is still running.
failed-title = No se cambió a { $model }

# Row after a failed change. The reason is a whole sentence; the next turn tries, not necessarily succeeds.
failed-row = No se cambió a { $model }. { $why } Se volverá a intentar en el siguiente turno.

# First line of a failed change for which the reason could not be read. Do not guess why.
failed-unknown = No se sabe por qué no se realizó el cambio.

# While the cost reading is pending. Do not say that the change itself is underway.
checking = Comprobando cuánto cuesta el cambio…

# When the reading is replaced because another turn began. Do not show earlier costs.
checking-new-turn = Ha empezado un nuevo turno. Comprobando cuánto cuesta el cambio…

# If there are no readable cost lines. Unknown is not free.
unknown = No se sabe cuánto cuesta el cambio.

# Past thoughts for a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-fonso = Se pierde lo que { $fonso } ha razonado hasta ahora, porque { $model } no puede leerlo. Lo que ha dicho y hecho se conserva.

# Past thoughts in a chat without a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-chat = Se pierde lo que el modelo ha razonado hasta ahora, porque { $model } no puede leerlo. Lo que ha dicho y hecho se conserva.

# Additional thoughts about the open step; only below the button for the next model request. Not loss of work.
turn-reasoning = También se pierden los razonamientos sobre el trabajo en curso.

# If rereading is needed and billing is unknown. The number is an upper bound, not a charge.
cache = El chat se vuelve a leer una vez: hasta { $tokens } tokens.

# If rereading uses a named plan. The number is an upper bound, not a charge.
cache-named-plan = El chat se vuelve a leer una vez: hasta { $tokens } tokens de tu suscripción de { $plan }.

# If rereading uses a plan without a name. The number is an upper bound, not a charge.
cache-plan = El chat se vuelve a leer una vez: hasta { $tokens } tokens de tu suscripción.

# If rereading is billed and its price is known. Keep both “up to” and “about”; neither is an exact charge.
cache-price = El chat se vuelve a leer una vez: hasta { $tokens } tokens, alrededor de { $price }.

# If rereading is billed but the price is unknown. Do not guess a price or omit the upper bound.
cache-paid = El chat se vuelve a leer una vez: hasta { $tokens } tokens, que pagas tú.

# If rereading is needed, but nobody knows how much it is. Billing is unknown, too. Do not say that it is little or free.
cache-no-size = El chat se vuelve a leer una vez.

# If rereading uses a named plan, but nobody knows how much it is.
cache-no-size-named-plan = El chat se vuelve a leer una vez, a cargo de tu suscripción de { $plan }.

# If rereading uses a plan without a name, but nobody knows how much it is.
cache-no-size-plan = El chat se vuelve a leer una vez, a cargo de tu suscripción.

# If rereading is billed, but nobody knows how much it is. The person must read that it costs money.
cache-no-size-paid = El chat se vuelve a leer una vez, y lo pagas tú.

# When the chat is too long for the new model. Do not promise a summary or loss of the person's work.
too-long = Primero se acorta el chat porque { $model } no puede leerlo entero de una vez.

# Cost when only pictures are unreadable. Do not say that they are deleted.
pictures = { $pictures ->
    [one] { $model } no puede leer { $pictures } imagen de este chat.
   *[other] { $model } no puede leer { $pictures } imágenes de este chat.
}

# Cost when only files are unreadable. Do not say that they are deleted.
files = { $files ->
    [one] { $model } no puede leer { $files } archivo de este chat.
   *[other] { $model } no puede leer { $files } archivos de este chat.
}

# Cost when both pictures and files are unreadable. Do not say that they are deleted.
pictures-and-files = { $pictures ->
    [one] { $files ->
        [one] { $model } no puede leer { $pictures } imagen y { $files } archivo de este chat.
       *[other] { $model } no puede leer { $pictures } imagen y { $files } archivos de este chat.
    }
   *[other] { $files ->
        [one] { $model } no puede leer { $pictures } imágenes y { $files } archivo de este chat.
       *[other] { $model } no puede leer { $pictures } imágenes y { $files } archivos de este chat.
    }
}

# Cost when the picked effort isn't offered. Quote both effort names; do not imply the model was changed.
effort = { $model } no tiene el nivel de razonamiento «{ $from }». En su lugar, usa «{ $to }».

# Unavailable cost followed by the reason as its own sentence. Do not make it sound permanent.
unavailable = { $model } no puede trabajar por ahora. { $why }

# Unavailable cost without a readable reason. Do not invent one.
unavailable-unknown = { $model } no puede trabajar por ahora.

# First sheet line if the turn is held by the current model's limit. The time may include a date.
limit-at = Este turno está en espera hasta que se restablezca el límite de { $model }. Restablecimiento: { $when }.

# First sheet line for a limit with no reset time. Do not promise when the turn resumes.
limit-unknown = Este turno está en espera hasta que se restablezca el límite de { $model }.

# Button for the next model request. It does not interrupt a request already on its way.
now = Aplicar ahora

# First below Apply now or Try again now unless held by a limit. The current step, not the whole turn, finishes first.
now-step = Primero termina el paso en curso.

# Below Apply now when the current model is held by a limit. Promise an attempt, not that the new model can work.
now-tries = En vez de esperar, este turno se intenta ahora con { $model }.

# Button to change when all the current work ends. Not the next message or step.
after-turn = Aplicar cuando termine el turno

# Below Apply at the end of the turn in the ordinary case. Do not say the old model is interrupted.
after-finishes = { $model } termina lo que está haciendo.

# Below Apply at the end of the turn when held by a known reset. Do not put this below Apply now.
after-waits-at = El turno queda en espera hasta esta hora: { $when }.

# Below Apply at the end of the turn when the reset time is unknown. Do not guess a time.
after-waits = El turno queda en espera hasta que se restablezca el límite.

# Below Apply at the end of the turn when the picked model is unavailable then. Do not promise success.
after-tries = En el siguiente turno se probará con { $model }.

# Button if the turn ended while the sheet was open. Do not imply that anything has been sent.
change = Cambiar a { $model }

# Button and direct spoken row action to take back a waiting change. Name the model that is still running.
keep = Conservar { $model }

# Button to read the costs again. It must not sound like it applies the change.
try-again = Volver a comprobar el coste

# Button for retrying the failed change at the next model request. Not a button to read the costs.
try-again-now = Reintentar ahora

# Button to dismiss an unsent pick without changing anything.
cancel = Cancelar

# Button to dismiss the sheet without changing the existing choice.
close = Cerrar

# Below Close after a failed change. Do not say that closing cancels it or promise success next turn.
tries-again = Se volverá a intentar en el siguiente turno.
