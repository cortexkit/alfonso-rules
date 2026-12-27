certificate_expired = { $services ->
        [missing] 这项服务的证书已过期或尚未生效。
       *[other] 连接不上 { $services }，因为有一个证书已过期或尚未生效。
    }
    .help = { $computer ->
        [here] 请检查这台电脑的日期和时间是否正确。
        [unnamed] 请检查那台电脑的日期和时间是否正确。
       *[other] 请检查 { $computer } 的日期和时间是否正确。
    }
certificate_untrusted = { $services ->
        [missing] 无法与这项服务建立连接，因为它的证书不受信任。
       *[other] 连接不上 { $services }，因为有一个证书不受信任。
    }
    .help = { $computer ->
        [here] 如果你的网络或杀毒软件会查看连接内容，这台电脑也必须信任它的证书。
        [unnamed] 如果你的网络或杀毒软件会查看连接内容，那台电脑也必须信任它的证书。
       *[other] 如果你的网络或杀毒软件会查看连接内容，{ $computer } 也必须信任它的证书。
    }
certificate_wrong_host = { $services ->
        [missing] 回应的是另一台服务器，不是这项服务。
       *[other] 连接不上 { $services }，因为回应的是另一台服务器。
    }
    .help = 请检查地址，或询问管理你网络的人。
proxy_refused = { $services ->
        [missing] 你网络的代理服务器不让这个连接通过。
       *[other] 你网络的代理服务器不让与 { $services } 的连接通过。
    }
    .help = 请让管理你网络的人允许它。
proxy_sign_in = { $services ->
        [missing] 你网络的代理服务器要求登录，因此无法连接。
       *[other] 你网络的代理服务器要求登录，因此连接不上 { $services }。
    }
    .help = 请让管理你网络的人允许 { -cortexkit } 不登录就通过。
proxy_unreachable = { $services ->
        [missing] 你网络的代理服务器没有回应，因此无法连接。
       *[other] 你网络的代理服务器没有回应，因此连接不上 { $services }。
    }
    .help = { $computer ->
        [here] 请在这台电脑的网络设置中检查它的地址，或询问管理你网络的人。
        [unnamed] 请在那台电脑的网络设置中检查它的地址，或询问管理你网络的人。
       *[other] 请在 { $computer } 的网络设置中检查它的地址，或询问管理你网络的人。
    }
sign_in_elsewhere = { $services ->
        [missing] 这个登录保存在你的另一台电脑上，目前连接不上那台电脑。
       *[other] { $services } 的登录保存在你的另一台电脑上，目前连接不上那台电脑。
    }
    .help = 那台电脑开机后就能恢复使用。

asks_each_time = { $tool ->
        [missing] 这个工具可能会删除或破坏内容，因此每次都会询问你。
       *[other] { $tool } 可能会删除或破坏内容，因此每次都会询问你。
    }
busy = “{ -service-connections }”目前太忙。
    .help = 请稍后重试。
catching_up = { $computer ->
        [here] 这台电脑仍在接收你其他电脑上的权限。
        [unnamed] 那台电脑仍在接收你其他电脑上的权限。
       *[other] { $computer } 仍在接收你其他电脑上的权限。
    }
    .help = 请几分钟后重试。
changed_meanwhile = 内容在此期间有了变化，因此没有执行任何操作。
    .help = 请重新查看，再做决定。
check_not_completed = 身份验证没有完成，因此没有更改任何内容。
connection_gone = 这个连接已经不存在。
destination_unusable = { $kind ->
        [email] 这不是可以在这里使用的邮箱地址或域名。
        [web_host] 这不是可以在这里使用的网站地址。
       *[other] 这个内容不能在这里使用。
    }
device_unknown = { $computer ->
        [here] 这台电脑还不认识你的设备。
        [unnamed] 那台电脑还不认识你的设备。
       *[other] { $computer } 还不认识你的设备。
    }
    .help = 请几分钟后重试。两者都需要在线。
email_allowed_on_card = 这里不能允许发送邮件。
    .help = 请在邮件的批准卡片上允许，或在这里禁止。
fonso_gone = { $fonso ->
        [missing] 这个 Fonso 已经不存在。
        [unnamed] 这个 Fonso 已经不存在。
       *[other] { $fonso } 已经不存在。
    }
fonsos_unavailable = “{ -fonsos-and-projects }”没有回应，因此无法显示你的 Fonso。
    .help = 请稍后重试。
forbidden_everywhere = { $target ->
        [missing] 你已在所有电脑上禁止这样做。
       *[other] 你已在所有电脑上禁止 { $target }。
    }
    .help = 请先解除这项禁止。
forbidden_here = { $target ->
        [missing] 你已禁止这样做。
       *[other] 你已禁止 { $target }。
    }
    .help = 请先解除这项禁止。
keys_not_allowed = “{ -service-connections }”没有权限查看你在保险库中的密钥。
    .help = 请查看“{ -service-connections }”的权限。
key_gone = 你选择的密钥已经不存在。
    .help = 请选择另一个，或重新保存它。
keys_unavailable = “{ -credential-vault }”没有回应，因此无法读取你的密钥。
    .help = 请稍后重试。
local_program_changed = 你查看之后，这个程序的设置有了变化。
    .help = 请先重新查看，再决定是否允许。
local_program_gone = 设置中已经没有这个程序。
local_programs_failed = { $computer ->
        [here] 由于 { -cortexkit } 出错，无法显示这台电脑上提供工具的程序。
        [unnamed] 由于 { -cortexkit } 出错，无法显示那台电脑上提供工具的程序。
       *[other] 由于 { -cortexkit } 出错，无法显示 { $computer } 上提供工具的程序。
    }
    .help = 请查看有没有新版本。
local_programs_unavailable = { $computer ->
        [here] { -cortexkit } 的一个部分负责启动这台电脑上提供工具的程序，但目前连接不上它。
        [unnamed] { -cortexkit } 的一个部分负责启动那台电脑上提供工具的程序，但目前连接不上它。
       *[other] { -cortexkit } 的一个部分负责启动 { $computer } 上提供工具的程序，但目前连接不上它。
    }
    .help = 请稍后重试。
only_on_this_computer = { $computer ->
        [here] 这只能在这台电脑上的 Alfonso 应用中进行。
        [unnamed] 这只能在那台电脑上的 Alfonso 应用中进行。
       *[other] 这只能在 { $computer } 上的 Alfonso 应用中进行。
    }
permission_outdated = 你确认的内容已不是最新的，因此没有允许任何操作。
    .help = 请重新打开，再确认一次。
plugin_gone = { $plugin ->
        [missing] 电脑上已经没有这个插件。
       *[other] 电脑上已经没有插件 { $plugin }。
    }
public_mail_domain = 任何人都可以拥有 { $domain } 的邮箱地址，因此不能允许整个域名。
    .help = 请改为允许单个地址。
server_already_added = 你已经添加过这个服务器。
server_name_taken = 你添加的另一个服务器已经使用这个名称。
    .help = 请选择另一个名称。
shared_permissions_full = 适用于你所有电脑的权限已满，无法再添加。
    .help = 请撤销一些不再需要的权限。
too_many_rules = 这项服务的规则太多，无法全部显示。
    .help = 请移除一些不再需要的规则。
tool_changed = 服务在此期间更改了 { $tool }。
    .help = 请先重新查看，再决定是否允许。
tool_gone = 服务已不再提供 { $tool }。
tool_off = { $tool ->
        [missing] 这个工具已关闭，因此没有可以允许的内容。
       *[other] { $tool } 已关闭，因此没有可以允许的内容。
    }
    .help = 请先开启它。
tool_returns_secrets = { $tool } 会给出密码或密钥，因此不能允许它。

plugin_conflicts = { $other ->
        [missing] { $name ->
                [missing] 这个插件使用的一个名称已被占用。
               *[other] 这个插件使用的名称 { $name } 已被占用。
            }
       *[other] { $name ->
                [missing] { $other } 的工具已经使用了相同的名称。
               *[other] { $other } 已经使用名称 { $name }。
            }
    }
    .help = { $other ->
        [missing] 只有这个插件的发布者可以更改名称。
       *[other] 请先移除 { $other }。
    }
plugin_damaged = 这个插件的文件与发布者签名的文件不符，因此没有安装。
    .help = 请稍后重试。
plugin_invalid = 这个插件有一个只有发布者才能修复的错误。
plugin_review_slow = 检查这个插件用时太长。
    .help = 请重试。
plugin_unreadable = 未能读取这个插件的文件。
    .help = 请稍后重试。
sign_in_only_cortexkit = 目前只有来自 { -cortexkit } 的插件才能使用这类登录。
too_many_fonsos = 你的 Fonso 太多，一个问题里列不下。
    .help = 请让不再需要的 Fonso 退休。
too_many_plugins = 一次选择的插件太多。
    .help = 请少选一些。

answer_not_passed_on = { $computer ->
        [here] 你的其他电脑看不到哪些权限在这台电脑上有效，因为“{ -connected-devices }”已有一个多小时没有传递这项信息。
        [unnamed] 你的其他电脑看不到哪些权限在那台电脑上有效，因为“{ -connected-devices }”已有一个多小时没有传递这项信息。
       *[other] 你的其他电脑看不到哪些权限在 { $computer } 上有效，因为“{ -connected-devices }”已有一个多小时没有传递这项信息。
    }
    .help = 请检查“{ -connected-devices }”是否在运行。
bot_app_inactive = GitHub 机器人 { $bot } 还不能使用，因为它的登录没有生效。
    .help = 如果它在 GitHub 上的应用已被删除，请给这个 Fonso 一个新的机器人。
bot_has_several_apps = { $fonso ->
        [unnamed] GitHub 机器人 { $bot } 还不能使用：它的 Fonso 有多个新机器人，而一个 Fonso 只能有一个。
       *[other] GitHub 机器人 { $bot } 还不能使用：{ $fonso } 有多个新机器人，而一个 Fonso 只能有一个。
    }
    .help = 请删除你不需要的机器人。
bot_has_several_owners = { $fonso ->
        [unnamed] 某个 Fonso 的 GitHub 机器人拥有多个所有者（{ $owners }）的代码仓库权限，因此它不会有任何变化。
       *[other] { $fonso } 的 GitHub 机器人拥有多个所有者（{ $owners }）的代码仓库权限，因此它不会有任何变化。
    }
    .help = 请撤销已经不正确的权限。在此之前，机器人会保留现有的权限。
bot_identity_taken = { $computer ->
        [here] GitHub 机器人 { $bot } 不能使用，因为这台电脑上已有一个身份相同的机器人。
        [unnamed] GitHub 机器人 { $bot } 不能使用，因为那台电脑上已有一个身份相同的机器人。
       *[other] GitHub 机器人 { $bot } 不能使用，因为 { $computer } 上已有一个身份相同的机器人。
    }
    .help = 请删除你不需要的那个。
bot_is_second = { $fonso ->
        [unnamed] GitHub 机器人 { $bot } 不能使用：它的 Fonso 已经有 { $other }，而一个 Fonso 只能有一个。
       *[other] GitHub 机器人 { $bot } 不能使用：{ $fonso } 已经有 { $other }，而一个 Fonso 只能有一个。
    }
    .help = 请删除你不需要的那个。
bot_permissions_waiting = { $computer ->
        [here] GitHub 机器人的新权限在这台电脑上还没有生效。
        [unnamed] GitHub 机器人的新权限在那台电脑上还没有生效。
       *[other] GitHub 机器人的新权限在 { $computer } 上还没有生效。
    }
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。你以前允许的内容仍然有效。
bus_unreachable = “{ -service-connections }”已有 { $for } 连接不上“{ -message-bus }”。你的 Fonso 会晚一些收到通知。
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。
denial_not_passed_on = 你的一项禁止在其他电脑上可能还没有生效，因为“{ -connected-devices }”还没有把它传过去。
    .help = 请检查“{ -connected-devices }”是否在运行。在它传过去之前，请直接在其他电脑上禁止。
fault_recovered = “{ -service-connections }”出过错，已自行修复。
github_app_sign_in = 收不到 GitHub 的通知，因为 { -cortexkit } 的 GitHub 应用已断开连接。
    .help = 请重新连接 GitHub。
github_key_sign_in = { $repositories ->
        [missing] GitHub 不再接受已保存的密钥，因此 Fonso 无法读取失败构建的日志。
       *[other] GitHub 不再接受已保存的密钥，因此收不到来自 { $repositories } 的消息。
    }
    .help = 请保存一个新密钥。
hub_unreachable = { $computer ->
        [here] GitHub 的通知已有 { $for } 无法送达这台电脑。它们会晚一些到。
        [unnamed] GitHub 的通知已有 { $for } 无法送达那台电脑。它们会晚一些到。
       *[other] GitHub 的通知已有 { $for } 无法送达 { $computer }。它们会晚一些到。
    }
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。
newer_version_for_denial = { $computer ->
        [here] 你在另一台电脑上的一项禁止无法在这台电脑上读取，因此在这里没有生效。
        [unnamed] 你的一项禁止无法在那台电脑上读取，因此在那里没有生效。
       *[other] 你在另一台电脑上的一项禁止无法在 { $computer } 上读取，因此在那里没有生效。
    }
    .help = 请更新“{ -service-connections }”。
newer_version_for_device = { $computer ->
        [here] 你的一台设备或电脑无法在这台电脑上得到验证。
        [unnamed] 你的一台设备或电脑无法在那台电脑上得到验证。
       *[other] 你的一台设备或电脑无法在 { $computer } 上得到验证。
    }
    .help = { $computer ->
        [here] 请更新“{ -service-connections }”。在此之前，用那台设备确认的新权限在这里不生效。以前的权限仍然有效。
        [unnamed] 请更新“{ -service-connections }”。在此之前，用那台设备确认的新权限在那里不生效。以前的权限仍然有效。
       *[other] 请更新“{ -service-connections }”。在此之前，用那台设备确认的新权限在那里不生效。以前的权限仍然有效。
    }
not_watching = 你的电脑都没有关注 GitHub 的动态，因此收不到那里的通知。
    .help = 如果超过一分钟还是这样，请选定由哪台电脑关注 GitHub 的动态，并在那台电脑上运行命令。
notices_failing = 目前无法把通知传给你的 Fonso。它会自动重试。
notices_skipped = 有 { $count } 条通知未能传递，已跳过。
notices_stopped = 通知不再传给你的 Fonso。
    .help = 请重新启动“{ -service-connections }”。
reading_fails = { $subject ->
        [builds] 无法在 GitHub 上读取 { $repositories } 的构建，因此没有相关通知。
        [issues] 无法在 GitHub 上读取 { $repositories } 的议题，因此没有相关通知。
        [pull_requests] 无法在 GitHub 上读取 { $repositories } 的拉取请求，因此没有相关通知。
        [releases] 无法在 GitHub 上读取 { $repositories } 的发布版本，因此没有相关通知。
       *[other] 无法在 GitHub 上读取 { $repositories } 的某些内容，因此没有相关通知。
    }
    .help = 每小时会重试一次。如果一直这样，已保存的密钥可能缺少 GitHub 上的某项权限。
relay_not_for_account = 你的账户不能通过 { -cortexkit } 接收 GitHub 的通知。
    .help = 请重新连接 GitHub。
relay_replaced = GitHub 的通知现在由你的另一台电脑接收。
relay_sign_in = { -cortexkit } 不再接受用于 GitHub 通知的登录。
    .help = 请重新连接 GitHub。
relay_silent = 目前 GitHub 的通知不会立即送达，而是每隔几分钟查看一次。
relay_unreachable = 目前收不到 GitHub 的通知。
    .help = 它会自动重试。通知最多保留 7 天，之后就会丢失。
removal_not_passed_on = 你撤销的一项权限在其他电脑上可能仍然有效，因为“{ -connected-devices }”已有一个多小时没有把这次撤销传过去。
    .help = 请检查“{ -connected-devices }”是否在运行。在它传过去之前，请直接在其他电脑上撤销这项权限。
repositories_unknown = 无法关注 { $repositories } 的动态，因为“GitHub Actions”连接已被移除。
    .help = 请移除已保存的 GitHub 密钥，然后重新保存。
repositories_unreadable = 已保存的 GitHub 密钥无法读取 { $repositories }，因此收不到那里的通知。
    .help = 请在 GitHub 上授予这个密钥访问权限，或保存另一个密钥。
service_changed_tools = { $affects ->
        [notices] { $service } 更改了“{ -service-connections }”需要的内容，因此来自那里的一些通知无法送达。
        [code_search] { $service } 更改了“{ -service-connections }”需要的内容，因此无法搜索公开代码。
       *[other] { $service } 更改了“{ -service-connections }”需要的内容，因此无法用它进行网页搜索。
    }
    .help = 请更新“{ -service-connections }”。
service_lost_tools = { $affects ->
        [notices] { $service } 目前没有提供“{ -service-connections }”需要的内容，因此来自那里的一些通知无法送达。
        [code_search] { $service } 目前没有提供“{ -service-connections }”需要的内容，因此无法搜索公开代码。
       *[other] { $service } 目前没有提供“{ -service-connections }”需要的内容，因此无法用它进行网页搜索。
    }
sign_in_broken = { $services } 的登录或密钥已失效。
    .help = 请重新登录，或重新保存密钥。
starting = “{ -service-connections }”正在启动。
vault_too_old = GitHub 机器人无法使用，因为“{ -credential-vault }”的版本太旧，不适用于这个版本的“{ -service-connections }”。
    .help = 请更新“{ -credential-vault }”。
watched_elsewhere = { $watcher ->
        [missing] 你的另一台电脑正在关注 GitHub 的动态。
        [unnamed] 你的另一台电脑正在关注 GitHub 的动态。
       *[other] { $watcher } 正在为你的所有电脑关注 GitHub 的动态。
    }
watching_not_allowed = 还没有开始关注 GitHub 的动态，因为“{ -fonsos-and-projects }”没有允许。
    .help = 通常用不了一分钟。
watching_stalled = 已有 { $for } 没有查看 GitHub 和其他服务的动态。
    .help = 如果一直这样，请让 { -cortexkit } 自行检查。
watching_stopped = 不再关注 GitHub 和其他服务的动态。
    .help = 请重新启动“{ -service-connections }”。
watching_through_app = { $watched ->
        [missing] 正在通过 { -cortexkit } 的应用关注 GitHub 的动态。
       *[other] { $repositories ->
                [missing] 正在通过 { -cortexkit } 的应用关注 GitHub 的动态。
               *[other] 正在通过 { -cortexkit } 的 GitHub 应用关注 { $repositories } 个代码仓库中的 { $watched } 个。
            }
    }

add_local_servers = { $computer ->
        [here] { $servers } 曾在你以前的电脑上运行，还不能在这台电脑上启动。
        [unnamed] { $servers } 曾在你以前的电脑上运行，还不能在那台电脑上启动。
       *[other] { $servers } 曾在你以前的电脑上运行，还不能在 { $computer } 上启动。
    }
    .help = 请用原来的名称重新添加为 MCP 服务器。

catalog_unreadable = “{ -service-connections }”无法启动，因为读不出存放各项服务的文件。
    .help = 请让 { -cortexkit } 重新放好这些文件。
list_damaged = “{ -service-connections }”无法启动，因为已撤销权限的列表已损坏（{ $files }）。
    .help = 请把损坏的文件移出 { $folder }，然后重新启动“{ -service-connections }”。如果你恢复过较旧的数据库，请随后立即检查你的权限：一些已撤销的权限可能重新生效。
