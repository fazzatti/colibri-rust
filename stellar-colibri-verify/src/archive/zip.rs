use super::*;

fn corrupt() -> ColibriError {
    BLDV_061.error("Corrupt or truncated ZIP descriptor")
}
fn unsupported(feature: &str) -> ColibriError {
    BLDV_097.error(format!("Unsupported ZIP feature {feature}"))
}
/// Integers are only read from fixed-size, range-checked headers.
fn small(header: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes(header[offset..offset + 2].try_into().unwrap())
}
fn long(header: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(header[offset..offset + 4].try_into().unwrap())
}
fn field(header: &[u8], offset: usize) -> usize {
    small(header, offset).into()
}

struct Directory<'a> {
    records: &'a [u8],
    entries: usize,
    files: &'a [u8],
}
fn directory<'a>(data: &'a [u8], limits: &BuildVerificationLimits) -> Result<Directory<'a>> {
    let start = data.len().saturating_sub(65557);
    let end = data[start..]
        .windows(22)
        .rposition(|w| w.starts_with(b"PK\x05\x06"))
        .ok_or_else(corrupt)?
        + start;
    let header = &data[end..];
    let count = small(header, 10);
    let size = long(header, 12);
    let offset = long(header, 16);
    if small(header, 4) != 0
        || small(header, 6) != 0
        || small(header, 8) != count
        || count == u16::MAX
        || size == u32::MAX
        || offset == u32::MAX
    {
        return Err(unsupported("multi-disk or ZIP64"));
    }
    if field(header, 20) != header.len() - 22 {
        return Err(corrupt());
    }
    assert_archive_limit("file count", count.into(), limits.max_files)?;
    let (files, table) = data[..end]
        .split_at_checked(offset as usize)
        .ok_or_else(corrupt)?;
    let records = table.get(..size as usize).ok_or_else(corrupt)?;
    Ok(Directory {
        files,
        entries: count.into(),
        records,
    })
}
fn filename(raw: &[u8], flags: u16) -> Result<&str> {
    if flags & 0x800 == 0 && !raw.is_ascii() {
        return Err(unsupported("legacy name encoding"));
    }
    std::str::from_utf8(raw).map_err(|e| unsupported("invalid UTF-8").with_cause(e))
}
fn is_directory(name: &str, header: &[u8]) -> Result<bool> {
    let attributes = long(header, 38);
    let kind = if small(header, 4) >> 8 == 3 {
        (attributes >> 16) & 0o170000
    } else {
        0
    };
    match kind {
        0 | 0o100000 | 0o040000 => {
            Ok(name.ends_with('/') || kind == 0o040000 || (attributes & 0x10 != 0 && kind == 0))
        }
        _ => Err(unsupported("special file")),
    }
}
struct Entry<'a> {
    name: &'a str,
    directory: bool,
    method: u16,
    crc: u32,
    size: usize,
    compressed: usize,
    local: usize,
}
impl<'a> Entry<'a> {
    fn next(records: &mut &'a [u8]) -> Result<Self> {
        let (header, values) = records.split_at_checked(46).ok_or_else(corrupt)?;
        if !header.starts_with(b"PK\x01\x02") {
            return Err(corrupt());
        }
        let len = field(header, 28);
        let (fields, tail) = values
            .split_at_checked(len + field(header, 30) + field(header, 32))
            .ok_or_else(corrupt)?;
        let flags = small(header, 8);
        let method = small(header, 10);
        if flags & 1 != 0 {
            return Err(unsupported("encryption"));
        }
        if !matches!(method, 0 | 8) {
            return Err(unsupported("compression method"));
        }
        let name = filename(&fields[..len], flags)?;
        let directory = is_directory(name, header)?;
        *records = tail;
        Ok(Self {
            name,
            directory,
            method,
            crc: long(header, 16),
            size: long(header, 24) as usize,
            compressed: long(header, 20) as usize,
            local: long(header, 42) as usize,
        })
    }
    fn payload<'b>(&self, files: &'b [u8]) -> Result<&'b [u8]> {
        let (local, data) = files
            .get(self.local..)
            .and_then(|s| s.split_at_checked(30))
            .ok_or_else(corrupt)?;
        if !local.starts_with(b"PK\x03\x04")
            || small(local, 8) != self.method
            || small(local, 6) & 1 != 0
        {
            return Err(corrupt());
        }
        let len = field(local, 26);
        if data.get(..len) != Some(self.name.as_bytes()) {
            return Err(corrupt());
        }
        data.get(len + field(local, 28)..)
            .and_then(|s| s.get(..self.compressed))
            .ok_or_else(corrupt)
    }
    fn extract(&self, files: &[u8]) -> Result<Vec<u8>> {
        let data = self.payload(files)?;
        let bytes = if self.directory {
            vec![]
        } else if self.method == 0 {
            if data.len() != self.size {
                return Err(corrupt());
            }
            data.to_vec()
        } else {
            bounded(
                &mut flate2::read::DeflateDecoder::new(data),
                self.size,
                BLDV_061,
            )?
        };
        if bytes.len() != self.size {
            return Err(corrupt());
        }
        if !self.directory {
            let crc = crc32fast::hash(&bytes);
            if crc != self.crc {
                return Err(
                    BLDV_096.data(json!({"path":self.name,"expected":self.crc,"actual":crc}))
                );
            }
        }
        Ok(bytes)
    }
}
pub(super) fn parse(
    data: &[u8],
    limits: &BuildVerificationLimits,
) -> Result<Vec<VerificationArchiveEntry>> {
    let mut dir = directory(data, limits)?;
    let mut total = 0usize;
    let mut out = Vec::with_capacity(dir.entries);
    for _ in 0..dir.entries {
        let entry = Entry::next(&mut dir.records)?;
        // Budget the descriptor before reading or inflating the next local file.
        total = total.saturating_add(entry.size);
        assert_archive_limit("extracted byte", total, limits.max_extracted_bytes)?;
        assert_archive_limit("individual file byte", entry.size, limits.max_file_bytes)?;
        let bytes = entry.extract(dir.files)?;
        out.push(VerificationArchiveEntry {
            path: entry.name.into(),
            bytes,
            directory: entry.directory,
        });
    }
    if !dir.records.is_empty() {
        return Err(corrupt());
    }
    Ok(out)
}
