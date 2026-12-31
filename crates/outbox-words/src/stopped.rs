use chat_outbox::{Causes, FileTrouble, ForNow, ModelEnd, To, Why};
use chat_words::{facts, list};
use sentences::{Filling, Of, Sentence};

use crate::{
    Help, Page, Says, Step,
    causes::{Reason, Room},
    names::folder,
    waiting::VAULT_IS_AWAY,
    words::stopped as w,
};

pub(crate) const RESTARTED: &str = "runner_unavailable";

impl Page<'_> {
    pub(crate) fn stopped(&self, why: &Why, causes: Option<&Causes>, in_chat_list: bool) -> Says {
        let told = self.told(causes, Room::after(why));
        let mut says = self.stopped_after(why, told.as_ref(), in_chat_list);
        if let Some(told) = &told {
            // The sentence of a refusal for now has the reason in it already.
            if !matches!(why, Why::Refused { .. }) {
                says.text = Some(told.whole());
            }
            told.completes(&mut says);
        }
        says
    }

    fn stopped_after(&self, why: &Why, told: Option<&Reason>, in_chat_list: bool) -> Says {
        let l = self.around.language;
        let device = self.around.device.into();
        let usual = |text| Says::new(w::stop_title(l), text);
        match why {
            Why::MayHaveArrived => {
                Says::new(w::stop_maybe(l), w::stop_maybe_text(l, self.computer()))
            }
            Why::Refused { by, until } => {
                // Only an entry in the chat's list tells us that the refusal was at the message's turn.
                let reason = match (told, in_chat_list, by) {
                    (Some(told), _, _) if until.is_some() => told.before_a_promise(),
                    (Some(told), _, _) => told.whole(),
                    (None, true, ForNow::AccountLimit) => list::account_limited(l),
                    (None, true, ForNow::NoAccountNow) => list::no_chosen_account(l),
                    (None, true, ForNow::AccountBusy) => list::account_busy(l),
                    (None, _, _) => self.reason(by, true),
                };
                let text = if let Some(at) = until {
                    w::stop_until(l, Filling::words(reason), Filling::time(*at))
                } else {
                    reason
                };
                Says::new(self.unreachable_title(), text).with_help(Self::wait_help(by))
            }
            Why::TakenBack => Says::new(
                w::stop_taken_back(l),
                w::stop_taken_back_text(l, self.recipient_at()),
            ),
            Why::TooLong => usual(w::stop_too_long(l, device)),
            Why::Moved => usual(match self.to {
                To::Fonso { .. } => w::stop_moved(l, device, self.recipient()),
                To::Chat { .. } | To::Room { .. } => {
                    w::stop_not_there(l, self.computer(), self.recipient())
                }
            }),
            Why::NotPaired => Says::new(w::stop_not_paired(l), w::stop_not_paired_text(l, device)),
            Why::ChatNotRunning => usual(w::stop_not_running(l, self.recipient())),
            Why::Paused => usual(w::stop_paused(l, self.recipient())),
            Why::NoAccount => {
                usual(list::no_allowed_account(l)).with_help(Help::Step(Step::OpenSignIns))
            }
            Why::SpendingPlacementChanged => usual(w::stop_spending_placement_changed(l)),
            Why::SpendCheckUnavailable => usual(w::stop_spend_check_unavailable(l)),
            Why::CostDeclined => usual(facts::spend_send_declined(l)),
            Why::NoProgram { harness, is_broken } => {
                let id = self.program_id(harness.as_deref());
                let program = self.known(Of::Program, id);
                let text = if *is_broken {
                    w::stop_program_broken(l, self.computer(), program)
                } else {
                    w::stop_no_program(l, self.computer(), program)
                };
                usual(text).with_help(id.map(|id| Help::InstallProgram(id.to_owned())))
            }
            Why::ProgramSwitchedOff { harness } => {
                let id = self.program_id(harness.as_deref());
                let text = if in_chat_list && id.is_none() {
                    list::program_switched_off(l)
                } else {
                    w::stop_program_switched_off(l, self.computer(), self.known(Of::Program, id))
                };
                usual(text).with_help(id.map(|id| Help::SwitchProgramOn(id.to_owned())))
            }
            Why::NoFolder { path } => usual(w::stop_no_folder(l, folder(path.as_deref())))
                .with_help(Help::ChooseFolder(path.clone())),
            Why::NotRestored { reason, path } => usual(self.not_back(*reason, path.as_deref()))
                .with_help(Self::restore_help(*reason, path.as_deref())),
            Why::NotBackedUp => usual(facts::chat_not_backed_up_on(l, self.computer())),
            Why::WasMoving => usual(list::session_moving(l)),
            Why::ModelGone {
                end,
                provider,
                model,
            } => {
                let text = self.model_gone(*end, provider.as_deref(), model.as_deref());
                usual(text).with_help(Help::Models)
            }
            Why::NotDelivered(reason) => Says::new(
                self.unreachable_title(),
                match reason.as_deref() {
                    Some(RESTARTED) => Some(w::stop_restarted(l, self.recipient())),
                    Some(VAULT_IS_AWAY) => Some(w::stop_vault(l, self.computer())),
                    // The title says all that is known.
                    _ => None,
                },
            )
            .with_help(
                (reason.as_deref() == Some(VAULT_IS_AWAY)).then_some(Help::Step(Step::UnlockVault)),
            ),
            Why::HostRefused(cause) => match cause.as_deref() {
                Some("attachment_unreadable") => usual(w::stop_host_file(l)),
                Some("host_configuration_invalid") => usual(w::stop_host_setup(l)),
                Some("host_version_unsupported") => usual(w::stop_host_version(l)),
                Some("host_policy_refused") => usual(w::stop_host_policy(l)),
                _ => usual(w::stop_host_other(l, self.recipient())),
            },
            Why::Archived => usual(w::stop_archived(l, self.recipient())),
            Why::Released { deleted_at: None } => usual(w::stop_released(l)),
            Why::Released {
                deleted_at: Some(at),
            } => usual(w::stop_released_at(l, Filling::time(*at))),
            Why::NotAllowed => usual(match self.to {
                To::Room { .. } => w::stop_not_allowed_room(l),
                To::Fonso { .. } | To::Chat { .. } => {
                    w::stop_not_allowed(l, self.computer(), device)
                }
            }),
            Why::RunnerRefused => usual(w::stop_runner(l)),
            Why::NotChecked => usual(list::not_checked(l)),
            Why::Invalid => usual(w::stop_invalid(l, self.computer())),
            Why::TooLarge => Says::new(w::stop_too_large(l), w::stop_too_large_text(l)),
            Why::RequestTooLong(size) => usual(w::message_too_long(
                l,
                self.computer(),
                Filling::size(size.max_bytes as u64),
                Filling::size(size.bytes as u64),
            )),
            Why::IdConflict => usual(w::stop_conflict(l, self.computer())),
            Why::Files => Says::new(w::stop_files(l), w::stop_files_text(l, self.computer())),
            Why::File(trouble) => self.file(*trouble),
            Why::RoomEnded => usual(w::stop_room_closed(l, self.room())),
            Why::NotInRoom => usual(w::stop_not_in_room(l, self.room())),
            Why::Unknown => usual(w::stop_unknown(l, self.computer())),
        }
    }

    fn unreachable_title(&self) -> Sentence {
        let l = self.around.language;
        match self.to {
            To::Chat { .. } => w::stop_not_reached_sender_unknown(l),
            To::Fonso { .. } => w::stop_not_reached(l, self.recipient_at()),
            To::Room { .. } => w::stop_not_reached_room(l, self.room()),
        }
    }

    fn model_gone(&self, end: ModelEnd, provider: Option<&str>, model: Option<&str>) -> Sentence {
        let l = self.around.language;
        match end {
            ModelEnd::NotSignedIn => {
                w::stop_model_no_sign_in(l, self.computer(), self.known(Of::Provider, provider))
            }
            ModelEnd::Unknown => {
                let name = provider.zip(model).and_then(|(provider, model)| {
                    let name = self.around.names.model(provider, model)?;
                    let id = format!("{provider}/{model}");
                    (name != model && name != id).then_some(())?;
                    Filling::name(&name, Of::Model, Some(&id))
                });
                w::stop_model_gone(l, self.computer(), name)
            }
        }
    }

    fn file(&self, trouble: FileTrouble) -> Says {
        let l = self.around.language;
        let device = self.around.device.into();
        let rejected = |text| Says::new(w::stop_files(l), text);
        match trouble {
            FileTrouble::TooLarge { limit } => Says::new(
                w::stop_file_too_large(l),
                match limit {
                    Some(limit) => {
                        w::stop_file_too_large_limit(l, self.computer(), Filling::size(limit))
                    }
                    None => w::stop_file_too_large_text(l),
                },
            ),
            FileTrouble::NoSpace => rejected(w::stop_file_no_space(l, self.computer())),
            FileTrouble::NotTaken => rejected(w::stop_file_not_taken(l)),
            FileTrouble::Damaged => rejected(w::stop_file_damaged(l)),
            FileTrouble::Lost => rejected(w::stop_file_lost(l, self.computer())),
            FileTrouble::NotPermitted => rejected(w::stop_file_not_permitted(l, self.computer()))
                .with_help(Help::AllowProjectFiles),
            FileTrouble::FolderChanged => rejected(w::stop_file_folder_changed(l)),
            FileTrouble::FolderUnsafe => rejected(w::stop_file_folder_unsafe(l, self.computer())),
            FileTrouble::NotOnThisDevice => {
                Says::new(w::stop_file_gone(l), w::stop_file_gone_text(l, device))
            }
            FileTrouble::TooMany => {
                Says::new(w::stop_too_many_files(l), w::stop_too_many_files_text(l))
            }
            FileTrouble::TooLargeTogether { limit } => Says::new(
                w::stop_files_too_large(l),
                match limit {
                    Some(limit) => w::stop_files_too_large_limit(l, Filling::size(limit)),
                    None => w::stop_files_too_large_text(l),
                },
            ),
        }
    }
}
