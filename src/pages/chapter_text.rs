//! 章节正文的文本格式处理。
//!
//! API 返回的是纯文本，书库正文以换行分隔自然段。这里将每一行整理成独立段落，
//! 这样段落缩进会应用到每段，而不是只应用到整个章节的第一行。

/// 按换行拆分正文段落，同时兼容 LF、CRLF，并忽略空白行。
pub(super) fn split_into_paragraphs(content: &str) -> Vec<String> {
    content
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::split_into_paragraphs;

    #[test]
    fn treats_each_nonempty_line_as_a_paragraph() {
        let content = "第一行\n第二行\n\n第三段";

        assert_eq!(
            split_into_paragraphs(content),
            vec!["第一行", "第二行", "第三段"]
        );
    }

    #[test]
    fn handles_windows_line_endings_and_whitespace_separators() {
        let content = "第一段\r\n内容\r\n \t\r\n第二段\r\n";

        assert_eq!(
            split_into_paragraphs(content),
            vec!["第一段", "内容", "第二段"]
        );
    }
}
