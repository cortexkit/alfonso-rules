//! What the Fonso sends the person: a message through its `say` tool, and a
//! file that a reply holds.

use super::*;
use crate::rows::items::{Changes, Sent};
use crate::transcript::{SayMedia, SayReply};

use chat_words::{decimal, digits};

impl One<'_> {
    pub(super) fn say(&self) -> Made {
        let under = self.sent_with();
        let text = self.word("text");
        if text.trim().is_empty() {
            return Made {
                things: under,
                ..Made::default()
            };
        }
        let answers = self.content().get("replyTo");
        let answers = answers.and_then(|to| serde_json::from_value::<SayReply>(to.clone()).ok());
        // Only words that were found in the person's message are theirs. A
        // quote the Fonso made up never shows.
        let quoted = answers.filter(|to| to.verified);
        let quoted = quoted.and_then(|to| Some((to.message_id, to.quote?)));
        let quote = quoted.as_ref().map(|(_, quote)| quote.clone());
        let mut made = self.said(text, quote);
        made.ties.quotes = quoted.map(|(message, _)| message);
        made.things.extend(under);
        made
    }

    /// What stands under a message: each change set on a card of its own, and
    /// the files, pictures and links together. One that this version can't
    /// read is left out, and the others stand.
    fn sent_with(&self) -> Vec<Thing> {
        let media = self.content().get("media").and_then(Value::as_array);
        let media = media.into_iter().flatten().enumerate();
        let mut things = Vec::new();
        let mut together = Vec::new();
        for (at, one) in media {
            let Ok(one) = serde_json::from_value::<SayMedia>(one.clone()) else {
                continue;
            };
            if one.kind == "diff" {
                things.push(Item::Changes(Changes {
                    id: format!("{}:media:{at}", self.key),
                    media: Some(Arc::new(one)),
                    ..Changes::default()
                }));
            } else {
                together.push(self.one_sent(one));
            }
        }
        if !together.is_empty() {
            things.push(Item::Media {
                id: format!("{}:media", self.key),
                items: together,
            });
        }
        let things = things.into_iter();
        things.map(|item| Thing::Item(Arc::new(item))).collect()
    }

    fn one_sent(&self, media: SayMedia) -> Sent {
        Sent {
            note: media
                .byte_count
                .map(|bytes| size(bytes, self.setting.language)),
            media,
            message: Some(self.message().to_owned()),
            stored_chat: self.setting.chat.clone(),
        }
    }

    /// A file that a reply holds, by its name and its size.
    pub(super) fn file_of_a_reply(&self) -> Made {
        let mut content = self.content().clone();
        content.insert("type".into(), "file".into());
        let file = serde_json::from_value(Value::Object(content)).ok();
        let Some(file) = file.and_then(|part| self.file(0, part)) else {
            return self.unsupported();
        };
        let media = SayMedia {
            kind: "file".into(),
            mime: file.mime,
            byte_count: file.bytes,
            width: file.width,
            height: file.height,
            name: Some(file.name),
            ..SayMedia::default()
        };
        Item::Media {
            id: self.key.clone(),
            items: vec![self.one_sent(media)],
        }
        .into()
    }
}

/// A file's size in words: "837 KB".
fn size(bytes: u64, language: Language) -> String {
    text(&match bytes {
        0..1_000 => list::file_size_bytes(language, digits(bytes)),
        1_000..1_000_000 => list::file_size_kilobytes(language, digits((bytes + 500) / 1_000)),
        _ => list::file_size_megabytes(
            language,
            decimal(language, format_args!("{:.1}", bytes as f64 / 1_000_000.)),
        ),
    })
}
