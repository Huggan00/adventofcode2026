//! Helpers for reading puzzle input.

use std::io::{self, BufRead};

pub(crate) fn read_line(reader: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut line = String::new();
    if reader.read_line(&mut line)? == 0 {
        return Ok(None);
    }
    if line.contains('\0') {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "embedded NUL"));
    }
    if line.ends_with('\n') {
        line.pop();
        if line.ends_with('\r') {
            line.pop();
        }
    }
    Ok(Some(line))
}

/// Reads exactly one line, without its line ending.
///
/// An empty line is allowed, but an empty file, additional lines, embedded
/// NULs, and invalid UTF-8 return an error. LF and CRLF endings are removed;
/// the final line may omit its newline.
///
/// ```
/// use advent_of_code_2026::input::read_sequence;
///
/// let sequence = read_sequence("1,2,3\n".as_bytes())?;
/// assert_eq!(sequence, "1,2,3");
/// # Ok::<(), std::io::Error>(())
/// ```
///
/// To read standard input, pass `std::io::stdin().lock()`. For a file, use
/// `std::io::BufReader::new(std::fs::File::open(path)?)`.
pub fn read_sequence(mut reader: impl BufRead) -> io::Result<String> {
    let line = read_line(&mut reader)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "input is empty"))?;
    if read_line(&mut reader)?.is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "expected exactly one line",
        ));
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_single_lines() {
        assert_eq!(read_sequence("1,2,3\r\n".as_bytes()).unwrap(), "1,2,3");
        assert_eq!(read_sequence("\n".as_bytes()).unwrap(), "");
        assert_eq!(read_sequence("last".as_bytes()).unwrap(), "last");
    }

    #[test]
    fn rejects_invalid_sequences() {
        for input in ["", "a\nb\n", "a\n\n", "a\0b"] {
            assert_eq!(
                read_sequence(input.as_bytes()).unwrap_err().kind(),
                io::ErrorKind::InvalidData
            );
        }
        assert_eq!(
            read_sequence(&b"\xff"[..]).unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
    }

    #[test]
    fn propagates_read_errors() {
        struct FailingReader;
        impl io::Read for FailingReader {
            fn read(&mut self, _buffer: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::other("read failed"))
            }
        }
        let reader = io::BufReader::new(FailingReader);
        assert_eq!(
            read_sequence(reader).unwrap_err().kind(),
            io::ErrorKind::Other
        );
    }
}
