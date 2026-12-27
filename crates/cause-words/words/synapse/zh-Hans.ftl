busy = “{ -local-ai-engine }”目前太忙。
    .help = 请稍后重试。
could_not_start = “{ -local-ai-engine }”无法启动。
    .help = 它会自动重试。如果不起作用，请让 { -cortexkit } 自行检查。
data_from_newer_version = 更新版本的“{ -local-ai-engine }”已经更改了数据，因此当前版本无法启动。
    .help = 请更新 { -cortexkit }。
data_in_use = 另一个程序正在使用“{ -local-ai-engine }”的数据，因此它无法启动。
    .help = 它会自动重试。如果一直这样，请重新启动电脑。
data_replaced = “{ -local-ai-engine }”的数据库曾经损坏，已换成新的。
    .help = 你什么都不用做，已下载的模型都找回来了。如果再次出现，请找人检查磁盘。
data_unusable = “{ -local-ai-engine }”的数据库无法使用，因此它无法启动。
    .help = 请检查你的用户账户能否修改 { -cortexkit } 的文件，以及磁盘是否正常。它会自动重试。
disk_full = 磁盘已满，因此“{ -local-ai-engine }”无法启动。
    .help = 请腾出一些空间，它随后会自动启动。
download_certificate_refused = { $computer ->
        [here] 下载 { $model } 时收到的证书不受这台电脑信任。
        [unnamed] 下载 { $model } 时收到的证书不受那台电脑信任。
       *[other] 下载 { $model } 时收到的证书不受 { $computer } 信任。
    }
    .help = 公司网络可能会造成这种情况。请询问管理你网络的人，或在另一个网络中下载模型。
download_damaged = { $model } 的一个文件在下载中损坏，已被删除。
    .help = 请重新开始下载。已完整下载的文件会保留。
download_interrupted = “{ -local-ai-engine }”重新启动了，因此 { $model } 的下载中断。
    .help = 请重新开始下载。它会从停止的地方接着下载。
download_lost_connection = 网络连接一再中断，因此 { $model } 的下载已停止。
    .help = 请在网络好转后重新开始。它会从停止的地方接着下载。
download_refused = { $status ->
        [missing] 提供 { $model } 的网站拒绝了下载。
       *[other] 提供 { $model } 的网站拒绝了下载（{ $status }）。
    }
    .help = 请稍后重试。它会从停止的地方接着下载。
engine_part_missing = { $computer ->
        [here] 这台电脑上缺少“{ -local-ai-engine }”的一个部分，因此部分或全部模型无法运行。
        [unnamed] 那台电脑上缺少“{ -local-ai-engine }”的一个部分，因此部分或全部模型无法运行。
       *[other] { $computer } 上缺少“{ -local-ai-engine }”的一个部分，因此部分或全部模型无法运行。
    }
    .help = 请让 { -cortexkit } 安装缺少的部分。
gpu_check_failed = 显卡驱动程序没有回应，因此“{ -local-ai-engine }”无法使用显卡。
    .help = 请重新启动电脑。如果再次出现，请更新显卡驱动程序。
gpu_driver_old = NVIDIA 驱动程序太旧，不适用于“{ -local-ai-engine }”。
    .help = 请更新到 { $needed } 或更新的版本。
gpu_restart_needed = NVIDIA 驱动程序已更新，但此后还没有重新启动电脑。
    .help = 请重新启动电脑。
memory_full = { $model ->
        [missing] { $memory ->
                [missing] 目前没有足够的内存来运行这个模型。
                [graphics] 显卡目前没有足够的显存来运行这个模型。
                [computer] { $computer ->
                        [here] 这台电脑目前没有足够的内存来运行这个模型。
                        [unnamed] 那台电脑目前没有足够的内存来运行这个模型。
                       *[other] { $computer } 目前没有足够的内存来运行这个模型。
                    }
               *[other] 目前没有足够的内存来运行这个模型。
            }
       *[other] { $memory ->
                [missing] 目前没有足够的内存来运行 { $model }。
                [graphics] 显卡目前没有足够的显存来运行 { $model }。
                [computer] { $computer ->
                        [here] 这台电脑目前没有足够的内存来运行 { $model }。
                        [unnamed] 那台电脑目前没有足够的内存来运行 { $model }。
                       *[other] { $computer } 目前没有足够的内存来运行 { $model }。
                    }
               *[other] 目前没有足够的内存来运行 { $model }。
            }
    }
    .help = 请关闭占用大量内存的程序，例如游戏，然后重试。
model_check_failed = { $computer ->
        [here] { $model } 在这台电脑上的测试结果不正确，因此这里没有使用它。
        [unnamed] { $model } 在那台电脑上的测试结果不正确，因此那里没有使用它。
       *[other] { $model } 在 { $computer } 上的测试结果不正确，因此那里没有使用它。
    }
    .help = 请移除这个模型，然后重新下载。如果不起作用，请选择另一个模型。
model_downloading = { $model } 仍在下载。
model_getting_ready = { $model ->
        [missing] 模型仍在准备中。
       *[other] { $model } 仍在准备中。
    }
    .help = { $left ->
        [missing] 请稍后重试。
       *[other] 大约还需要 { $left }，请到时重试。
    }
model_in_use = { $model } 正在使用中。
    .help = 请等相关工作完成后重试。
model_not_downloaded = { $computer ->
        [here] 这台电脑上还没有 { $model }。
        [unnamed] 那台电脑上还没有 { $model }。
       *[other] { $computer } 上还没有 { $model }。
    }
    .help = 请先下载它。
model_paused = { $until ->
        [missing] Neural Engine 上的模型已暂停。
       *[other] Neural Engine 上的模型已暂停，直到 { $until }。
    }
    .help = 暂停会自动结束。
model_resting = { $model ->
        [missing] 模型连续崩溃了两次，现在暂停使用。
       *[other] { $model } 连续崩溃了两次，现在暂停使用。
    }
    .help = { $until ->
        [missing] 十分钟后可以再次使用。
       *[other] { $until } 之后可以再次使用。
    }
model_too_big = { $memory ->
        [missing] { $model } 需要的内存超出了现有的内存。
        [graphics] { $model } 需要的显存超出了显卡的容量。
        [computer] { $computer ->
                [here] { $model } 需要的内存超出了这台电脑的容量。
                [unnamed] { $model } 需要的内存超出了那台电脑的容量。
               *[other] { $model } 需要的内存超出了 { $computer } 的容量。
            }
       *[other] { $model } 需要的内存超出了现有的内存。
    }
    .help = 请选择一个较小的模型。
model_unknown = “{ -local-ai-engine }”没有名为 { $asked_for } 的模型。
    .help = 请选择另一个。
models_folder_unusable = 存放模型的文件夹无法使用，因此“{ -local-ai-engine }”无法启动。
    .help = 请检查驱动器是否已连接，以及你的用户账户能否修改这个文件夹。它会自动重试。
no_model_for_task = { $task ->
        [ranking] { $computer ->
                [here] 这台电脑上还没有用来给搜索结果排序的模型。
                [unnamed] 那台电脑上还没有用来给搜索结果排序的模型。
               *[other] { $computer } 上还没有用来给搜索结果排序的模型。
            }
        [search] { $computer ->
                [here] 这台电脑上还没有用来按含义搜索的模型。
                [unnamed] 那台电脑上还没有用来按含义搜索的模型。
               *[other] { $computer } 上还没有用来按含义搜索的模型。
            }
       *[other] { $computer ->
                [here] 这台电脑上还没有可以用于此事的模型。
                [unnamed] 那台电脑上还没有可以用于此事的模型。
               *[other] { $computer } 上还没有可以用于此事的模型。
            }
    }
    .help = 请先下载一个。
no_room_for_model = 磁盘空间不足，放不下 { $model }。
    .help = { $needed ->
        [missing] 请腾出一些空间，然后重试。
       *[other] { $free ->
                [missing] 它需要 { $needed }。请腾出一些空间，然后重试。
               *[other] 它需要 { $needed }，目前可用 { $free }。请腾出一些空间，然后重试。
            }
    }
no_usable_gpu = { $computer ->
        [here] 这台电脑没有“{ -local-ai-engine }”可以使用的显卡。
        [unnamed] 那台电脑没有“{ -local-ai-engine }”可以使用的显卡。
       *[other] { $computer } 没有“{ -local-ai-engine }”可以使用的显卡。
    }
    .help = 如果它有 NVIDIA、AMD 或 Intel 的显卡，请安装最新的驱动程序。
recordings_folder_unusable = 存放录音的文件夹无法使用，因此“{ -local-ai-engine }”无法启动。
    .help = 请检查你的用户账户能否修改 { -cortexkit } 的文件，以及磁盘是否正常。它会自动重试。
text_too_long = 这段文字对模型来说太长。
    .help = 请使用较短的文字。
took_too_long = “{ -local-ai-engine }”没有及时回应。
    .help = 请重试。电脑不忙时会更快。
work_crashed = 模型在处理时崩溃了。
    .help = 请重试。如果每次都失败，原因就是这段文字或录音。
work_interrupted = “{ -local-ai-engine }”在完成之前重新启动了。
    .help = 请重新开始。
