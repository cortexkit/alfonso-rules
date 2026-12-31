cannot_read_data = “{ -model-catalog }”无权打开自己的数据，因此没有可用的模型。
    .help = 请确认你的用户账户可以打开和修改这些文件，然后重新启动“{ -model-catalog }”。
catalog_installing = “{ -model-catalog }”正在检查并加载目录。完成之前没有可用的模型。
    .help = 如果超过 15 分钟仍未完成，请重新启动“{ -model-catalog }”。
catalog_problem = “{ -model-catalog }”发现目录有问题，会继续自动检查。
    .help = 如果一直这样，请重新启动“{ -model-catalog }”。
catalog_rechecking = “{ -model-catalog }”正在重新检查目录。你的模型仍可使用。
    .help = 如果超过 15 分钟仍未完成，请重新启动“{ -model-catalog }”。
catalog_reloaded = “{ -model-catalog }”发现自己的数据有错误，已重新加载目录。
    .help = 请检查你自己的评分是否完整。
catalog_trust_problem = “{ -model-catalog }”未能检查目录是否仍然可信，会继续自动重试。
    .help = 如果一直这样，请重新启动“{ -model-catalog }”。
catalog_update_slow = 这次目录更新比平时慢。你的模型仍可使用。
    .help = 如果超过 15 分钟仍未完成，请重新启动“{ -model-catalog }”。
catalog_update_unusable = “{ -model-catalog }”无法使用最新的目录更新，会继续自动重试。
    .help = 如果超过一天还是这样，请查看有没有新版本。
catalog_withdrawn = 出于安全原因，这份目录已被撤回，因此没有可用的模型。修正后的目录一发布就会自动加载。
checking = “{ -model-catalog }”正在查找新的模型和价格。现有的仍可使用。
checks_stopped = “{ -model-catalog }”已停止查找新的模型和价格。现有的仍可使用。
    .help = 请重新启动“{ -model-catalog }”。
clock_behind = { $computer ->
        [here] 这台电脑的时钟慢了 { $behind }，因此新价格在这里可能会晚生效。
        [unnamed] 那台电脑的时钟慢了 { $behind }，因此新价格在那里可能会晚生效。
       *[other] { $computer } 的时钟慢了 { $behind }，因此新价格在那里可能会晚生效。
    }
    .help = 请校准时钟。
clock_or_certificate_date = { $computer ->
        [here] “{ -model-catalog }”无法连接。这台电脑的日期或时间可能不对。
        [unnamed] “{ -model-catalog }”无法连接。那台电脑的日期或时间可能不对。
       *[other] “{ -model-catalog }”无法连接。{ $computer } 的日期或时间可能不对。
    }
    .help = 请校准时钟，之后会自动连接。
connection_not_secure = “{ -model-catalog }”无法建立安全连接。
    .help = 如果这个网络有登录页面，请在浏览器中打开。如果是公司网络，可以找 IT 部门帮忙。
could_not_start = “{ -model-catalog }”未能启动，因此没有可用的模型。
    .help = 请重新启动“{ -model-catalog }”。
data_damaged = “{ -model-catalog }”的数据可能已损坏。
    .help = 请恢复一份备份，或从空数据重新开始。目录会自动重新加载，只有你自己的评分、标记和更正来自备份。
data_damaged_closed = “{ -model-catalog }”的数据已损坏，因此没有可用的模型。
    .help = 请恢复一份备份，或从空数据重新开始。目录会自动重新加载，只有你自己的评分、标记和更正来自备份。
data_from_newer_version = 这些数据由更新版本的“{ -model-catalog }”写入，当前运行的版本无法使用，因此没有可用的模型。
    .help = 请安装最新版本。
data_wont_open = “{ -model-catalog }”目前打不开自己的数据，因此没有可用的模型。它会继续自动重试。
    .help = 如果一直这样，请检查磁盘是否还有空间，或重新启动电脑。
disk_full = 磁盘空间不足，无法保存新的模型和价格。
    .help = 请腾出一些空间，之后会自动再次尝试保存。
disk_full_closed = 磁盘已满，“{ -model-catalog }”无法启动，因此没有可用的模型。
    .help = 请腾出一些空间，它会在一分钟内自动启动。
file_not_saved = “{ -model-catalog }”有一个文件无法保存，会继续自动重试。
    .help = 请确认你的用户账户可以修改它的数据文件夹中的文件。
first_catalog_loading = “{ -model-catalog }”正在首次加载目录。模型通常一分钟内就能使用。
news_delayed = 目前，模型和价格的变动可能会稍晚才传到 CortexKit 的其他部分。
own_entries_not_backed_up = 你自己的评分、标记和更正目前可能没有备份。
    .help = 请检查磁盘是否还有空间，以及你的用户账户能否修改“{ -model-catalog }”的文件，然后重新启动“{ -model-catalog }”。
price_history_delayed = 当前的模型和价格已就绪，但价格历史尚未下载完成。“{ -model-catalog }”会继续自动重试。
proxy_unreachable = “{ -model-catalog }”无法通过这个网络的代理服务器。
    .help = 请检查设置中的代理地址。如果是公司网络，可以找 IT 部门帮忙。
restore_needs_update = 备份中的数据来自更新版本的“{ -model-catalog }”，当前运行的版本无法使用。正在换回你之前的数据。
    .help = 请安装最新版本，然后重新恢复。
restore_not_confirmed = “{ -model-catalog }”已经用上备份中的数据，但无法完成恢复。它会继续自动重试。
    .help = 请确认你的用户账户可以修改“{ -model-catalog }”的文件。
restore_unreadable = “{ -model-catalog }”无法使用备份中的数据。正在换回你之前的数据。
server_answer_unusable = “{ -model-catalog }”没有收到服务器的有效回应，会继续自动重试。
    .help = 如果这个网络有登录页面，请在浏览器中打开。否则等一等就好。
server_unreachable = “{ -model-catalog }”连接不上服务器，会继续自动重试。
    .help = 请检查网络连接。如果能打开其他网站，等一等就好。
starting = “{ -model-catalog }”正在启动，模型马上就能使用。
vault_locked = “{ -credential-vault }”已锁定，因此“{ -model-catalog }”无法检查自己的目录，也不提供任何模型。
    .help = { $computer ->
        [here] 请登录这台电脑，或解锁保险库。之后模型会自动恢复。
        [unnamed] 请登录那台电脑，或解锁保险库。之后模型会自动恢复。
       *[other] 请登录 { $computer }，或解锁保险库。之后模型会自动恢复。
    }
vault_not_answering = “{ -model-catalog }”正在等待“{ -credential-vault }”。在保险库回应之前，目录不会提供任何模型。
    .help = 如果一直这样，请重新启动“{ -credential-vault }”或电脑。
