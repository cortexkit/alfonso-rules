catalog_not_confirmed = “{ -model-catalog }”正在检查并加载模型列表。完成之前没有可用的模型。
    .help = { $computer ->
        [here] 请一分钟后重试。如果超过 15 分钟仍未完成，请在这台电脑上重新启动“{ -model-catalog }”。
        [unnamed] 请一分钟后重试。如果超过 15 分钟仍未完成，请在那台电脑上重新启动“{ -model-catalog }”。
       *[other] 请一分钟后重试。如果超过 15 分钟仍未完成，请在 { $computer } 上重新启动“{ -model-catalog }”。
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
        [here] 请几分钟后重试。如果一直这样，请在这台电脑上重新启动“{ -model-catalog }”。
        [unnamed] 请几分钟后重试。如果一直这样，请在那台电脑上重新启动“{ -model-catalog }”。
       *[other] 请几分钟后重试。如果一直这样，请在 { $computer } 上重新启动“{ -model-catalog }”。
    }
catalog_withdrawn = 出于安全原因，模型列表已被撤回，因此没有可用的模型。修正后的列表一发布就会自动加载。
    .help = 请查看“{ -model-catalog }”有没有新版本。
keys_withheld = { $category ->
        [llm-gateway] “{ -ai-model-routing }”没有权限查看你为 OpenRouter 等服务保存了哪些密钥。这类服务会把请求转给多家 AI 提供商。
        [media-provider] “{ -ai-model-routing }”没有权限查看你为图像、视频和语音保存了哪些密钥。
       *[other] “{ -ai-model-routing }”没有权限查看你为 Anthropic 等 AI 提供商保存了哪些密钥。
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
logins_loading = “{ -ai-model-routing }”还在加载登录和密钥。
    .help = 请稍后重试。
logins_missing = “{ -ai-model-routing }”没有找到可以使用的登录或密钥。
    .help = 请登录一个 AI 提供商，或保存一个密钥。
logins_stale = “{ -ai-model-routing }”无法使用自己的登录和密钥列表，因为这份列表已经过期。
    .help = { $computer ->
        [here] 请稍后重试。如果一直这样，请检查“{ -credential-vault }”是否在这台电脑上运行。
        [unnamed] 请稍后重试。如果一直这样，请检查“{ -credential-vault }”是否在那台电脑上运行。
       *[other] 请稍后重试。如果一直这样，请检查“{ -credential-vault }”是否在 { $computer } 上运行。
    }
prices_pending = 模型的价格还没有加载，因此无法开始新的请求。
    .help = 请稍后重试。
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
spending_approval_pending = 这个请求正在等待允许更多支出。
    .help = 请查看待处理的批准请求。
spending_check_refused = 支出检查没有允许这个请求。
    .help = 请检查支出设置。
spending_limit = { $until ->
        [missing] 支出限额阻止了这个请求。
       *[other] 支出限额阻止了这个请求。下一个周期开始于 { $until }。
    }
    .help = 请查看限额，或等待下一个支出周期。
spending_totals_unavailable = 未能检查其他电脑上的支出。
    .help = 请检查那些电脑的连接。
