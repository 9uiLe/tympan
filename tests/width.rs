use unicode_width::UnicodeWidthStr;

#[test]
fn east_asian_width() {
    assert_eq!(UnicodeWidthStr::width("成功"), 4);
    assert_eq!(UnicodeWidthStr::width("ターゲット"), 10);
    assert_eq!(UnicodeWidthStr::width("バージョン"), 10);
}
