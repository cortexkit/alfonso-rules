//! A chat send from the first upload call through the service's answer.

use chat_files::{Action as FileAction, Call};
use chat_files_fakes::{Chat, ChatViews, Takes, digest};
use chat_outbox::{
    Action, Answer, Command, Event, FileId, FileOrder, Found, Letter, MessageId, Now, Outbox,
    Outcome, Request, Standing, State, To, Why,
};
use serde_json::{Value, json};

use crate::support::{App, MINUTE, called, photo, refused, studio};

const BYTES: &[u8] = b"one photo";

struct Sending {
    files: App,
    outbox: Outbox,
    service: ChatViews,
}

impl Sending {
    fn new() -> Self {
        let files = App::at_studio();
        let found = Found {
            kept: Vec::new(),
            follow: true,
        };
        let (outbox, actions) = Outbox::start(found, Self::now(&files));
        assert_eq!(actions, []);
        let service = ChatViews::new(vec![Chat {
            address: studio(),
            is_moving: false,
            takes: Takes {
                files: true,
                files_alone: false,
                is_known: false,
                photo: None,
            },
            folder: 1,
            may_write: true,
        }]);
        let mut sending = Self {
            files,
            outbox,
            service,
        };
        assert_eq!(
            sending.outbox_does(Event::Computer(studio().computer, Standing::Here)),
            []
        );
        sending
    }

    fn now(files: &App) -> Now {
        Now {
            real: 1_800_000_000_000 + files.now,
            steady: files.now,
        }
    }

    fn outbox_does(&mut self, event: Event) -> Vec<Action> {
        let mut rest = Vec::new();
        let mut write = None;
        for action in self.outbox.handle(event, Self::now(&self.files)) {
            match action {
                Action::Changed(_) => {}
                Action::Write(written) => assert!(write.replace(written.number).is_none()),
                other => rest.push(other),
            }
        }
        if let Some(number) = write {
            rest.extend(self.outbox_does(Event::Stored(number)));
        }
        rest
    }

    fn upload_answer(&mut self, call: &Call) -> Outcome {
        let params: Value = serde_json::from_str(&call.params).unwrap();
        let bytes = call.piece.as_ref().map_or(&[][..], |piece| {
            &BYTES[piece.offset as usize..(piece.offset + piece.length) as usize]
        });
        self.service.answer(
            call.computer.as_str(),
            call.operation,
            &params,
            bytes,
            self.files.now,
        )
    }

    fn send_after_files(&mut self, actions: &[FileAction]) -> Request {
        let [FileAction::Say { owner, to, says }] = actions else {
            panic!("expected one file answer, got {actions:?}");
        };
        let actions = self.outbox_does(Event::Files {
            id: MessageId::new(owner.as_str()),
            to: to.clone(),
            says: says.clone(),
        });
        let [Action::Send(request)] = &actions[..] else {
            panic!("expected one enqueue, got {actions:?}");
        };
        assert_eq!(request.operation, "session.enqueue_user_message");
        request.clone()
    }

    fn sends_with_a_photo(&mut self, text: &str) -> Request {
        let id = MessageId::new("m1");
        let mut file = photo("f1", BYTES.len() as u64);
        file.sha256 = digest(BYTES);
        let letter = Letter {
            id: id.clone(),
            to: To::Chat {
                chat: studio(),
                mode: None,
            },
            text: text.into(),
            files: vec![file.id.clone()],
            written: Self::now(&self.files).real,
        };
        self.files.has(id.as_str(), vec![file.clone()]);
        let actions = self.outbox_does(Event::Send(letter));
        let [
            Action::Reply {
                command: Command::Send,
                answer: Answer::Done(held),
                ..
            },
            Action::Files(order @ FileOrder::Bring { .. }),
        ] = &actions[..]
        else {
            panic!("expected the new letter to ask for its file: {actions:?}");
        };
        assert_eq!(held, &id);
        let mut actions = self.files.does(order.clone().into());
        for operation in ["upload.begin", "upload.chunk", "upload.finish"] {
            let call = called(&actions);
            assert_eq!(call.operation, operation);
            let outcome = self.upload_answer(&call);
            if operation == "upload.begin" {
                let Outcome::Answered(body) = &outcome else {
                    panic!("begin: {outcome:?}")
                };
                let body: Value = serde_json::from_str(body).unwrap();
                assert_eq!(body["result"]["destination"], "prompt");
                assert!(body["result"].get("media_only").is_none());
            }
            actions = self.files.ends(&call, outcome);
        }
        let request = self.send_after_files(&actions);
        let params: Value = serde_json::from_str(&request.params).unwrap();
        assert_eq!(params["clientMessageId"], "m1");
        assert_eq!(params["text"], text);
        assert_eq!(
            params["parts"],
            json!([{
                "type": "file", "attachment_id": "up1", "filename": file.name, "mime": file.mime,
            }])
        );
        request
    }

    fn send_answer(&mut self, request: &Request) -> Outcome {
        let params: Value = serde_json::from_str(&request.params).unwrap();
        self.service.answer(
            request.computer.as_str(),
            request.operation,
            &params,
            &[],
            self.files.now,
        )
    }

    fn reconnects_without_more_calls(&mut self) {
        let computer = studio().computer;
        self.files.now += MINUTE;
        assert_eq!(self.outbox_does(Event::Tick), []);
        assert_eq!(self.files.does(chat_files::Event::Tick), []);
        for standing in [Standing::Away, Standing::Here] {
            assert_eq!(
                self.outbox_does(Event::Computer(computer.clone(), standing)),
                []
            );
            assert_eq!(self.files.stands(computer.as_str(), standing), []);
        }
    }
}

#[test]
fn files_need_text_places_the_same_upload_and_sends_its_path_once() {
    let mut sending = Sending::new();
    let request = sending.sends_with_a_photo("");
    // When begin doesn't say whether a photo needs a caption, try it without one before placing it.
    let outcome = sending.send_answer(&request);
    assert_eq!(outcome, refused("files_need_text", &Value::Null));
    assert!(sending.service.arrived.is_empty());
    assert!(sending.service.computers.projects.is_empty());
    let actions = sending.outbox_does(Event::Ended(request.number, outcome));
    let [
        Action::Files(rename @ FileOrder::Renamed { .. }),
        Action::Files(bring @ FileOrder::Bring { .. }),
    ] = &actions[..]
    else {
        panic!("expected one new owner and one request for its files: {actions:?}");
    };
    assert_eq!(sending.files.does(rename.clone().into()), []);
    let place = called(&sending.files.does(bring.clone().into()));
    assert_eq!(place.operation, "upload.place");
    assert_eq!(
        serde_json::from_str::<Value>(&place.params).unwrap(),
        json!({"upload_id": "up1"})
    );
    let outcome = sending.upload_answer(&place);
    let ready = sending.files.ends(&place, outcome);
    let repeat = sending.send_after_files(&ready);
    let params: Value = serde_json::from_str(&repeat.params).unwrap();
    assert_eq!(params["clientMessageId"], "m1-p1");
    assert_eq!(params["text"], "Uploaded file: /project-1/up1");
    assert!(params.get("parts").is_none());

    let outcome = sending.send_answer(&repeat);
    assert!(matches!(outcome, Outcome::Answered(_)));
    assert_eq!(
        sending.outbox_does(Event::Ended(repeat.number, outcome)),
        []
    );
    sending.reconnects_without_more_calls();
    assert_eq!(sending.service.computers.uploads.len(), 1);
    assert_eq!(sending.service.computers.projects["/project-1/up1"], BYTES);
    let [arrived] = &sending.service.arrived[..] else {
        panic!(
            "exactly one message must arrive: {:?}",
            sending.service.arrived
        );
    };
    assert_eq!(arrived.id, "m1-p1");
    assert!(arrived.parts.is_empty());
}

#[test]
fn a_malformed_part_refusal_keeps_the_file_and_never_places_it() {
    let mut sending = Sending::new();
    let request = sending.sends_with_a_photo("Look");
    // Replay the service's malformed-part refusal against the real sender, which builds a complete part.
    let sample: Value = serde_json::from_str(include_str!(
        "../../../upload-pieces/fixtures/phone-uploads-files-need-text-v2/05-send-malformed-control.json"
    )).unwrap();
    let outcome = refused(sample["code"].as_str().unwrap(), &sample["detail"]);
    assert_eq!(
        sending.outbox_does(Event::Ended(request.number, outcome)),
        []
    );
    sending.reconnects_without_more_calls();

    let id = MessageId::new("m1");
    let message = sending
        .outbox
        .message(&id)
        .expect("the stopped message stays");
    assert!(
        matches!(message.state, State::Stopped { why: Why::Invalid, ref code, .. }
        if code.as_deref() == Some("invalid_request")),
        "{:?}",
        message.state
    );
    assert_eq!(message.files, [FileId::new("f1")]);
    assert!(sending.files.record("f1").is_some());
    assert!(sending.service.computers.uploads["up1"].is_sealed());
    assert!(sending.service.computers.projects.is_empty());
    assert!(sending.service.arrived.is_empty());
}
