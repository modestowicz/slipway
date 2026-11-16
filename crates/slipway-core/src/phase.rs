use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Todo,
    Inprogress,
    Blocked,
    Done,
}

impl Status {
    pub fn parse(s: &str) -> Option<Status> {
        match s {
            "todo" => Some(Status::Todo),
            "inprogress" => Some(Status::Inprogress),
            "blocked" => Some(Status::Blocked),
            "done" => Some(Status::Done),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::Inprogress => "inprogress",
            Status::Blocked => "blocked",
            Status::Done => "done",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Phase {
    pub file: String,
    pub name: String,
    pub description: String,
    pub status: Status,
    /// Milliseconds since the Unix epoch, from the file's mtime.
    pub updated_at: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Leading number of the file name; `None` if the file name is invalid.
    #[serde(skip)]
    pub number: Option<u64>,
}

/// `<number>-<slug>.md` -> number.
fn file_number(file: &str) -> Option<u64> {
    let (num, rest) = file.strip_suffix(".md")?.split_once('-')?;
    if rest.is_empty() || num.is_empty() || !num.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    num.parse().ok()
}

/// Parses one phase file. Never fails: problems go into `error`.
/// `updated_at` is left at 0 for the caller to fill.
pub fn parse_phase(file: &str, content: &str) -> Phase {
    let number = file_number(file);
    let mut phase = Phase {
        file: file.to_string(),
        name: file.to_string(),
        description: String::new(),
        status: Status::Todo,
        updated_at: 0,
        error: None,
        number,
    };
    let mut errors = Vec::new();
    if number.is_none() {
        errors.push("file name is not <number>-<slug>.md".to_string());
    }

    let content = content.strip_prefix('\u{feff}').unwrap_or(content);
    let mut lines: Vec<&str> = content.lines().collect();
    if lines.first() == Some(&"---") {
        match lines[1..].iter().position(|l| *l == "---") {
            None => {
                errors.push("frontmatter is not closed".to_string());
                lines.clear();
            }
            Some(end) => {
                for line in &lines[1..=end] {
                    match line.split_once(':') {
                        Some(("status", value)) => match Status::parse(value.trim()) {
                            Some(s) => phase.status = s,
                            None => errors.push(format!("unknown status: {}", value.trim())),
                        },
                        Some((key, _)) if !key.is_empty() && !key.contains(' ') => {
                            errors.push(format!("unknown key: {key}"))
                        }
                        _ => errors.push(format!("frontmatter line is not key: value: {line}")),
                    }
                }
                lines.drain(..=end + 1);
            }
        }
    }

    match lines.iter().position(|l| l.starts_with("# ")) {
        Some(i) => {
            phase.name = lines[i][2..].trim().to_string();
            phase.description = lines[i + 1..].join("\n").trim().to_string();
        }
        None => errors.push("no # heading".to_string()),
    }

    if !errors.is_empty() {
        phase.error = Some(errors.join("; "));
    }
    phase
}

/// A line without its `\n` or `\r\n`, as `str::lines` splits it.
fn strip_eol(line: &str) -> &str {
    match line.strip_suffix('\n') {
        Some(line) => line.strip_suffix('\r').unwrap_or(line),
        None => line,
    }
}

/// Sets `status` in the frontmatter, adding the line or the whole frontmatter if missing.
/// Keeps every other byte; new lines use the file's line ending. `None` if the frontmatter is not closed.
pub fn rewrite_status(content: &str, status: Status) -> Option<String> {
    let (bom, body) = match content.strip_prefix('\u{feff}') {
        Some(body) => ("\u{feff}", body),
        None => ("", content),
    };
    let status_line = format!("status: {}", status.as_str());
    let lines: Vec<&str> = body.split_inclusive('\n').collect();
    let nl = if lines.first().is_some_and(|l| l.ends_with("\r\n")) { "\r\n" } else { "\n" };
    if lines.first().map(|l| strip_eol(l)) != Some("---") {
        return Some(format!("{bom}---{nl}{status_line}{nl}---{nl}{body}"));
    }
    let end = 1 + lines[1..].iter().position(|l| strip_eol(l) == "---")?;

    let mut out = format!("{bom}{}", lines[0]);
    let mut found = false;
    for line in &lines[1..end] {
        if line.split_once(':').is_some_and(|(key, _)| key == "status") {
            out += &status_line;
            out += &line[strip_eol(line).len()..];
            found = true;
        } else {
            out += line;
        }
    }
    if !found {
        out += &status_line;
        out += nl;
    }
    out.extend(lines[end..].iter().copied());
    Some(out)
}

/// Sorts by number, then file name; phases without a valid number go last.
/// Marks phases that share a number as invalid.
pub fn sort_phases(phases: &mut [Phase]) {
    phases.sort_by(|a, b| (a.number.is_none(), a.number, &a.file).cmp(&(b.number.is_none(), b.number, &b.file)));
    for i in 0..phases.len() {
        let n = phases[i].number;
        let dup =
            n.is_some() && ((i > 0 && phases[i - 1].number == n) || phases.get(i + 1).is_some_and(|p| p.number == n));
        if dup {
            let msg = format!("duplicate number: {}", n.unwrap());
            let e = &mut phases[i].error;
            *e = Some(match e.take() {
                Some(prev) => format!("{prev}; {msg}"),
                None => msg,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_phase() {
        let p = parse_phase("10-backend.md", "---\nstatus: inprogress\n---\n# Backend\n\nSchema and handlers\n");
        assert_eq!(p.error, None);
        assert_eq!(p.number, Some(10));
        assert_eq!(p.name, "Backend");
        assert_eq!(p.description, "Schema and handlers");
        assert_eq!(p.status, Status::Inprogress);
    }

    #[test]
    fn no_frontmatter_is_todo() {
        let p = parse_phase("1-a.md", "# A\nline 1\nline 2");
        assert_eq!((p.status, p.error, p.description.as_str()), (Status::Todo, None, "line 1\nline 2"));
        let p = parse_phase("1-a.md", "---\n---\n# A");
        assert_eq!((p.status, p.error), (Status::Todo, None));
    }

    #[test]
    fn crlf() {
        let p = parse_phase("1-a.md", "---\r\nstatus: done\r\n---\r\n# A\r\n\r\nx\r\ny\r\n");
        assert_eq!(p.error, None);
        assert_eq!((p.status, p.name.as_str(), p.description.as_str()), (Status::Done, "A", "x\ny"));
    }

    #[test]
    fn errors() {
        let err = |file: &str, content: &str| parse_phase(file, content).error.unwrap();
        assert!(err("1-a.md", "---\nstatus: done\n# A").contains("not closed"));
        assert!(err("1-a.md", "---\nstatus: later\n---\n# A").contains("unknown status: later"));
        assert!(err("1-a.md", "---\nowner: me\n---\n# A").contains("unknown key: owner"));
        assert!(err("1-a.md", "---\njust text\n---\n# A").contains("not key: value"));
        assert!(err("1-a.md", "no heading").contains("no # heading"));
        for file in ["a.md", "10.md", "10-.md", "-a.md", "x1-a.md", "99999999999999999999-a.md"] {
            assert!(err(file, "# A").contains("file name"), "{file}");
        }
    }

    #[test]
    fn rewrites_status() {
        let set = |content: &str| rewrite_status(content, Status::Done).unwrap();
        assert_eq!(set("---\nstatus: todo\n---\n# A\n\nbody\n"), "---\nstatus: done\n---\n# A\n\nbody\n");
        assert_eq!(set("---\r\nstatus: todo\r\n---\r\n# A\r\nx"), "---\r\nstatus: done\r\n---\r\n# A\r\nx");
        assert_eq!(set("# A\r\nx\r\n"), "---\r\nstatus: done\r\n---\r\n# A\r\nx\r\n");
        assert_eq!(set("# A\n"), "---\nstatus: done\n---\n# A\n");
        assert_eq!(set("\u{feff}---\n---\n# A"), "\u{feff}---\nstatus: done\n---\n# A");
        assert_eq!(
            set("---\nstatus: later\n---\n# A\n---\nstatus: x\n"),
            "---\nstatus: done\n---\n# A\n---\nstatus: x\n"
        );
        assert_eq!(rewrite_status("---\nstatus: todo\n# A", Status::Done), None);
        // The first line's ending wins in a mixed file; a bare \r does not end a line, as in parse_phase.
        assert_eq!(set("---\n---\n# A\r\nx"), "---\nstatus: done\n---\n# A\r\nx");
        assert_eq!(rewrite_status("---\nstatus: todo\n---\r", Status::Done), None);
    }

    #[test]
    fn invalid_falls_back_to_file_name() {
        let p = parse_phase("notes.md", "text");
        assert_eq!((p.name.as_str(), p.number), ("notes.md", None));
    }

    #[test]
    fn ordering_and_duplicates() {
        let mut ps: Vec<Phase> = ["b.md", "100-x.md", "20-b.md", "9-z.md", "20-a.md", "a.md"]
            .iter()
            .map(|f| parse_phase(f, "# N"))
            .collect();
        sort_phases(&mut ps);
        let files: Vec<&str> = ps.iter().map(|p| p.file.as_str()).collect();
        assert_eq!(files, ["9-z.md", "20-a.md", "20-b.md", "100-x.md", "a.md", "b.md"]);
        assert_eq!(ps[0].error, None);
        assert_eq!(ps[1].error.as_deref(), Some("duplicate number: 20"));
        assert_eq!(ps[2].error.as_deref(), Some("duplicate number: 20"));
        assert_eq!(ps[3].error, None);
    }
}
