use std::io::{self, BufRead, BufWriter, IsTerminal, Write};

fn strip_ansi_and_controls_from_bytes_line(line: &[u8], out: &mut Vec<u8>) {
    out.clear();
    let mut i = 0usize;

    while i < line.len() {
        let b = line[i];

        if b == 0x1B {
            if i + 1 >= line.len() {
                i += 1;
                continue;
            }
            let next = line[i + 1];

            if next == b'[' {
                i += 2;
                while i < line.len() {
                    let c = line[i];
                    if (0x40..=0x7E).contains(&c) {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                continue;
            }

            if next == b']' {
                i += 2;
                while i < line.len() {
                    let c = line[i];
                    if c == 0x07 {
                        i += 1;
                        break;
                    }
                    if c == 0x1B && i + 1 < line.len() && line[i + 1] == b'\\' {
                        i += 2;
                        break;
                    }
                    i += 1;
                }
                continue;
            }

            if matches!(next, b'@'..=b'Z' | b'\\'..=b'_') {
                i += 2;
                continue;
            }

            i += 1;
            continue;
        }

        if b == b'\r' || b == b'\n' {
            i += 1;
            continue;
        }

        if b <= 0x1F {
            if b == b'\t' {
                out.push(b);
            }
            i += 1;
            continue;
        }

        if b == 0x7F {
            i += 1;
            continue;
        }

        out.push(b);
        i += 1;
    }
}

fn trim_spaces_tabs(bytes: &[u8]) -> &[u8] {
    let mut start = 0usize;
    while start < bytes.len() && (bytes[start] == b' ' || bytes[start] == b'\t') {
        start += 1;
    }
    let mut end = bytes.len();
    while end > start && (bytes[end - 1] == b' ' || bytes[end - 1] == b'\t') {
        end -= 1;
    }
    &bytes[start..end]
}

fn main() -> io::Result<()> {
    if io::stdin().is_terminal() {
        // STDIN is not a pipe. it is an interactive TTY. no EOF will arrive automatically, so the app will just hang.
        return Ok(());
    }

    let mut stdin_handle = io::BufReader::new(io::stdin().lock());
    let mut stdout_handle = BufWriter::new(io::stdout().lock());
    let eol = if cfg!(windows) { "\r\n" } else { "\n" };

    let mut line_buf = Vec::<u8>::new();
    let mut stripped_buf = Vec::<u8>::new();

    let mut wrote_any = false;

    loop {
        line_buf.clear();
        let n = stdin_handle.read_until(b'\n', &mut line_buf)?;
        if n == 0 {
            break;
        }

        strip_ansi_and_controls_from_bytes_line(&line_buf, &mut stripped_buf);
        let trimmed = trim_spaces_tabs(&stripped_buf);

        if !trimmed.is_empty() {
            if wrote_any {
                stdout_handle.write_all(eol.as_bytes())?;
            }
            stdout_handle.write_all(trimmed)?;
            wrote_any = true;
        }
    }

    stdout_handle.flush()
}
