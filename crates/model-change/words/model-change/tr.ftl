# Title for a new pick for a named Fonso. Do not imply the change already happened.
pick-fonso = { $fonso } için { $model } modeline geçilsin mi?

# Title for a new pick in a chat without a named Fonso. Do not invent a name.
pick-chat = Bu sohbet için { $model } modeline geçilsin mi?

# Title and row when the accepted change waits for all the current work. Not the next step.
wait-turn = Bu yanıt bitince { $model }

# Title and row when the accepted change waits for the next model request. Not the next turn.
wait-step = Bir sonraki adımdan itibaren { $model }

# Title when an accepted change was tried but did not happen. The old model is still running.
failed-title = { $model } modeline geçilemedi

# Row after a failed change. The reason is a whole sentence; the next turn tries, not necessarily succeeds.
failed-row = { $model } modeline geçilemedi: { $why } Bir sonraki yanıtta yeniden denenir.

# First line of a failed change for which the reason could not be read. Do not guess why.
failed-unknown = Neden geçilemediği bilinmiyor.

# While the cost reading is pending. Do not say that the change itself is underway.
checking = Değişikliğin neye mal olacağı kontrol ediliyor…

# When the reading is replaced because another turn began. Do not show earlier costs.
checking-new-turn = Yeni bir yanıt başladı. Değişikliğin neye mal olacağı kontrol ediliyor…

# If there are no readable cost lines. Unknown is not free.
unknown = Değişikliğin neye mal olacağı bilinmiyor.

# Past thoughts for a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-fonso = { $fonso } adlı Fonsonun şimdiye kadarki düşünceleri, { $model } bunları okuyamadığı için kaybolur. Söyledikleri ve yaptıkları kalır.

# Past thoughts in a chat without a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-chat = Modelin şimdiye kadarki düşünceleri, { $model } bunları okuyamadığı için kaybolur. Söyledikleri ve yaptıkları kalır.

# Additional thoughts about the open step; only below the button for the next model request. Not loss of work.
turn-reasoning = Devam eden işle ilgili düşünceler de kaybolur.

# If rereading is needed and billing is unknown. The number is an upper bound, not a charge.
cache = Sohbet bir kez daha okunur: en fazla { $tokens } token.

# If rereading uses a named plan. The number is an upper bound, not a charge.
cache-named-plan = Sohbet bir kez daha okunur: { $plan } aboneliğinizden en fazla { $tokens } token.

# If rereading uses a plan without a name. The number is an upper bound, not a charge.
cache-plan = Sohbet bir kez daha okunur: aboneliğinizden en fazla { $tokens } token.

# If rereading is billed and its price is known. Keep both “up to” and “about”; neither is an exact charge.
cache-price = Sohbet bir kez daha okunur: en fazla { $tokens } token, yaklaşık { $price }.

# If rereading is billed but the price is unknown. Do not guess a price or omit the upper bound.
cache-paid = Sohbet bir kez daha okunur: en fazla { $tokens } token için ödeme yaparsınız.

# If rereading is needed, but nobody knows how much it is. Billing is unknown, too. Do not say that it is little or free.
cache-no-size = Sohbet bir kez daha okunur.

# If rereading uses a named plan, but nobody knows how much it is.
cache-no-size-named-plan = Sohbet, { $plan } aboneliğinizle bir kez daha okunur.

# If rereading uses a plan without a name, but nobody knows how much it is.
cache-no-size-plan = Sohbet, aboneliğinizle bir kez daha okunur.

# If rereading is billed, but nobody knows how much it is. The person must read that it costs money.
cache-no-size-paid = Sohbet bir kez daha okunur. Bunun için ödeme yaparsınız.

# When the chat is too long for the new model. Do not promise a summary or loss of the person's work.
too-long = { $model } sohbetin tamamını bir kerede okuyamadığı için önce sohbet kısaltılır.

# Cost when only pictures are unreadable. Do not say that they are deleted.
pictures = { $model } bu sohbetteki { NUMBER($pictures) } resmi okuyamaz.

# Cost when only files are unreadable. Do not say that they are deleted.
files = { $model } bu sohbetteki { NUMBER($files) } dosyayı okuyamaz.

# Cost when both pictures and files are unreadable. Do not say that they are deleted.
pictures-and-files = { $model } bu sohbetteki { NUMBER($pictures) } resmi ve { NUMBER($files) } dosyayı okuyamaz.

# Cost when the picked effort isn't offered. Quote both effort names; do not imply the model was changed.
effort = { $model } modelinde “{ $from }” düşünme düzeyi yok. Onun yerine “{ $to }” kullanılır.

# Unavailable cost with a full reason after the colon. Do not make it sound permanent.
unavailable = { $model } şu anda çalışamıyor: { $why }

# Unavailable cost without a readable reason. Do not invent one.
unavailable-unknown = { $model } şu anda çalışamıyor.

# First sheet line if the turn is held by the current model's limit. The time may include a date.
limit-at = Bu yanıt, { $model } için kullanım sınırının sıfırlanmasını bekliyor. Sıfırlanma zamanı: { $when }.

# First sheet line for a limit with no reset time. Do not promise when the turn resumes.
limit-unknown = Bu yanıt, { $model } için kullanım sınırının sıfırlanmasını bekliyor.

# Button for the next model request. It does not interrupt a request already on its way.
now = Şimdi uygula

# First below Apply now or Try again now unless held by a limit. The current step, not the whole turn, finishes first.
now-step = Önce şu anda devam eden adım tamamlanır.

# Below Apply now when the current model is held by a limit. Promise an attempt, not that the new model can work.
now-tries = Beklemek yerine bu yanıtta şimdi { $model } denenir.

# Button to change when all the current work ends. Not the next message or step.
after-turn = Bu yanıt bitince uygula

# Below Apply at the end of the turn in the ordinary case. Do not say the old model is interrupted.
after-finishes = { $model } yaptığı işi bitirir.

# Below Apply at the end of the turn when held by a known reset. Do not put this below Apply now.
after-waits-at = Yanıt şu zamana kadar bekler: { $when }.

# Below Apply at the end of the turn when the reset time is unknown. Do not guess a time.
after-waits = Yanıt, sınırın sıfırlanmasını bekler.

# Below Apply at the end of the turn when the picked model is unavailable then. Do not promise success.
after-tries = Bir sonraki yanıtta { $model } denenir.

# Button if the turn ended while the sheet was open. Do not imply that anything has been sent.
change = { $model } modeline geç

# Button and direct spoken row action to take back a waiting change. Name the model that is still running.
keep = { $model } ile devam et

# Button to read the costs again. It must not sound like it applies the change.
try-again = Maliyeti yeniden kontrol et

# Button for retrying the failed change at the next model request. Not a button to read the costs.
try-again-now = Şimdi yeniden dene

# Button to dismiss an unsent pick without changing anything.
cancel = Vazgeç

# Button to dismiss the sheet without changing the existing choice.
close = Kapat

# Below Close after a failed change. Do not say that closing cancels it or promise success next turn.
tries-again = Bir sonraki yanıtta yeniden denenir.
