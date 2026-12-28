# Title for a new pick for a named Fonso. Do not imply the change already happened.
pick-fonso = Bei { $fonso } zu { $model } wechseln?

# Title for a new pick in a chat without a named Fonso. Do not invent a name.
pick-chat = In diesem Chat zu { $model } wechseln?

# Title and row when the accepted change waits for all the current work. Not the next step.
wait-turn = { $model } nach dieser Antwort

# Title and row when the accepted change waits for the next model request. Not the next turn.
wait-step = { $model } ab dem nächsten Schritt

# Title when an accepted change was tried but did not happen. The old model is still running.
failed-title = Nicht zu { $model } gewechselt

# Row after a failed change. The reason is a whole sentence; the next turn tries, not necessarily succeeds.
failed-row = Nicht zu { $model } gewechselt: { $why } Bei der nächsten Antwort wird es erneut versucht.

# First line of a failed change for which the reason could not be read. Do not guess why.
failed-unknown = Warum der Wechsel nicht geklappt hat, ist nicht bekannt.

# While the cost reading is pending. Do not say that the change itself is underway.
checking = Die Kosten des Wechsels werden geprüft…

# When the reading is replaced because another turn began. Do not show earlier costs.
checking-new-turn = Eine neue Antwort hat begonnen. Die Kosten des Wechsels werden geprüft…

# If there are no readable cost lines. Unknown is not free.
unknown = Was der Wechsel kostet, ist nicht bekannt.

# Past thoughts for a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-fonso = Die bisherigen Gedanken von { $fonso } gehen verloren, weil { $model } sie nicht lesen kann. Was gesagt und getan wurde, bleibt erhalten.

# Past thoughts in a chat without a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-chat = Die bisherigen Gedanken des Modells gehen verloren, weil { $model } sie nicht lesen kann. Was gesagt und getan wurde, bleibt erhalten.

# Additional thoughts about the open step; only below the button for the next model request. Not loss of work.
turn-reasoning = Auch die Gedanken zur laufenden Arbeit gehen verloren.

# If rereading is needed and billing is unknown. The number is an upper bound, not a charge.
cache = Der Chat wird einmal neu gelesen: bis zu { $tokens } Token.

# If rereading uses a named plan. The number is an upper bound, not a charge.
cache-named-plan = Der Chat wird einmal neu gelesen: bis zu { $tokens } Token aus deinem Abo für { $plan }.

# If rereading uses a plan without a name. The number is an upper bound, not a charge.
cache-plan = Der Chat wird einmal neu gelesen: bis zu { $tokens } Token aus deinem Abo.

# If rereading is billed and its price is known. Keep both “up to” and “about”; neither is an exact charge.
cache-price = Der Chat wird einmal neu gelesen: bis zu { $tokens } Token, etwa { $price }.

# If rereading is billed but the price is unknown. Do not guess a price or omit the upper bound.
cache-paid = Der Chat wird einmal neu gelesen: bis zu { $tokens } Token, für die du bezahlst.

# If rereading is needed, but nobody knows how much it is. Billing is unknown, too. Do not say that it is little or free.
cache-no-size = Der Chat wird einmal neu gelesen.

# If rereading uses a named plan, but nobody knows how much it is.
cache-no-size-named-plan = Der Chat wird einmal neu gelesen. Das geht von deinem Abo für { $plan } ab.

# If rereading uses a plan without a name, but nobody knows how much it is.
cache-no-size-plan = Der Chat wird einmal neu gelesen. Das geht von deinem Abo ab.

# If rereading is billed, but nobody knows how much it is. The person must read that it costs money.
cache-no-size-paid = Der Chat wird einmal neu gelesen. Dafür bezahlst du.

# When the chat is too long for the new model. Do not promise a summary or loss of the person's work.
too-long = Der Chat wird zuerst gekürzt, weil { $model } nicht alles auf einmal lesen kann.

# Cost when only pictures are unreadable. Do not say that they are deleted.
pictures = { $pictures ->
    [one] { $model } kann { $pictures } Bild in diesem Chat nicht lesen.
   *[other] { $model } kann { $pictures } Bilder in diesem Chat nicht lesen.
}

# Cost when only files are unreadable. Do not say that they are deleted.
files = { $files ->
    [one] { $model } kann { $files } Datei in diesem Chat nicht lesen.
   *[other] { $model } kann { $files } Dateien in diesem Chat nicht lesen.
}

# Cost when both pictures and files are unreadable. Do not say that they are deleted.
pictures-and-files = { $pictures ->
    [one] { $files ->
        [one] { $model } kann { $pictures } Bild und { $files } Datei in diesem Chat nicht lesen.
       *[other] { $model } kann { $pictures } Bild und { $files } Dateien in diesem Chat nicht lesen.
    }
   *[other] { $files ->
        [one] { $model } kann { $pictures } Bilder und { $files } Datei in diesem Chat nicht lesen.
       *[other] { $model } kann { $pictures } Bilder und { $files } Dateien in diesem Chat nicht lesen.
    }
}

# Cost when the picked effort isn't offered. Quote both effort names; do not imply the model was changed.
effort = { $model } gibt es nicht mit dem Denkaufwand „{ $from }“. Stattdessen wird „{ $to }“ verwendet.

# Unavailable cost with a full reason after the colon. Do not make it sound permanent.
unavailable = { $model } kann gerade nicht arbeiten: { $why }

# Unavailable cost without a readable reason. Do not invent one.
unavailable-unknown = { $model } kann gerade nicht arbeiten.

# First sheet line if the turn is held by the current model's limit. The time may include a date.
limit-at = Diese Antwort wartet darauf, dass das Limit für { $model } zurückgesetzt wird. Zeitpunkt: { $when }.

# First sheet line for a limit with no reset time. Do not promise when the turn resumes.
limit-unknown = Diese Antwort wartet darauf, dass das Limit für { $model } zurückgesetzt wird.

# Button for the next model request. It does not interrupt a request already on its way.
now = Jetzt anwenden

# First below Apply now or Try again now unless held by a limit. The current step, not the whole turn, finishes first.
now-step = Zuerst wird der laufende Schritt abgeschlossen.

# Below Apply now when the current model is held by a limit. Promise an attempt, not that the new model can work.
now-tries = Die Antwort wartet nicht länger, sondern wird jetzt mit { $model } versucht.

# Button to change when all the current work ends. Not the next message or step.
after-turn = Nach dieser Antwort anwenden

# Below Apply at the end of the turn in the ordinary case. Do not say the old model is interrupted.
after-finishes = { $model } schließt die laufende Arbeit ab.

# Below Apply at the end of the turn when held by a known reset. Do not put this below Apply now.
after-waits-at = Die Antwort wartet bis { $when }.

# Below Apply at the end of the turn when the reset time is unknown. Do not guess a time.
after-waits = Die Antwort wartet, bis das Limit zurückgesetzt wird.

# Below Apply at the end of the turn when the picked model is unavailable then. Do not promise success.
after-tries = Bei der nächsten Antwort wird es mit { $model } versucht.

# Button if the turn ended while the sheet was open. Do not imply that anything has been sent.
change = Zu { $model } wechseln

# Button and direct spoken row action to take back a waiting change. Name the model that is still running.
keep = { $model } beibehalten

# Button to read the costs again. It must not sound like it applies the change.
try-again = Kosten erneut prüfen

# Button for retrying the failed change at the next model request. Not a button to read the costs.
try-again-now = Jetzt erneut versuchen

# Button to dismiss an unsent pick without changing anything.
cancel = Abbrechen

# Button to dismiss the sheet without changing the existing choice.
close = Schließen

# Below Close after a failed change. Do not say that closing cancels it or promise success next turn.
tries-again = Bei der nächsten Antwort wird es erneut versucht.
