//! Speakable document rendering, independent of terminal width.
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

pub(super) struct Document {
    pub lines: Vec<String>,
    pub sections: Vec<(usize, String)>,
}
pub(super) fn wrapped(text: &str, lines: &mut Vec<String>) {
    let mut line = String::new();
    for word in text.split_whitespace() {
        for part in word.chars().collect::<Vec<_>>().chunks(100) {
            let part: String = part.iter().collect();
            if line.chars().count() + part.chars().count() + 1 > 100 && !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(&part);
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
}
pub(super) fn render(markdown: &str) -> Document {
    let mut doc = Document {
        lines: Vec::new(),
        sections: Vec::new(),
    };
    let mut block = String::new();
    let mut heading = false;
    let mut table = false;
    let mut headers: Vec<String> = Vec::new();
    let mut cells: Vec<String> = Vec::new();
    let mut cell = String::new();
    let flush = |block: &mut String, doc: &mut Document, heading: bool| {
        if heading && !block.trim().is_empty() {
            doc.sections
                .push((doc.lines.len(), block.trim().chars().take(80).collect()));
        }
        wrapped(block, &mut doc.lines);
        block.clear();
    };
    for event in Parser::new_ext(
        markdown,
        Options::ENABLE_TABLES | Options::ENABLE_TASKLISTS | Options::ENABLE_STRIKETHROUGH,
    ) {
        match event {
            Event::Start(Tag::Heading { .. }) => {
                flush(&mut block, &mut doc, false);
                heading = true;
            }
            Event::End(TagEnd::Heading(_)) => {
                flush(&mut block, &mut doc, true);
                heading = false;
            }
            Event::Start(Tag::Table(_)) => {
                flush(&mut block, &mut doc, false);
                table = true;
                headers.clear();
            }
            Event::End(TagEnd::Table) => {
                table = false;
            }
            Event::Start(Tag::TableHead) => {
                cells.clear();
            }
            Event::End(TagEnd::TableHead) => {
                headers = std::mem::take(&mut cells);
            }
            Event::Start(Tag::TableRow) => {
                cells.clear();
            }
            Event::End(TagEnd::TableRow) => {
                let sentence = cells
                    .iter()
                    .enumerate()
                    .map(|(i, value)| {
                        format!(
                            "{}: {}.",
                            headers.get(i).map(String::as_str).unwrap_or("Value"),
                            value
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                wrapped(&sentence, &mut doc.lines);
            }
            Event::Start(Tag::TableCell) => {
                cell.clear();
            }
            Event::End(TagEnd::TableCell) => {
                cells.push(std::mem::take(&mut cell));
            }
            Event::Text(text) | Event::Code(text) => {
                if table {
                    cell.push_str(&text);
                } else {
                    block.push_str(&text);
                }
            }
            Event::SoftBreak | Event::HardBreak => {
                if table {
                    cell.push(' ');
                } else {
                    block.push(' ');
                }
            }
            Event::TaskListMarker(checked) => block.push_str(if checked {
                "Completed. "
            } else {
                "Not completed. "
            }),
            Event::End(TagEnd::Paragraph | TagEnd::Item | TagEnd::CodeBlock) => {
                flush(&mut block, &mut doc, heading)
            }
            Event::Rule => flush(&mut block, &mut doc, heading),
            _ => {}
        }
    }
    flush(&mut block, &mut doc, heading);
    doc
}

#[cfg(test)]
mod tests {
    #[test]
    fn tables_are_labelled_and_long_paragraphs_are_bounded() {
        let doc = super::render(&format!(
            "# Champion\n{}\n\n| Member | Mean points | First places | Flaw voters |\n|---|---|---|---|\n| @member4 | 0.80 | 3 | 0 |\n",
            "word ".repeat(6406)
        ));
        assert!(doc.lines.iter().all(|line| line.chars().count() <= 100));
        assert_eq!(doc.sections[0].1, "Champion");
        let text = doc.lines.join(" ");
        assert!(
            text.contains("Member: @member4. Mean points: 0.80. First places: 3. Flaw voters: 0.")
        );
        assert!(!text.contains('|') && !text.contains("---"));
    }
}
