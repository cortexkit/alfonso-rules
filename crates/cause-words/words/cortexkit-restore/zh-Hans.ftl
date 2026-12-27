folder_unreadable = 这个部分的数据已从备份中取出，但取出的这份副本无法读取，因此没有替换它在电脑上的数据。
    .help = 请重新开始恢复你的数据，这样会再次从备份中取出数据。
here_unreadable = { $computer ->
        [here] 这台电脑上已经有这个部分的数据，但无法读取，因此没有替换这些数据。
        [unnamed] 那台电脑上已经有这个部分的数据，但无法读取，因此没有替换这些数据。
       *[other] { $computer } 上已经有这个部分的数据，但无法读取，因此没有替换这些数据。
    }
    .help = 请让 { -cortexkit } 自行检查，找出问题所在。
in_use = 这个部分的数据仍在使用中，因此没有替换这些数据。
    .help = 请稍后重试。
no_destination = { -cortexkit } 不知道备份中这个部分的数据应该放到哪里，因此没有替换这个部分的数据。这是我们的问题，不是你的问题。
    .help = 请发送一份诊断报告，以便找出原因。
no_room = 磁盘上没有足够的可用空间，放不下备份中这个部分的数据。
    .help = { $needs_bytes ->
        [missing] 请腾出一些空间，然后重试。
       *[other] { $free_bytes ->
            [missing] 它需要 { $needs_bytes }。请腾出一些空间，然后重试。
           *[other] 它需要 { $needs_bytes }，目前可用 { $free_bytes }。请腾出一些空间，然后重试。
        }
    }
other_module = 从备份中取出的内容属于 { -cortexkit } 的另一个部分，因此没有使用。这是我们的问题，不是你的问题。
    .help = 请发送一份诊断报告，以便找出原因。
plan_changed = { $computer ->
        [here] 在你确认要删除的内容之后，这台电脑上有了变化，因此没有删除这个部分的数据。
        [unnamed] 在你确认要删除的内容之后，那台电脑上有了变化，因此没有删除这个部分的数据。
       *[other] 在你确认要删除的内容之后，{ $computer } 上有了变化，因此没有删除这个部分的数据。
    }
    .help = 请查看现在会删除哪些内容。如果全都不需要，请再确认一次。
run_unknown = { -cortexkit } 找不到这一步属于哪次恢复，因此没有替换这个部分的数据。这是我们的问题，不是你的问题。
    .help = 请发送一份诊断报告，以便找出原因。
undelivered = { $computer ->
        [here] { $module ->
            [missing] { $to_computer ->
                [missing] 这台电脑上还有内容等待发送给 { -cortexkit } 的另一个部分或另一台电脑。为了不丢失它，没有替换任何内容。
                [unnamed] 这台电脑上还有内容等待发送给另一台电脑。为了不丢失它，没有替换任何内容。
               *[other] 这台电脑上还有内容等待发送给 { $to_computer }。为了不丢失它，没有替换任何内容。
            }
           *[other] 这台电脑上还有内容等待发送给“{ $module }”。为了不丢失它，没有替换任何内容。
        }
        [unnamed] { $module ->
            [missing] { $to_computer ->
                [missing] 那台电脑上还有内容等待发送给 { -cortexkit } 的另一个部分或另一台电脑。为了不丢失它，没有替换任何内容。
                [unnamed] 那台电脑上还有内容等待发送给另一台电脑。为了不丢失它，没有替换任何内容。
               *[other] 那台电脑上还有内容等待发送给 { $to_computer }。为了不丢失它，没有替换任何内容。
            }
           *[other] 那台电脑上还有内容等待发送给“{ $module }”。为了不丢失它，没有替换任何内容。
        }
       *[other] { $module ->
            [missing] { $to_computer ->
                [missing] { $computer } 上还有内容等待发送给 { -cortexkit } 的另一个部分或另一台电脑。为了不丢失它，没有替换任何内容。
                [unnamed] { $computer } 上还有内容等待发送给另一台电脑。为了不丢失它，没有替换任何内容。
               *[other] { $computer } 上还有内容等待发送给 { $to_computer }。为了不丢失它，没有替换任何内容。
            }
           *[other] { $computer } 上还有内容等待发送给“{ $module }”。为了不丢失它，没有替换任何内容。
        }
    }
    .help = 等待不会让你丢失任何内容。请等内容送达后再重试恢复。
update_required = { $computer ->
        [here] 创建备份的 { -cortexkit } 版本比这台电脑上的版本新，因此这些数据暂时还不能恢复。
        [unnamed] 创建备份的 { -cortexkit } 版本比那台电脑上的版本新，因此这些数据暂时还不能恢复。
       *[other] 创建备份的 { -cortexkit } 版本比 { $computer } 上的版本新，因此这些数据暂时还不能恢复。
    }
    .help = 请检查是否有更新。
would_delete = { $computer ->
        [here] 如果继续恢复，这台电脑上这个部分的某些数据将被删除。你还没有确认，因此这些数据没有被删除。
        [unnamed] 如果继续恢复，那台电脑上这个部分的某些数据将被删除。你还没有确认，因此这些数据没有被删除。
       *[other] 如果继续恢复，{ $computer } 上这个部分的某些数据将被删除。你还没有确认，因此这些数据没有被删除。
    }
    .help = 请查看会删除哪些内容。如果全都不再需要，请确认。
