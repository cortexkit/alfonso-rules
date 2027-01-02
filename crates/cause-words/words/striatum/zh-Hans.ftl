account_check_pending = “{ -ai-model-routing }”还没有检查完你的账户。
    .help = { $delay ->
        [missing] 请稍后重试。
       *[other] 请在 { $delay } 后重试。
    }
account_choice_changed = 为这个聊天所做的账户选择已不再有效。
    .help = 发出请求的程序需要重新选择账户。
account_lists_differ = 没有一个账户在“{ -ai-model-routing }”的设置中和执行这项工作的程序中都被允许使用。
    .help = 请在这两处允许同一个账户。
account_paused = 要用的账户暂停使用一小段时间。
    .help = { $delay ->
        [missing] 请稍后重试。
       *[other] 请在 { $delay } 后重试。
    }
account_unavailable = 你的账户都无法用所选的模型做这件事。
    .help = 请选择另一个模型，或添加可以使用它的账户。
admission_conflict = 选择账户时出了错。这是我们的问题，不是你的问题。
    .help = 如果再次出现，请发送一份诊断报告，以便找出原因。
caller_not_allowed = 你的账户都不允许用于这件事。
    .help = 重新登录也不会改变这一点。请选择另一个模型。如果再次出现，请发送一份诊断报告，以便找出原因。
catalog_not_confirmed = 第一份模型列表还未就绪，因此没有可用的模型。
    .help = { $computer ->
        [here] 请检查这台电脑的互联网连接。之后会自动加载列表。
        [unnamed] 请检查那台电脑的互联网连接。之后会自动加载列表。
       *[other] 请检查 { $computer } 的互联网连接。之后会自动加载列表。
    }
catalog_reloading = “{ -ai-model-routing }”正在加载新的模型列表。
    .help = 请稍后重试。
catalog_unreachable = “{ -model-catalog }”没有回应，因此“{ -ai-model-routing }”无法检查模型列表。
    .help = { $computer ->
        [here] 请稍后重试。如果一直这样，请在这台电脑上重新启动“{ -model-catalog }”。
        [unnamed] 请稍后重试。如果一直这样，请在那台电脑上重新启动“{ -model-catalog }”。
       *[other] 请稍后重试。如果一直这样，请在 { $computer } 上重新启动“{ -model-catalog }”。
    }
catalog_unreadable = 目前无法检查模型列表是否仍然有效，因此没有使用它。
    .help = { $computer ->
        [here] 请一分钟后重试。如果一直这样，请在这台电脑上查看“{ -model-catalog }”的状态。
        [unnamed] 请一分钟后重试。如果一直这样，请在那台电脑上查看“{ -model-catalog }”的状态。
       *[other] 请一分钟后重试。如果一直这样，请在 { $computer } 上查看“{ -model-catalog }”的状态。
    }
catalog_withdrawn = 出于安全原因，模型列表已被撤回，因此没有可用的模型。修正后的列表一发布就会自动加载。
    .help = 如果一直这样，请检查是否有更新。
concurrent_limit = 同时进行的请求太多，因此这个请求未能开始。
    .help = { $delay ->
        [missing] 请等其中一个完成后重试。
       *[other] 请在 { $delay } 后重试。
    }
credit_exhausted = { $company ->
        [missing] 余额不足以完成这个请求。
       *[other] 你在 { $company } 的余额不足以完成这个请求。
    }
    .help = { $company ->
        [missing] 请充值，或选择另一个模型。
       *[other] 请在那里充值，或选择另一个模型。
    }
current_speed_unavailable = 无法以同样的速度继续，因为你的账户都不再提供这个速度。
    .help = 请重试，或选择另一个速度。
effort_unavailable = { $provider ->
        [missing] 所选的模型不支持为它设置的思考强度。
       *[other] 所选的 { $provider } 模型不支持为它设置的思考强度。
    }
    .help = 请选择另一个思考强度或另一个模型。
engine_unavailable = { $kind ->
        [missing] 你用于图像、视频和语音的模型目前都做不了这件事。
        [transcribe] 你的模型目前都无法把录音转成文字。
        [stream_transcribe] 你的模型目前都无法把语音实时转成文字。
        [synthesize] 你的模型目前都无法朗读文字。
        [image] 你的模型目前都无法生成图像。
        [video] 你的模型目前都无法生成视频。
        [realtime] 你的模型目前都无法进行语音通话。
       *[other] 你用于图像、视频和语音的模型目前都做不了这件事。
    }
history_access = “{ -ai-model-routing }”无法启动，因为无法读取它的历史记录文件。
    .help = 请检查这个文件及其所在的文件夹能否打开。
history_check_due = “{ -ai-model-routing }”下次启动时会检查它的历史记录文件。
history_copy_found = 发现了“{ -ai-model-routing }”的另一个历史记录文件。
    .help = 这并不表示已经在使用新的历史记录。
history_repair_pending = “{ -ai-model-routing }”下次启动时会从空的历史记录开始。
    .help = 你不需要修复任何内容。
keys_withheld = { $category ->
        [llm-gateway] “{ -ai-model-routing }”没有权限查看有无已保存的 OpenRouter 等服务的密钥，也无权读取其中任何密钥。这类服务会把请求转给多家 AI 提供商。
        [media-provider] “{ -ai-model-routing }”没有权限查看有无已保存的图像、视频和语音密钥，也无权读取其中任何密钥。
       *[other] “{ -ai-model-routing }”没有权限查看有无已保存的 Anthropic 等 AI 提供商的密钥，也无权读取其中任何密钥。
    }
    .help = { $computer ->
        [here] 请在这台电脑上打开“{ -ai-model-routing }”的设置，允许它查看。
        [unnamed] 请在那台电脑上打开“{ -ai-model-routing }”的设置，允许它查看。
       *[other] 请在 { $computer } 上打开“{ -ai-model-routing }”的设置，允许它查看。
    }
loading_data = “{ -ai-model-routing }”还在启动，正在加载自己的数据。
    .help = 请稍后重试。
loading_settings = “{ -ai-model-routing }”还在启动，正在加载自己的设置。
    .help = 请稍后重试。
login_check_failed = “{ -ai-model-routing }”出现错误，因此无法读取登录和密钥。
    .help = 请重新启动“{ -ai-model-routing }”。
login_needed = 没有可用于所选模型的登录或密钥。
    .help = 请添加一个，或选择已有登录的模型。
login_without_provider = 你的登录和密钥中，有一项未注明所属的提供商，因此不会通过这一项提供模型。
logins_loading = “{ -ai-model-routing }”还在加载登录和密钥。
    .help = 请稍后重试。
logins_missing = “{ -ai-model-routing }”没有找到可以使用的登录或密钥。
    .help = 请登录一个 AI 提供商，或保存一个密钥。
logins_refresh_delayed = “{ -ai-model-routing }”正在等待登录和密钥的最新信息，在此之前会使用较早的列表。
    .help = 它会自动重试。
logins_stale = “{ -ai-model-routing }”无法使用自己的登录和密钥列表，因为这份列表已不是最新的。
    .help = { $computer ->
        [here] 请稍后重试。如果一直这样，请检查“{ -credential-vault }”是否在这台电脑上运行，并且已解锁。
        [unnamed] 请稍后重试。如果一直这样，请检查“{ -credential-vault }”是否在那台电脑上运行，并且已解锁。
       *[other] 请稍后重试。如果一直这样，请检查“{ -credential-vault }”是否在 { $computer } 上运行，并且已解锁。
    }
logins_unreadable = “{ -ai-model-routing }”没能读取“{ -credential-vault }”中的所有条目。
    .help = 已读取到的内容仍可使用。
model_choice_disabled = 你的设置不允许使用任何可选的模型。
    .help = 请在“{ -ai-model-routing }”的设置中查看允许使用哪些模型。
model_choice_invalid = { $field ->
        [missing] 为此选择的模型无法使用。
        [pin] 所选的模型名称不对应任何模型。
        [pin_slot] 为此所做的模型选择不可用。
       *[other] 为此选择的模型无法使用。
    }
    .help = { $field ->
        [missing] 请选择另一个模型。
        [pin] 请选择另一个模型。
        [pin_slot] 请在“{ -ai-model-routing }”的设置中重新选择一个模型。
       *[other] 请选择另一个模型。
    }
model_list_pending = { $module ->
        [missing] 模型列表还没有准备好。
       *[other] “{ $module }”还在准备模型列表。
    }
    .help = 请过一两分钟再试。
model_missing = { $provider ->
        [missing] 所选的模型不在模型列表中。
       *[other] 所选的 { $provider } 模型不在模型列表中。
    }
    .help = 请选择另一个模型。
model_not_in_plan = { $provider ->
        [missing] 你的账户不能使用所选的模型。
       *[other] 你的 { $provider } 账户不能使用所选的模型。
    }
    .help = 请选择另一个模型，或添加可以使用它的账户。
model_paused = { $provider ->
        [missing] 要用的模型出过错，因此暂停使用一段时间。
       *[other] 要用的 { $provider } 模型出过错，因此暂停使用一段时间。
    }
    .help = { $delay ->
        [missing] 请稍后重试，或选择另一个模型。
       *[other] 请在 { $delay } 后重试，或选择另一个模型。
    }
model_retired = { $company ->
        [missing] 所选的模型已不再提供。
       *[other] { $company } 不再提供所选的模型。
    }
    .help = 请选择另一个模型。
no_matching_login = { $provider ->
        [missing] 你的登录和密钥都不能用于所选的程序。
       *[other] 你的 { $provider } 登录和密钥都不能用于所选的程序。
    }
    .help = 请添加另一个登录或密钥，或选择另一个程序。
no_suitable_model = 能做这件事的模型目前都无法使用。
    .help = 请在“{ -ai-model-routing }”的设置中允许更多模型，或登录另一个账户。
paid_use_not_allowed = { $provider ->
        [missing] 有模型可以做这件事，但它需要一个每次使用都要花钱的密钥。你没有允许自动使用这个密钥，因此没有产生任何费用。
       *[other] 有模型可以做这件事，但它需要你的 { $provider } 密钥，而这个密钥每次使用都要花钱。你没有允许自动使用这个密钥，因此没有产生任何费用。
    }
    .help = 如果你愿意，请在“{ -ai-model-routing }”的设置中允许。
prices_pending = 模型的价格还没有加载，因此无法开始新的请求。
    .help = 请稍后重试。
program_disabled = { $computer ->
        [here] 所需的程序在这台电脑上已关闭。
        [unnamed] 所需的程序在那台电脑上已关闭。
       *[other] 所需的程序在 { $computer } 上已关闭。
    }
    .help = { $module ->
        [missing] 请打开它，或选择另一个程序。
       *[other] 请在“{ $module }”的设置中打开它，或选择另一个程序。
    }
program_missing = { $computer ->
        [here] 这台电脑上没有安装所需的程序。
        [unnamed] 那台电脑上没有安装所需的程序。
       *[other] { $computer } 上没有安装所需的程序。
    }
    .help = 请安装它，或选择另一个程序。
project_provider_not_allowed = { $provider ->
        [missing] 这个项目的设置不允许这个任务选用这个模型。
       *[other] 这个项目不允许这个任务使用 { $provider }。
    }
    .help = 请查看项目设置允许使用哪些提供商。
project_provider_rule_unusable = “{ -ai-model-routing }”无法使用这个项目的“允许的提供商”列表。
    .help = 请查看项目设置中的这个列表，并更正。
prompt_too_large = 目前可用的模型没有足够的空间处理这个请求。
    .help = 请选择能阅读更多内容的模型。如果你的消息很长，缩短它也可能有用。
provider_verification_required = { $company ->
        [missing] 这个模型的提供商要求你先验证账户。
       *[other] { $company } 要求你先验证账户。
    }
    .help = { $company ->
        [missing] 请在你的登录和密钥中打开该账户，按提供商的说明操作，然后重试。
       *[other] 请在你的登录和密钥中打开你的 { $company } 账户，按提供商的说明操作，然后重试。
    }
quality_unavailable = 目前可用的模型都不够好，做不了这件事。
    .help = 请在“{ -ai-model-routing }”的设置中允许更多模型，或登录另一个账户。
quota_exhausted = { $provider ->
        [missing] 有一个账户已达到用量限额。
       *[other] 有一个 { $provider } 账户已达到用量限额。
    }
    .help = { $when ->
        [missing] 请等待限额重置，或选择其他模型。
       *[other] 已知的下次重置时间：{ $when }。在此之前，你可以选择其他模型。
    }
quota_reserved = { $provider ->
        [missing] 你的订阅剩余的用量留给了其他工作，因此没有用在这里。这是按你的设置保留的。
       *[other] 你的 { $provider } 订阅剩余的用量留给了其他工作，因此没有用在这里。这是按你的设置保留的。
    }
    .help = 请等待限额重置，选择另一个模型，或在“{ -ai-model-routing }”的设置中减少预留的用量。
quota_unknown = 无法得知你的订阅还剩多少用量，因此目前没有使用它。
    .help = 请几分钟后重试。如果一直这样，请在“{ -usage-limits }”中查看这个订阅。
requested_speed_unavailable = 你的账户都无法以所选的速度使用所选的模型。
    .help = 请选择另一个速度。
required_feature_missing = 目前可用的模型都不具备这件事所需的全部功能。
    .help = 请在“{ -ai-model-routing }”的设置中允许更多模型，或登录另一个账户。
reset_in_progress = { $provider ->
        [missing] 这个模型的限额已用完，因此正在使用一次已存的重置机会。
       *[other] 你的 { $provider } 订阅中，这个模型的限额已用完，因此正在使用一次已存的重置机会。
    }
    .help = 限额会随之重新开始。请稍后重试。
runner_unavailable = { $computer ->
        [here] 这台电脑上允许使用的程序都做不了这件事。
        [unnamed] 那台电脑上允许使用的程序都做不了这件事。
       *[other] { $computer } 上允许使用的程序都做不了这件事。
    }
    .help = 请检查“{ -model-runner }”是否正在运行，并在“{ -ai-model-routing }”的设置中查看允许使用哪些程序。
runner_update_needed = 运行这个模型的程序版本太旧，无法进行支出检查，因此没有发送任何内容。
    .help = 请检查是否有更新。
settings_check_failed = “{ -ai-model-routing }”的一项设置无效。
    .help = 这个命令会显示是哪一项。
settings_invalid = { $previous ->
        [kept] “{ -ai-model-routing }”的设置最近一次更改有错误，因此没有生效。一切仍按之前的设置照常运行。
       *[other] “{ -ai-model-routing }”的设置有错误，因此无法启动。
    }
    .help = 请查看哪里有问题，并更正。
settings_not_delivered = { $previous ->
        [kept] “{ -ai-model-routing }”的设置最近一次更改还没有送达，因此还没有生效。一切仍按之前的设置照常运行。
       *[other] “{ -ai-model-routing }”还没有收到自己的设置，因此无法启动。
    }
    .help = { $previous ->
        [kept] 如果一直这样，请查看设置为什么没有送达。
       *[other] 请稍后重试。如果一直这样，请查看设置为什么没有送达。
    }
settings_unreadable = “{ -ai-model-routing }”无法读取自己的设置文件。
    .help = 请检查这个文件是否在原来的位置，以及能否打开。如果“{ -ai-model-routing }”已在运行，它会继续使用上次有效的设置。
spending_approval_pending = 这个请求需要获得更多支出的批准。
    .help = 请查看批准请求是否仍在等待你的回答。
spending_check_refused = 支出检查没有允许这个请求。
    .help = 请检查支出设置。
spending_declined = 你没有同意支付这项请求的费用。
spending_limit = { $until ->
        [missing] 支出限额阻止了这个请求。
       *[other] 支出限额阻止了这个请求。下一个周期开始于 { $until }。
    }
    .help = 请查看限额，或等待下一个支出周期。
spending_placement_changed = 检查支出限额之后，价格或密钥发生了变化，因此没有发送。
    .help = 请重新发送消息。系统会重新检查限额。
spending_totals_unavailable = 未能检查其他电脑上的支出。
    .help = 请检查那些电脑的连接。
spending_tracker_update_needed = “{ -spending-tracker }”的版本太旧，无法检查这个请求，因此没有发送任何内容。
    .help = 请检查是否有更新。
task_missing = “{ -ai-model-routing }”不知道这是用来做什么的，因此没有选择模型。这是我们的问题，不是你的问题。
    .help = 请稍后重试。如果一直这样，请发送一份诊断报告，以便找出原因。
task_not_allowed = { -cortexkit } 的一个部分为不属于它的工作请求模型，因此没有得到。这是我们的问题，不是你的问题。
    .help = 请发送一份诊断报告，以便找出原因。
unrelated_journal = { $file ->
        [history] 无法检查“{ -ai-model-routing }”的历史记录，因为另一个数据库遗留的文件妨碍了检查。
        [store] 无法检查“{ -ai-model-routing }”的数据库，因为另一个数据库遗留的文件妨碍了检查。
       *[other] 无法检查“{ -ai-model-routing }”的一个数据库，因为另一个数据库遗留的文件妨碍了检查。
    }
    .help = “{ -ai-model-routing }”下次启动时会自动把这个文件移到一边。
usage_check_failed = “{ -ai-model-routing }”出现错误，因此无法读取用量限额。
    .help = 请重新启动“{ -ai-model-routing }”。
usage_stale = “{ -ai-model-routing }”已超过 15 分钟没有从“{ -usage-limits }”收到新的数字。
    .help = 仍会选择模型，但可能不知道限额还剩多少。
usage_unreachable = “{ -ai-model-routing }”没能从“{ -usage-limits }”获取最新的数字。
    .help = 它会自动重试。
