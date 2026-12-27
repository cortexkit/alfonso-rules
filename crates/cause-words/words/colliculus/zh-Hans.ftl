account_not_confirmed = 未能及时确认所需的账户。
    .help = 请重试。
app_request_unusable = 应用请求了当前运行的“{ -voice-and-media }”版本无法完成的操作。
    .help = 请更新 { -cortexkit } 和应用。
bus_unreachable = “{ -voice-and-media }”连接不上“{ -message-bus }”。
    .help = 一切仍可正常使用，但支出可能会晚一些显示。
call_dropped = { $company ->
        [missing] 这次通话的连接已中断。
       *[other] 这次通话与 { $company } 的连接已中断。
    }
    .help = 请再发起一次通话。
call_model_needs_app_update = 当前运行的应用版本无法使用所选的通话模型。
    .help = 请更新应用，或选择另一个通话模型。
call_model_needs_update = 通话已关闭，因为当前运行的 { -cortexkit } 版本无法使用所选的通话模型。
    .help = 请更新 { -cortexkit }，或选择默认的通话模型。
call_model_not_ready = 所选的通话模型还没有准备好。
    .help = 通常用不了一分钟。
call_over = 这次通话已经结束。
calls_full = 同时进行的通话和听写太多。
    .help = 请结束其中一个，然后重试。
certificate_untrusted = { $company ->
        [missing] 发起连接的电脑不信任这个提供商的证书，因此无法建立安全连接。
       *[other] 发起连接的电脑不信任 { $company } 的证书，因此无法建立安全连接。
    }
    .help = 请检查电脑的日期和时间。如果你的网络或杀毒软件会查看连接内容，电脑必须信任它的证书。
engine_switched_off = { $model ->
        [missing] 有一个模型的回答无法读取，因此已停用，最长一天。
       *[other] { $model } 的回答无法读取，因此已停用，最长一天。
    }
    .help = 在此期间，请选择另一个模型。
file_kind_unusable = 这个模型无法使用这种文件。
    .help = 请选择另一个模型，或把文件存为其他格式。
fonso_cannot_take_calls = { $fonso ->
        [missing] 这个 Fonso 还不能接听通话。
       *[other] { $fonso } 还不能接听通话。
    }
fonso_has_no_chat = { $fonso ->
        [missing] { $computer ->
            [here] 这个 Fonso 在这里没有可供通话加入的聊天。
            [unnamed] 这个 Fonso 在那台电脑上没有可供通话加入的聊天。
           *[other] 这个 Fonso 在 { $computer } 上没有可供通话加入的聊天。
        }
       *[other] { $computer ->
            [here] { $fonso } 在这里没有可供通话加入的聊天。
            [unnamed] { $fonso } 在那台电脑上没有可供通话加入的聊天。
           *[other] { $fonso } 在 { $computer } 上没有可供通话加入的聊天。
        }
    }
fonso_not_ready_for_call = { $fonso ->
        [missing] 这个 Fonso 目前无法接听通话。
       *[other] { $fonso } 目前无法接听通话。
    }
    .help = 请稍后重试。
internal_fault = “{ -voice-and-media }”自身出了错，未能完成。
    .help = 如果再次出现，请让 { -cortexkit } 自行检查。
key_not_for_this = { $provider ->
        [missing] 已保存的密钥不能用于这项功能。
       *[other] 为 { $provider } 保存的密钥不能用于这项功能。
    }
    .help = 请保存一个新密钥，或选择其他提供商的模型。
key_refused = { $company ->
        [missing] 提供商不接受已保存的密钥。
       *[other] { $company } 不接受已保存的密钥。
    }
    .help = 请保存一个新密钥。
key_spending_limit_reached = 这个密钥的支出限额已用完。
    .help = { $resets_at ->
        [missing] 请提高限额，等待下一个周期，或选择其他提供商的模型。
       *[other] 请提高限额，选择其他提供商的模型，或等待限额重置（{ $resets_at }）。
    }
keys_unreadable = 目前无法读取已保存的密钥。
    .help = 如果保险库已锁定，请将它解锁。
language_unknown_to_model = 这个模型不懂这种语言。
    .help = 请选择另一个模型。
local_engine_busy = “{ -local-ai-engine }”目前太忙，无法处理。
    .help = 请几分钟后重试。
local_engine_unavailable = “{ -local-ai-engine }”目前无法把它转换成文字。
    .help = 请检查它是否在运行，或用在线服务处理语音消息。
model_list_unchecked = 目前无法检查模型列表是否仍然有效，因此没有使用它。
    .help = 请几分钟后重试。
model_list_withdrawn = 为了保护你，模型列表已被撤回，不再使用。
    .help = 请更新“{ -model-catalog }”。
no_model_available = 目前没有可以处理它的模型。
    .help = 请稍后重试，或选择另一个模型。
no_words_found = 录音中没有找到说话内容。
    .help = 请离麦克风近一些说话，然后重试。
not_allowed_here = 这个应用没有权限这样做。
out_of_time = 用时超过了允许的时间。
part_unavailable = { -cortexkit } 的另一个部分目前没有回应。
    .help = 请稍后重试。
provider_answer_unusable = { $company ->
        [missing] 提供商没有发来可用的结果。
       *[other] { $company } 没有发来可用的结果。
    }
    .help = 这可能已经产生费用。你可以选择另一个模型。
provider_credit_used_up = { $company ->
        [missing] 提供商那里的账户余额已用完，或有一笔付款失败。
       *[other] { $company } 那里的账户余额已用完，或有一笔付款失败。
    }
    .help = 请在那里充值，或选择其他提供商的模型。
provider_limit_reached = { $company ->
        [missing] 提供商暂时不再接受这个账户的请求。
       *[other] { $company } 暂时不再接受这个账户的请求。
    }
    .help = 请几分钟后重试。
provider_refused = { $company ->
        [missing] 提供商拒绝了这个请求。
       *[other] { $company } 拒绝了这个请求。
    }
    .help = 请修改你的请求，或选择另一个模型。
provider_too_slow = { $company ->
        [missing] 提供商响应时间太长，因此这个请求已停止。
       *[other] { $company } 响应时间太长，因此这个请求已停止。
    }
    .help = 这可能已经产生费用。
provider_unavailable = { $company ->
        [missing] 无法连接到提供商，或者提供商目前服务异常。
       *[other] 无法连接到 { $company }，或者对方目前服务异常。
    }
    .help = 请几分钟后重试，或选择其他提供商的模型。
proxy_refused = { $company ->
        [missing] 你网络的代理服务器不让这个连接通过。
       *[other] 你网络的代理服务器不让与 { $company } 的连接通过。
    }
    .help = 请让管理你网络的人允许它。
proxy_sign_in = { $company ->
        [missing] 你网络的代理服务器要求登录，因此无法连接。
       *[other] 你网络的代理服务器要求登录，因此连接不上 { $company }。
    }
    .help = 请让管理你网络的人允许 { -cortexkit } 不登录就通过。
proxy_unreachable = { $company ->
        [missing] 你网络的代理服务器没有回应，因此无法连接。
       *[other] 你网络的代理服务器没有回应，因此连接不上 { $company }。
    }
    .help = 请在电脑的网络设置中检查它的地址，或询问管理你网络的人。
restarted = 还没有完成，“{ -voice-and-media }”就停止或重新启动了。
result_gone = 这个结果已不再保留。
    .help = 结果会保留一天。
routing_unavailable = “{ -ai-model-routing }”没有回应，因此未能选择模型。
    .help = 请稍后重试。
speech_model_missing = { $model ->
        [missing] 电脑上已没有把语音消息转成文字的模型。
       *[other] 电脑上已没有 { $model }，它是把语音消息转成文字的模型。
    }
    .help = 请重新下载，或选择另一个。
spending_approval_open = 这会超出你的一项支出限额，正在等待你的批准。
    .help = 请先回答那个问题，然后重新请求。
spending_limit_reached = 你的一项支出限额已用完。
    .help = { $resets_at ->
        [missing] 请提高限额，或等待下一个周期。
       *[other] 请提高限额，或等待限额重置（{ $resets_at }）。
    }
spending_not_checked = 未能检查你的支出限额。
    .help = 请稍后重试。
spending_refused = “{ -spending-tracker }”没有允许这个请求。
    .help = 请检查你的支出限额。
spending_total_unknown = 目前不知道你的其他电脑支出了多少，因此无法检查你的限额。
    .help = 请在你的其他电脑连接后重试。
spending_unsettled = “{ -spending-tracker }”还在统计你到目前为止的支出，所以暂时无法检查你的限额。
    .help = 请稍后重试。
starting = “{ -voice-and-media }”正在启动。
    .help = 请稍后重试。
stays_on_devices = { $kind ->
        [missing] 根据你的隐私设置，这些内容只留在你自己的设备上。
        [voice_message] 根据你的隐私设置，语音消息只留在你自己的设备上。
        [dictation] 根据你的隐私设置，听写内容只留在你自己的设备上。
        [speech] 根据你的隐私设置，要朗读的文字只留在你自己的设备上。
        [image] 根据你的隐私设置，你的图片请求只留在你自己的设备上。
        [video] 根据你的隐私设置，你的视频请求只留在你自己的设备上。
       *[other] 根据你的隐私设置，这些内容只留在你自己的设备上。
    }
    .help = 如果想为此使用在线服务，请更改这项设置。
too_large_for_model = 内容对这个模型来说太大或太长。
    .help = 请选择另一个模型，或把内容拆开。
too_many_waiting = 等待中的请求太多。
    .help = 请几分钟后重试。
upload_incomplete = 录音或文件没有完整送达。
    .help = 请重新发送。
