use chat_outbox::{
    Awaits, Causes, ForNow, ModelList, NotBack, PausedBy, ROOMS_HUB, To, WaitsFor, WithoutEnd,
};
use chat_words::{HoldForm, facts};
use sentences::{Filling, Millis, Sentence};

use crate::{Help, Page, Says, Step, causes::Room, names::folder, words::waiting as w};

pub(crate) const VAULT_IS_AWAY: &str = "credential_vault_unavailable";

impl Page<'_> {
    pub(crate) fn waiting(
        &self,
        what: &WaitsFor,
        may_have_arrived: bool,
        causes: Option<&Causes>,
    ) -> Says {
        // A later refusal or loss of contact does not settle the earlier try.
        if may_have_arrived
            && matches!(
                what,
                WaitsFor::Computer(_)
                    | WaitsFor::Service(_)
                    | WaitsFor::Restore(_)
                    | WaitsFor::Refusal { .. }
            )
        {
            return self.dropped();
        }
        let l = self.around.language;
        let device = self.around.device.into();
        match what {
            WaitsFor::Computer(_) if self.around.is_offline => {
                Says::new(w::post_offline(l), w::post_offline_text(l, device))
            }
            WaitsFor::Computer(id) => {
                let at = self.at(Some(id));
                Says::new(
                    w::cant_reach(l, at.clone()),
                    w::post_cant_reach_text(l, at, device),
                )
            }
            WaitsFor::Service(id) => {
                let at = self.at(Some(id));
                let told = self.told(causes, Room::ForAny);
                let text = match &told {
                    Some(told) => {
                        w::post_sends_when_it_can(l, Filling::words(told.before_a_promise()))
                    }
                    None => w::post_not_ready_text(l, at.clone()),
                };
                let mut says = Says::new(w::post_not_ready(l, at), text);
                if let Some(told) = &told {
                    told.completes(&mut says);
                }
                says
            }
            WaitsFor::Restore(id) => Says::new(
                w::post_computer_restored(l, self.at(Some(id))),
                w::post_computer_restored_text(l),
            ),
            WaitsFor::Answer(_) => self.dropped(),
            WaitsFor::Place => Says::new(
                w::post_waiting_fonso(l),
                w::post_place_text(l, device, self.recipient()),
            ),
            WaitsFor::Move => Says::new(
                w::post_waiting_fonso(l),
                w::post_move_text(l, self.recipient()),
            ),
            WaitsFor::Agreement(id) => Says::new(
                w::post_agree(l, self.recipient()),
                w::post_agree_text(l, self.at(Some(id)), self.recipient_to()),
            ),
            WaitsFor::Refusal { by, next, until } => self.refusal(by, *next, *until, causes),
            // `message` leaves these out.
            WaitsFor::Files => Says::new(w::post_sending(l), None),
            WaitsFor::Storage => Says::new(w::post_storage(l, device), w::post_storage_text(l)),
        }
    }

    fn dropped(&self) -> Says {
        let l = self.around.language;
        let device = self.around.device.into();
        Says::new(
            w::post_dropped(l),
            match self.to {
                To::Room { .. } => w::post_dropped_room(l, device),
                To::Fonso { .. } | To::Chat { .. } => w::post_dropped_text(l, device),
            },
        )
    }

    fn refusal(
        &self,
        by: &ForNow,
        next: Option<Millis>,
        until: Option<Millis>,
        causes: Option<&Causes>,
    ) -> Says {
        let l = self.around.language;
        let told = self.told(causes, Room::in_a_wait(by));
        // A specific cause can explain how to unblock the account. Only
        // shorten the generic wait, and never describe a deadline as a retry.
        if told.is_none()
            && let Some(at) = next.filter(|at| until.is_none_or(|end| *at < end))
        {
            let short = match by {
                ForNow::AccountLimit => Some(w::short_limit(l)),
                ForNow::NoAccountNow => Some(w::short_no_account(l)),
                ForNow::AccountBusy => Some(w::short_busy(l)),
                _ => None,
            };
            if let Some(short) = short {
                let line = w::post_sends_at(l, Filling::words(short), Filling::time(at));
                return Says::new(line, None).with_help(Self::wait_help(by));
            }
        }
        let reason = match &told {
            Some(told) => told.before_a_promise(),
            None => self.reason(by, false),
        };
        let text = match (next, until) {
            (Some(next), until) if until.is_none_or(|until| next < until) => {
                w::post_sends_at(l, Filling::words(reason), Filling::time(next))
            }
            (_, Some(until)) => {
                w::post_keeps_trying(l, Filling::words(reason), Filling::time(until))
            }
            _ => self.without_end_text(by, reason),
        };
        let mut says = Says::new(self.waiting_title(by), text).with_help(Self::wait_help(by));
        if let Some(told) = &told {
            told.completes(&mut says);
        }
        says
    }

    pub(crate) fn held(&self, awaits: &Awaits) -> Says {
        let l = self.around.language;
        match &awaits.without_end {
            Some(WithoutEnd::Asleep) => {
                Says::new(w::post_waiting_asleep(l, self.recipient()), None)
                    .with_help(Help::Step(Step::OpenFonsos))
            }
            Some(WithoutEnd::Refusal(by)) => Says::new(
                self.waiting_title(by),
                self.without_end_text(by, self.reason(by, false)),
            )
            .with_help(Self::wait_help(by)),
            None => match (awaits.party.as_str(), awaits.reason.as_str()) {
                ("runner", "runner_restart") => Says::new(w::post_restarting(l), None),
                ("runner", VAULT_IS_AWAY) => Says::new(w::post_vault(l, self.computer()), None),
                // The program that runs the Fonso waits for the same as a computer that hasn't taken the message yet, and names its next try
                // or its last moment, too.
                ("runner", "account_limit") => {
                    self.refusal(&ForNow::AccountLimit, awaits.next, awaits.deadline, None)
                }
                ("runner", "spend_check" | "spending_unsettled") => {
                    self.refusal(&ForNow::SpendCheck, awaits.next, awaits.deadline, None)
                }
                (ROOMS_HUB, _) => Says::new(w::post_hub(l), None),
                _ => Says::new(
                    w::post_taken_waits(l, self.computer(), self.recipient_to()),
                    None,
                ),
            },
        }
    }

    fn waiting_title(&self, by: &ForNow) -> Sentence {
        let l = self.around.language;
        match by {
            ForNow::AccountLimit | ForNow::NoAccountNow | ForNow::AccountBusy => {
                w::post_waiting_account(l)
            }
            ForNow::SpendCheck | ForNow::ReplyPaused(_) => w::details_paused(l),
            ForNow::ModelList(_) => w::post_waiting_models(l),
            ForNow::VaultNotOpen => facts::send_hold_line(l, facts::SendHoldLineUntil::Vault),
            ForNow::Restoring { .. } => facts::send_hold_line(l, facts::SendHoldLineUntil::Restore),
            ForNow::Busy => w::post_not_ready(l, self.computer()),
        }
    }

    pub(crate) fn reason(&self, by: &ForNow, stopped: bool) -> Sentence {
        let l = self.around.language;
        use crate::words::stopped as s;
        match (by, stopped) {
            (ForNow::AccountLimit, _) => w::post_limit(l),
            (ForNow::NoAccountNow, false) => w::post_no_account_now(l),
            (ForNow::NoAccountNow, true) => s::stop_no_account_now(l),
            (ForNow::AccountBusy, false) => w::post_busy_account(l),
            (ForNow::AccountBusy, true) => s::stop_busy_account(l),
            (ForNow::SpendCheck, false) => w::post_spend_check(l),
            (ForNow::SpendCheck, true) => s::stop_spend_check_unavailable(l),
            (ForNow::ModelList(list), stopped) => match (list, stopped) {
                (ModelList::Withdrawn, _) => w::post_models_withdrawn(l),
                (ModelList::Unchecked, false) => w::post_models_unchecked(l, self.computer()),
                (ModelList::Unchecked, true) => s::stop_models_unchecked(l, self.computer()),
                (ModelList::Replaced, false) => w::post_models_changed(l),
                (ModelList::Replaced, true) => s::stop_models_changed(l),
                (ModelList::Other, _) => w::post_models_other(l),
            },
            (ForNow::VaultNotOpen, false) => w::post_vault_blocked(l, self.computer()),
            (ForNow::VaultNotOpen, true) => s::stop_vault(l, self.computer()),
            (ForNow::Restoring { reason, path }, _) => self.not_back(*reason, path.as_deref()),
            (ForNow::ReplyPaused(by), _) => self.paused(by),
            (ForNow::Busy, false) => w::post_busy(l, self.computer()),
            (ForNow::Busy, true) => s::stop_busy(l, self.computer()),
        }
    }

    fn without_end_text(&self, by: &ForNow, reason: Sentence) -> Sentence {
        let l = self.around.language;
        // A restart and an unknown pause can outlast the outbox's short wait.
        match by {
            ForNow::VaultNotOpen => facts::send_hold_vault_on(l, self.computer()),
            ForNow::Restoring { .. } => w::post_restore_wait(l, Filling::words(reason)),
            ForNow::ReplyPaused(
                PausedBy::SignIn
                | PausedBy::AccountLimit
                | PausedBy::SpendLimit
                | PausedBy::SpendCheck
                | PausedBy::HeldTool,
            ) => w::post_reply_wait(l, Filling::words(reason)),
            ForNow::ReplyPaused(PausedBy::Restart | PausedBy::Other(_))
            | ForNow::AccountLimit
            | ForNow::NoAccountNow
            | ForNow::AccountBusy
            | ForNow::SpendCheck
            | ForNow::ModelList(_)
            | ForNow::Busy => reason,
        }
    }

    pub(crate) fn not_back(&self, reason: NotBack, path: Option<&str>) -> Sentence {
        let l = self.around.language;
        match reason {
            NotBack::Underway => facts::chat_restoring(l),
            NotBack::NeedsFolder => facts::chat_restore_folder_on(l, self.computer(), folder(path)),
            NotBack::StillUsed => facts::chat_restore_in_use_on(l, self.computer()),
            NotBack::Failing => facts::chat_restore_retrying(l),
            NotBack::NeedsOwner => facts::chat_restore_needs_owner_on(l, self.computer()),
        }
    }

    fn paused(&self, by: &PausedBy) -> Sentence {
        let l = self.around.language;
        let form = HoldForm::Sentence;
        let fonso = self.fonso();
        match by {
            PausedBy::SignIn => facts::send_hold_auth_for(l, fonso, form),
            PausedBy::AccountLimit => facts::send_hold_account_for(l, fonso, form),
            PausedBy::SpendLimit => facts::send_hold_spending_for(l, fonso, form),
            PausedBy::SpendCheck => facts::send_hold_spend_check(l, form),
            PausedBy::HeldTool => facts::send_hold_tool_for(l, fonso, form),
            PausedBy::Restart => facts::send_hold_restart_for(l, fonso, form),
            PausedBy::Other(_) => facts::send_hold_unknown_for(l, fonso, form),
        }
    }

    pub(crate) fn wait_help(by: &ForNow) -> Option<Help> {
        match by {
            ForNow::VaultNotOpen => Some(Help::Step(Step::UnlockVault)),
            ForNow::Restoring { reason, path } => Self::restore_help(*reason, path.as_deref()),
            ForNow::ReplyPaused(by) => match by {
                PausedBy::SignIn => Some(Help::Step(Step::OpenSignIns)),
                PausedBy::SpendLimit => Some(Help::Step(Step::RaiseLimit)),
                PausedBy::HeldTool => Some(Help::Step(Step::OpenApprovals)),
                PausedBy::AccountLimit
                | PausedBy::SpendCheck
                | PausedBy::Restart
                | PausedBy::Other(_) => None,
            },
            ForNow::AccountLimit
            | ForNow::NoAccountNow
            | ForNow::AccountBusy
            | ForNow::SpendCheck
            | ForNow::ModelList(_)
            | ForNow::Busy => None,
        }
    }

    pub(crate) fn restore_help(reason: NotBack, path: Option<&str>) -> Option<Help> {
        match reason {
            NotBack::NeedsFolder => Some(Help::ChooseFolder(path.map(str::to_owned))),
            NotBack::Underway | NotBack::StillUsed | NotBack::Failing | NotBack::NeedsOwner => None,
        }
    }
}
