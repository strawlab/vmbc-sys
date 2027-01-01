//! Conversion of the Doxygen comments of VmbC into Markdown for rustdoc.
//!
//! Only the commands that the headers of VmbC use are known. Any other command
//! is a panic, so that a new version of the headers cannot silently produce
//! documentation with Doxygen commands in it.

/// The part of a comment that a line belongs to.
#[derive(Clone, Copy, PartialEq)]
enum Section {
    Text,
    Parameters,
    Returns,
}

impl Section {
    fn heading(self) -> &'static str {
        match self {
            Section::Text => unreachable!("text has no heading"),
            Section::Parameters => "# Parameters",
            Section::Returns => "# Returns",
        }
    }
}

struct Markdown {
    lines: Vec<String>,
    section: Section,
    /// The last line is part of a list item.
    in_item: bool,
    /// An empty line was read and not yet written.
    blank: bool,
}

impl Markdown {
    /// Writes a line of Markdown that is not the first line of a list item.
    fn line(&mut self, markdown: String) {
        if self.in_item && !self.blank {
            // The item continues on this line.
            self.lines.push(format!("  {markdown}"));
            return;
        }
        if self.blank && !self.lines.is_empty() {
            self.lines.push(String::new());
        }
        self.blank = false;
        self.in_item = false;
        self.lines.push(markdown);
    }

    fn item(&mut self, section: Section, label: &str, text: &str) {
        if self.section != section {
            self.heading(section);
        } else if !self.in_item {
            self.lines.push(String::new());
        }
        self.blank = false;
        self.in_item = true;
        self.lines.push(format!("- {label}: {}", inline(text)));
    }

    fn heading(&mut self, section: Section) {
        if self.section != section {
            if !self.lines.is_empty() {
                self.lines.push(String::new());
            }
            self.lines.push(section.heading().into());
            self.lines.push(String::new());
            self.section = section;
        }
        self.blank = false;
        self.in_item = false;
    }
}

/// Converts one Doxygen comment, as bindgen passes it, into Markdown.
pub(crate) fn to_markdown(comment: &str) -> String {
    let mut markdown = Markdown {
        lines: Vec::new(),
        section: Section::Text,
        in_item: false,
        blank: false,
    };
    // `//!<` and `/**<` comments, which follow what they document.
    let comment = comment.trim_start();
    let comment = comment.strip_prefix("!<").unwrap_or(comment);
    let mut in_code = false;

    for raw in comment.lines() {
        let line = raw.trim();
        if in_code {
            if line == "\\endcode" {
                markdown.lines.push("```".into());
                in_code = false;
            } else {
                markdown.lines.push(line.into());
            }
            continue;
        }
        if line.is_empty() {
            markdown.blank = true;
            continue;
        }
        let Some(command) = line.strip_prefix('\\') else {
            markdown.line(inline(line));
            continue;
        };
        let (command, rest) = command
            .split_once(char::is_whitespace)
            .unwrap_or((command, ""));
        let rest = rest.trim_start();
        match command {
            // A word in code font, inside a sentence.
            "p" => markdown.line(inline(line)),
            "brief" => markdown.line(inline(rest)),
            "param[in]" | "param[out]" | "param[in,out]" => {
                let direction = &command["param[".len()..command.len() - 1];
                let (name, rest) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                markdown.item(
                    Section::Parameters,
                    &format!("`{name}` ({direction})"),
                    rest,
                );
            }
            "return" => {
                markdown.heading(Section::Returns);
                markdown.line(inline(rest));
            }
            "retval" => {
                let (value, rest) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                let value = value.strip_prefix("::").unwrap_or(value);
                markdown.item(Section::Returns, &format!("`{value}`"), rest);
            }
            "note" | "warning" => {
                let label = if command == "note" { "Note" } else { "Warning" };
                markdown.blank = true;
                markdown.line(format!("**{label}:** {}", inline(rest)));
            }
            "code{.c}" => {
                if !markdown.lines.is_empty() {
                    markdown.lines.push(String::new());
                }
                markdown.lines.push("```c".into());
                markdown.blank = false;
                markdown.in_item = false;
                in_code = true;
            }
            // Commands that group items, which rustdoc has no place for.
            "file" | "name" | "defgroup" | "{" | "}" => {}
            _ => panic!("unknown Doxygen command `\\{command}` in comment:\n{comment}"),
        }
    }
    assert!(
        !in_code,
        "`\\code` without `\\endcode` in comment:\n{comment}"
    );
    markdown.lines.join("\n")
}

/// Converts the text of one line: `\p word`, `::Name` and the characters
/// that mean something to Markdown or to rustdoc.
fn inline(text: &str) -> String {
    let is_ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    let mut after_ident = false;
    while let Some(c) = rest.chars().next() {
        if let Some(tail) = rest.strip_prefix("\\p ") {
            let end = tail.find(|c| !is_ident(c)).unwrap_or(tail.len());
            out.extend(["`", &tail[..end], "`"]);
            rest = &tail[end..];
            after_ident = false;
            continue;
        }
        if let Some(tail) = rest.strip_prefix("::").filter(|_| !after_ident) {
            let end = tail.find(|c| !is_ident(c)).unwrap_or(tail.len());
            let name = &tail[..end];
            if end > 0 {
                rest = &tail[end..];
                if let Some(tail) = rest.strip_prefix("()") {
                    // Every function of VmbC is a method of `VimbaC`.
                    out.extend(["[`", name, "()`](crate::VimbaC::", name, ")"]);
                    rest = tail;
                } else {
                    out.extend(["`", name, "`"]);
                }
                continue;
            }
        }
        if let Some(tail) = rest.strip_prefix('`') {
            // Code font in the header is already what Markdown wants.
            let end = tail
                .find('`')
                .unwrap_or_else(|| panic!("unpaired '`' in: {text}"));
            out.push_str(&rest[..end + 2]);
            rest = &tail[end + 1..];
            after_ident = false;
            continue;
        }
        assert!(c != '\\', "unknown Doxygen command in: {text}");
        if matches!(c, '[' | ']' | '<' | '>' | '*') {
            out.push('\\');
        }
        out.push(c);
        after_ident = is_ident(c);
        rest = &rest[c.len_utf8()..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::to_markdown;

    #[test]
    fn function() {
        let comment = " \\brief Get the value.\n\n More words\n about it.\n\n \\param[in]   handle    The handle,\n                        see ::VmbCameraOpen()\n \\param[out]  value     The <value>\n\n\n \\return An error code.\n\n \\retval ::VmbErrorSuccess            No error\n\n \\retval ::VmbErrorBadParameter       \\p value is null.\n";
        let expected = "\
Get the value.

More words
about it.

# Parameters

- `handle` (in): The handle,
  see [`VmbCameraOpen()`](crate::VimbaC::VmbCameraOpen)
- `value` (out): The \\<value\\>

# Returns

An error code.

- `VmbErrorSuccess`: No error
- `VmbErrorBadParameter`: `value` is null.";
        assert_eq!(to_markdown(comment), expected);
    }

    #[test]
    fn trailing_comment() {
        assert_eq!(
            to_markdown("!< `true` for a ::VmbFrame_t"),
            "`true` for a `VmbFrame_t`"
        );
    }

    #[test]
    fn note_and_code() {
        let comment =
            " \\brief Words.\n \\note Take care.\n\n \\code{.c}\n int a[2];\n \\endcode\n After.";
        let expected = "Words.\n\n**Note:** Take care.\n\n```c\nint a[2];\n```\nAfter.";
        assert_eq!(to_markdown(comment), expected);
    }

    #[test]
    fn grouping_commands_are_dropped() {
        assert_eq!(to_markdown(" \\name Basic Types\n \\{"), "");
    }

    #[test]
    #[should_panic(expected = "unknown Doxygen command `\\copydoc`")]
    fn unknown_command() {
        to_markdown(" \\copydoc other");
    }
}
