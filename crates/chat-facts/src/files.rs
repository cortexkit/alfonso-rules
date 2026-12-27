//! What kind of file a chat holds, by its type and its name.

/// What a row of the list shows, which decides its icon and how it opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Markdown,
    /// An HTML page, which the reader shows as its page.
    Page,
    Text,
    Code,
    Image,
    Pdf,
    Video,
    Diff,
    Link,
    Other,
}

/// `mime` without its parameters, in lower case.
pub fn bare(mime: &str) -> String {
    mime.split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
}

/// What a file at `path` holds, by its extension.
pub fn kind_of_path(path: &str) -> Kind {
    by_extension(path)
}

/// What a file named `title` holds, by its extension.
fn by_extension(title: &str) -> Kind {
    let extension = title
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    match extension.as_str() {
        "md" | "markdown" => Kind::Markdown,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "svg" => Kind::Image,
        "pdf" => Kind::Pdf,
        "mp4" | "mov" | "webm" | "m4v" => Kind::Video,
        "diff" | "patch" => Kind::Diff,
        "json" | "ndjson" | "yaml" | "yml" | "toml" | "xml" | "rs" | "ts" | "tsx" | "js"
        | "swift" | "py" | "go" | "sh" | "css" => Kind::Code,
        "html" | "htm" => Kind::Page,
        "txt" | "log" | "csv" => Kind::Text,
        _ => Kind::Other,
    }
}

/// What a file or link holds, from its record's kind ("file" or "link"),
/// its MIME type and its title, as [`kind_of`] decides it for an artifact.
pub fn kind_for(kind: &str, mime: &str, title: &str) -> Kind {
    if kind == "link" {
        return Kind::Link;
    }
    let mime = bare(mime);
    match mime.as_str() {
        "text/markdown" | "text/x-markdown" => Kind::Markdown,
        "text/html" => Kind::Page,
        "application/pdf" => Kind::Pdf,
        "text/x-diff" | "text/x-patch" => Kind::Diff,
        "application/json"
        | "application/x-ndjson"
        | "application/yaml"
        | "text/yaml"
        | "application/xml"
        | "text/xml" => Kind::Code,
        image if image.starts_with("image/") => Kind::Image,
        video if video.starts_with("video/") => Kind::Video,
        // Plain text names its own kind better by its extension, when it
        // has one this app knows.
        text if text.starts_with("text/") => match by_extension(title) {
            Kind::Other => Kind::Text,
            known => known,
        },
        _ => by_extension(title),
    }
}

/// A file appears as a square picture only when it has a thumbnail format.
pub fn is_picture(mime: &str) -> bool {
    matches!(mime, "image/png" | "image/jpeg")
}

/// A stored video wants a thumbnail. If the file type is not known, only
/// extensions Occipital can read stand in for the type.
pub fn is_video(name: &str, mime: Option<&str>) -> bool {
    let mime = mime
        .and_then(|mime| mime.split(';').next())
        .unwrap_or_default()
        .trim();
    if mime
        .get(..6)
        .is_some_and(|kind| kind.eq_ignore_ascii_case("video/"))
    {
        return true;
    }
    (mime.is_empty() || mime.eq_ignore_ascii_case("application/octet-stream"))
        && name.rsplit_once('.').is_some_and(|(_, ext)| {
            ["mp4", "mov", "m4v"]
                .iter()
                .any(|video| ext.eq_ignore_ascii_case(video))
        })
}

/// A nameless chat attachment still names its kind in the chip and reader.
pub fn chat_file_name(mime: Option<&str>, language: chat_words::Language) -> String {
    use chat_words::{facts, text};
    text(&match kind_for("file", mime.unwrap_or_default(), "") {
        Kind::Text => facts::file_text(language),
        Kind::Markdown => facts::file_markdown(language),
        Kind::Pdf => facts::file_pdf(language),
        Kind::Image => facts::file_image(language),
        _ => facts::file_unknown(language),
    })
}

#[cfg(test)]
#[path = "../tests/unit/files/tests.rs"]
mod tests;
