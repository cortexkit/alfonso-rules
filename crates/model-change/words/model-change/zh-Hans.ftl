# Title for a new pick for a named Fonso. Do not imply the change already happened.
pick-fonso = 要把 { $fonso } 的模型换成 { $model } 吗？

# Title for a new pick in a chat without a named Fonso. Do not invent a name.
pick-chat = 要把这个聊天的模型换成 { $model } 吗？

# Title and row when the accepted change waits for all the current work. Not the next step.
wait-turn = 这一轮结束时换成 { $model }

# Title and row when the accepted change waits for the next model request. Not the next turn.
wait-step = 从下一步开始使用 { $model }

# Title when an accepted change was tried but did not happen. The old model is still running.
failed-title = 未换成 { $model }

# Row after a failed change. The reason is a whole sentence; the next turn tries, not necessarily succeeds.
failed-row = 未换成 { $model }：{ $why }下一轮会再试一次。

# First line of a failed change for which the reason could not be read. Do not guess why.
failed-unknown = 不知道为什么没有换成新模型。

# While the cost reading is pending. Do not say that the change itself is underway.
checking = 正在查看更换模型的代价…

# When the reading is replaced because another turn began. Do not show earlier costs.
checking-new-turn = 新一轮已经开始。正在查看更换模型的代价…

# If there are no readable cost lines. Unknown is not free.
unknown = 不知道更换模型的代价。

# Past thoughts for a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-fonso = { $model } 无法读取 { $fonso } 到目前为止的思考内容，所以这些内容会丢失。{ $fonso } 说过的话和做过的事都会保留。

# Past thoughts in a chat without a named Fonso. Only thoughts are lost, not the work or the conversation.
reasoning-chat = { $model } 无法读取原模型到目前为止的思考内容，所以这些内容会丢失。原模型说过的话和做过的事都会保留。

# Additional thoughts about the open step; only below the button for the next model request. Not loss of work.
turn-reasoning = 有关手头工作的思考内容也会丢失。

# If rereading is needed and billing is unknown. The number is an upper bound, not a charge.
cache = 这个聊天会重新读取一次，最多 { $tokens } 个 token。

# If rereading uses a named plan. The number is an upper bound, not a charge.
cache-named-plan = 这个聊天会重新读取一次，最多用掉你的 { $plan } 订阅中的 { $tokens } 个 token。

# If rereading uses a plan without a name. The number is an upper bound, not a charge.
cache-plan = 这个聊天会重新读取一次，最多用掉你的订阅中的 { $tokens } 个 token。

# If rereading is billed and its price is known. Keep both “up to” and “about”; neither is an exact charge.
cache-price = 这个聊天会重新读取一次，最多 { $tokens } 个 token，费用约为 { $price }。

# If rereading is billed but the price is unknown. Do not guess a price or omit the upper bound.
cache-paid = 这个聊天会重新读取一次，你需要为最多 { $tokens } 个 token 付费。

# If rereading is needed, but nobody knows how much it is. Billing is unknown, too. Do not say that it is little or free.
cache-no-size = 这个聊天会重新读取一次。

# If rereading uses a named plan, but nobody knows how much it is.
cache-no-size-named-plan = 这个聊天会重新读取一次，并消耗你的 { $plan } 订阅额度。

# If rereading uses a plan without a name, but nobody knows how much it is.
cache-no-size-plan = 这个聊天会重新读取一次，并消耗你的订阅额度。

# If rereading is billed, but nobody knows how much it is. The person must read that it costs money.
cache-no-size-paid = 这个聊天会重新读取一次，你需要为此付费。

# When the chat is too long for the new model. Do not promise a summary or loss of the person's work.
too-long = { $model } 无法一次读完这个聊天，因此会先缩短聊天内容。

# Cost when only pictures are unreadable. Do not say that they are deleted.
pictures = { $model } 无法读取这个聊天中的 { NUMBER($pictures) } 张图片。

# Cost when only files are unreadable. Do not say that they are deleted.
files = { $model } 无法读取这个聊天中的 { NUMBER($files) } 个文件。

# Cost when both pictures and files are unreadable. Do not say that they are deleted.
pictures-and-files = { $model } 无法读取这个聊天中的 { NUMBER($pictures) } 张图片和 { NUMBER($files) } 个文件。

# Cost when the picked effort isn't offered. Quote both effort names; do not imply the model was changed.
effort = { $model } 不支持“{ $from }”思考强度，将改用“{ $to }”。

# Unavailable cost with a full reason after the colon. Do not make it sound permanent.
unavailable = { $model } 目前无法工作：{ $why }

# Unavailable cost without a readable reason. Do not invent one.
unavailable-unknown = { $model } 目前无法工作。

# First sheet line if the turn is held by the current model's limit. The time may include a date.
limit-at = 这一轮正在等待 { $model } 的限额重置。重置时间：{ $when }。

# First sheet line for a limit with no reset time. Do not promise when the turn resumes.
limit-unknown = 这一轮正在等待 { $model } 的限额重置。

# Button for the next model request. It does not interrupt a request already on its way.
now = 立即应用

# First below Apply now or Try again now unless held by a limit. The current step, not the whole turn, finishes first.
now-step = 会先完成正在执行的步骤。

# Below Apply now when the current model is held by a limit. Promise an attempt, not that the new model can work.
now-tries = 这一轮不再等待，现在就尝试使用 { $model }。

# Button to change when all the current work ends. Not the next message or step.
after-turn = 这一轮结束时应用

# Below Apply at the end of the turn in the ordinary case. Do not say the old model is interrupted.
after-finishes = { $model } 会完成正在做的工作。

# Below Apply at the end of the turn when held by a known reset. Do not put this below Apply now.
after-waits-at = 这一轮会等到 { $when }。

# Below Apply at the end of the turn when the reset time is unknown. Do not guess a time.
after-waits = 这一轮会等到限额重置。

# Below Apply at the end of the turn when the picked model is unavailable then. Do not promise success.
after-tries = 下一轮会尝试使用 { $model }。

# Button if the turn ended while the sheet was open. Do not imply that anything has been sent.
change = 换成 { $model }

# Button and direct spoken row action to take back a waiting change. Name the model that is still running.
keep = 保留 { $model }

# Button to read the costs again. It must not sound like it applies the change.
try-again = 重新查看代价

# Button for retrying the failed change at the next model request. Not a button to read the costs.
try-again-now = 立即重试

# Button to dismiss an unsent pick without changing anything.
cancel = 取消

# Button to dismiss the sheet without changing the existing choice.
close = 关闭

# Below Close after a failed change. Do not say that closing cancels it or promise success next turn.
tries-again = 下一轮会再试一次。
