use super::is_video;

#[test]
fn video_tiles_follow_the_mime_or_a_generic_files_extension() {
    for (name, mime) in [
        ("clip.webm", Some("video/webm")),
        ("clip", Some("Video/MP4; codecs=h264")),
        ("clip.mp4", Some("application/octet-stream")),
        ("IMG_0043.MOV", Some("application/octet-stream")),
        ("clip.m4v", None),
    ] {
        assert!(
            is_video(name, mime),
            "{name} ({mime:?}) must request a thumbnail"
        );
    }
    for (name, mime) in [
        ("clip.webm", Some("application/octet-stream")),
        ("clip.mov", Some("text/plain")),
        ("photo.jpg", Some("image/jpeg")),
        ("notes.txt", None),
    ] {
        assert!(
            !is_video(name, mime),
            "{name} ({mime:?}) must not request a video thumbnail"
        );
    }
}
