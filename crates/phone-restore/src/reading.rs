use crate::{
    Order, Problem, Reading, Restore, Source, Tick,
    wire::{self, Checklist, Member, Snapshot},
};

const PAUSE: i64 = 5_000;

impl Restore {
    /// The connection or its offered operations changed. Unknown offers do not erase the last reading.
    pub fn connection(
        &mut self,
        source: Option<Source>,
        read_withdrawn: bool,
        can_tick: bool,
        new_session: bool,
    ) -> Vec<Order> {
        let source = if read_withdrawn { None } else { source };
        self.can_tick = can_tick;
        if source.is_none() || new_session {
            self.checklist_current = false;
        }
        if read_withdrawn {
            self.run = None;
            self.todo = None;
            self.progress = None;
            self.retire_ticks();
            self.refresh = false;
        }
        if self.source == source && !new_session {
            return Vec::new();
        }
        self.source = source;
        self.wake = None;
        let mut orders = self.stop();
        orders.extend(self.start());
        orders
    }

    /// The caller's next retry time, if the watch ended or a fresh status read failed.
    pub fn wake_at(&self) -> Option<i64> {
        self.wake
    }

    /// Retry a reading or reopen the watch after its pause. The caller supplies monotonic milliseconds.
    pub fn wake(&mut self, now: i64) -> Option<Order> {
        if self.wake.is_some_and(|at| at <= now) {
            self.wake = None;
            return self.start();
        }
        None
    }

    /// Pause after the current watch ends rather than immediately opening another that may also fail.
    pub fn watch_ended(&mut self, number: u64, now: i64) {
        if self.is_current(number, Source::Watch) {
            self.reading = None;
            self.wake = Some(now.saturating_add(PAUSE));
        }
    }

    /// Apply a whole status received from the current watch.
    pub fn frame(&mut self, number: u64, bytes: &[u8]) {
        if self.is_current(number, Source::Watch)
            && let Ok(Some(status)) = wire::read(bytes)
        {
            self.snapshot(status, None);
        }
    }

    /// Apply an answer once, and only to the current read. It may settle ticks already reflected in that read.
    pub fn answered(&mut self, number: u64, bytes: Option<&[u8]>, now: i64) -> Option<Order> {
        if !self.is_current(number, Source::Read) {
            return None;
        }
        let reading = self.reading.take()?;
        let status = bytes.and_then(|bytes| wire::read(bytes).ok().flatten());
        if let Some(status) = status {
            let confirmed = self.snapshot(status, reading.through);
            if confirmed {
                self.refresh = false;
                if self.source == Some(Source::Watch) {
                    return self.start();
                }
                return None;
            }
        }
        // A read-only connection has no watch to fill in a lost first answer.
        self.wake = Some(now.saturating_add(PAUSE));
        None
    }

    /// Ask for a fresh status read, for example when a tap from an earlier opening of the computer has just ended.
    pub fn reread(&mut self) -> Vec<Order> {
        self.refresh = true;
        self.wake = None;
        let mut orders = self.stop();
        orders.extend(self.start());
        orders
    }

    fn is_current(&self, number: u64, source: Source) -> bool {
        self.reading
            .as_ref()
            .is_some_and(|read| read.number == number && read.source == source)
    }

    fn start(&mut self) -> Option<Order> {
        let source = self.source?;
        let through = self.refresh.then(|| {
            // Only settle intents whose answer could already be reflected in this read.
            self.ticks
                .iter()
                .find(|tick| tick.flying)
                .map_or(self.last_number, |tick| tick.number - 1)
        });
        let source = if through.is_some() {
            Source::Read
        } else {
            source
        };
        let number = self.number()?;
        self.reading = Some(Reading {
            number,
            source,
            through,
        });
        Some(match source {
            Source::Read => Order::Read { number },
            Source::Watch => Order::Watch { number },
        })
    }

    fn stop(&mut self) -> Vec<Order> {
        self.reading
            .take()
            .map(|_| Order::Stop)
            .into_iter()
            .collect()
    }

    fn snapshot(&mut self, status: Snapshot, through: Option<u64>) -> bool {
        let readable_run = !matches!(status.run, Member::Unreadable);
        let next_run = match &status.run {
            Member::Value(run) => run.id.as_ref(),
            _ => None,
        };
        let confirmed = match status.todo {
            Member::Unreadable => {
                self.checklist_current = false;
                false
            }
            Member::Absent if !readable_run => {
                self.checklist_current = false;
                false
            }
            Member::Absent => {
                if self
                    .todo
                    .as_ref()
                    .is_some_and(|old| next_run.is_some() && old.run.as_ref() != next_run)
                {
                    self.todo = None;
                    self.retire_ticks();
                }
                self.complete_checklist(through);
                true
            }
            Member::Value(todo) => {
                self.apply_checklist(todo, through.filter(|_| readable_run), readable_run)
            }
        };
        self.apply_run(status.run);
        confirmed
    }

    fn apply_run(&mut self, run: Member<crate::Run>) {
        match run {
            Member::Unreadable => {}
            Member::Absent => self.run = None,
            Member::Value(mut run) => {
                if let Some(id) = &run.id {
                    if self.progress.as_ref().is_some_and(|(old, _)| old != id) {
                        self.progress = None;
                    }
                    if let Some(mut bytes) = run.bytes {
                        if let Some((_, old)) = &self.progress {
                            bytes.done = bytes.done.max(old.done);
                            bytes.total = bytes.total.max(old.total);
                        }
                        self.progress = Some((id.clone(), bytes));
                        run.bytes = Some(bytes);
                    }
                }
                self.run = Some(run);
            }
        }
    }

    fn apply_checklist(
        &mut self,
        todo: Checklist,
        through: Option<u64>,
        readable_run: bool,
    ) -> bool {
        let same = self.todo.as_ref().is_some_and(|old| old.run == todo.run);
        if !same {
            self.retire_ticks();
            self.todo = None;
        }
        if todo.is_empty() && self.todo.is_some() {
            self.checklist_current = false;
            if readable_run {
                self.complete_checklist(through);
            }
            return readable_run;
        }

        self.checklist_current = true;
        let confirmed = self.reconcile(through, |tick| todo.confirms(&tick.key));
        self.todo = Some(todo);
        readable_run && confirmed
    }

    fn complete_checklist(&mut self, through: Option<u64>) {
        self.checklist_current = false;
        if through.is_some() && self.drop_retained {
            self.todo = None;
        }
        self.reconcile(through, |_| true);
        if let Some(todo) = &mut self.todo {
            // This is the new baseline even while a later press is in flight. Its intent overlays
            // the completed row until the reply, and rolls back here if it couldn't be sent.
            for row in &mut todo.rows {
                row.done = Some(true);
            }
        }
    }

    fn reconcile(&mut self, through: Option<u64>, confirms: impl Fn(&Tick) -> bool) -> bool {
        let Some(through) = through else { return true };
        self.ticks
            .retain(|tick| tick.flying || tick.number > through || !confirms(tick));
        if let Some(Problem::MayHaveRun(number)) = self.problem
            && !self.ticks.iter().any(|tick| tick.number == number)
        {
            self.problem = None;
        }
        let confirmed = !self
            .ticks
            .iter()
            .any(|tick| !tick.flying && tick.number <= through);
        if confirmed {
            self.drop_retained = false;
        }
        confirmed
    }

    fn retire_ticks(&mut self) {
        self.ticks.clear();
        self.problem = None;
        self.drop_retained = false;
    }
}
