use super::*;
fn malformed() -> ColibriError {
    BLDV_013.error("A tar entry is invalid, truncated or too large")
}
fn text(bytes: &[u8]) -> Result<&str> {
    let content = bytes.split(|b| *b == 0).next().unwrap();
    std::str::from_utf8(content)
        .map(str::trim)
        .map_err(|e| BLDV_013.caused_by(e))
}
fn size(bytes: &[u8]) -> Result<usize> {
    if bytes[0] & 0x80 != 0 {
        let v = usize::from(bytes[0] & 0x7f);
        return bytes[1..]
            .iter()
            .try_fold(v, |n, &b| n.checked_mul(256)?.checked_add(b.into()))
            .ok_or_else(malformed);
    }
    let octal = text(bytes)?;
    if octal.is_empty() {
        return Ok(0);
    }
    usize::from_str_radix(octal, 8).map_err(|e| BLDV_013.caused_by(e))
}

/// PAX lengths include their decimal length field, space and line ending.
/// Ignore an incomplete trailing record instead of using it as a filename.
fn pax_path(mut data: &[u8]) -> Option<String> {
    let mut path = None;
    while !data.is_empty() {
        let Some(space) = data.iter().position(|b| *b == b' ') else {
            break;
        };
        let size = std::str::from_utf8(&data[..space])
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or_default();
        if size <= space + 1 || size > data.len() {
            break;
        }
        let record = &data[space + 1..size - 1];
        if let Some(raw) = record.strip_prefix(b"path=") {
            path = Some(String::from_utf8_lossy(raw).into_owned());
        }
        data = &data[size..];
    }
    path
}
fn filename(header: &[u8]) -> Result<String> {
    let name = text(&header[..100])?;
    let prefix = text(&header[345..500])?;
    Ok(if prefix.is_empty() {
        name.into()
    } else {
        format!("{prefix}/{name}")
    })
}

#[derive(Default)]
struct Reader {
    pending: Option<String>,
    entries: Vec<VerificationArchiveEntry>,
    bytes: usize,
}
impl Reader {
    fn record(
        &mut self,
        header: &[u8],
        data: &[u8],
        limits: &BuildVerificationLimits,
    ) -> Result<()> {
        match header[156] {
            b'L' => self.pending = Some(text(data)?.into()),
            b'x' => self.pending = pax_path(data).or(self.pending.take()),
            b'g' => {
                if pax_path(data).is_some() {
                    return Err(BLDV_013.error("A global PAX header cannot redefine paths"));
                }
            }
            b'0' | 0 | b'5' => self.file(header, data, limits)?,
            _ => {
                return Err(
                    BLDV_013.error("Only tar directory and regular file entries are supported")
                );
            }
        }
        Ok(())
    }
    fn file(&mut self, header: &[u8], data: &[u8], limits: &BuildVerificationLimits) -> Result<()> {
        assert_archive_limit("file count", self.entries.len() + 1, limits.max_files)?;
        assert_archive_limit("individual file byte", data.len(), limits.max_file_bytes)?;
        self.bytes = self.bytes.saturating_add(data.len());
        assert_archive_limit("extracted byte", self.bytes, limits.max_extracted_bytes)?;
        let directory = header[156] == b'5';
        let path = match self.pending.take() {
            Some(path) => path,
            None => filename(header)?,
        };
        self.entries.push(VerificationArchiveEntry {
            path,
            bytes: data.to_vec(),
            directory,
        });
        Ok(())
    }
}
pub(super) fn parse(
    mut bytes: &[u8],
    limits: &BuildVerificationLimits,
) -> Result<Vec<VerificationArchiveEntry>> {
    let mut reader = Reader::default();
    while let Some((header, payload)) = bytes.split_at_checked(512) {
        if header.iter().all(|n| *n == 0) {
            break;
        }
        let len = size(&header[124..136])?;
        let data = payload.get(..len).ok_or_else(malformed)?;
        reader.record(header, data, limits)?;
        bytes = payload.get(len.next_multiple_of(512)..).unwrap_or_default();
    }
    Ok(reader.entries)
}
