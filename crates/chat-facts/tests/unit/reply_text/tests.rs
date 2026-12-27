use super::*;

#[test]
fn a_chat_quote_exports_display_tags_only_for_a_stamped_reply() {
    let stamp = current_stamp();
    let source = "Result <Badge text=\"Ready\" />. <Styled>quiet</Styled>";
    assert_eq!(quote(source, Some(&stamp), false), "Result [Ready]. quiet");
    assert_eq!(quote(source, None, false), source);
}
