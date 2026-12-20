# stellar_colibri_verify::archive

[API reference](../README.md) · [Limit source, image and Docker access](../../guides/isolation.md)

Bounded extraction into a disposable workspace. Archive paths are normalized before any write, and links and non-regular files are rejected.

## On this page

**Struct** [`DefaultVerificationArchiveExtractor`](#struct-defaultverificationarchiveextractor) · [`ResolvedVerificationSource`](#struct-resolvedverificationsource) · [`VerificationArchiveEntry`](#struct-verificationarchiveentry) · [`VerificationArchiveExtractorInput`](#struct-verificationarchiveextractorinput) · [`VerificationArchiveExtractorOutput`](#struct-verificationarchiveextractoroutput)

**Enum** [`ResolvedSourceContent`](#enum-resolvedsourcecontent)

**Trait** [`VerificationArchiveExtractor`](#trait-verificationarchiveextractor)

**Function** [`assert_archive_limit`](#function-assert_archive_limit) · [`decode_archive`](#function-decode_archive) · [`detect_archive_format`](#function-detect_archive_format) · [`materialize_archive_entries`](#function-materialize_archive_entries) · [`normalize_archive_path`](#function-normalize_archive_path) · [`normalize_source_path`](#function-normalize_source_path) · [`resolve_archive_destination`](#function-resolve_archive_destination)

## Function assert_archive_limit

Reject a measured value above its inclusive bound and report all three arguments.

`pub fn assert_archive_limit(limit: &str, actual: usize, maximum: usize) -> Result<()>` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L37)

## Function decode_archive

Decode only regular files and directory records. Extraction additionally validates the single-root topology and all destinations.

`pub fn decode_archive(bytes: &[u8], format: VerificationArchiveFormat, limits: &BuildVerificationLimits) -> Result<Vec<VerificationArchiveEntry>>` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L222)

## Struct DefaultVerificationArchiveExtractor

Copies local trees or extracts single-root tar, gzip tar and ZIP archives.

`pub struct DefaultVerificationArchiveExtractor;` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L179)

[Default implementation](../../../stellar-colibri-verify/src/archive/mod.rs#L178).

| Method | Behavior |
| --- | --- |
| [`pub fn extract_into(source: &ResolvedVerificationSource, workspace: &Path, limits: &BuildVerificationLimits) -> Result<VerificationArchiveExtractorOutput>`](../../../stellar-colibri-verify/src/archive/mod.rs#L197) | Synchronous interface for offline callers. |

**Conversions and other implementations**

- [`impl VerificationArchiveExtractor for DefaultVerificationArchiveExtractor`](../../../stellar-colibri-verify/src/archive/mod.rs#L181)

## Function detect_archive_format

Prefer an explicit format or infer it from the archive name without query or fragment.

`pub fn detect_archive_format(name: &str, explicit: Option<VerificationArchiveFormat>) -> Result<VerificationArchiveFormat>` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L20)

## Function materialize_archive_entries

Materialize prevalidated entries without overwriting existing files or following symbolic links under the workspace's source directory.

`pub fn materialize_archive_entries(root: &Path, entries: &[VerificationArchiveEntry]) -> Result<()>` · [Source](../../../stellar-colibri-verify/src/archive/files.rs#L27)

## Function normalize_archive_path

Enforce the UTF-16 path budget, remove redundant separators and reject traversal.

`pub fn normalize_archive_path(path: &str, limits: &BuildVerificationLimits) -> Result<String>` · [Source](../../../stellar-colibri-verify/src/archive/paths.rs#L27)

## Function normalize_source_path

Convert a local OS path to an archive-relative UTF-8 path.

`pub fn normalize_source_path(path: &Path, limits: &BuildVerificationLimits) -> Result<String>` · [Source](../../../stellar-colibri-verify/src/archive/files.rs#L110)

## Function resolve_archive_destination

Join a checked relative member name to the absolute workspace path without doing I/O.

`pub fn resolve_archive_destination(root: &Path, relative_path: &str) -> Result<PathBuf>` · [Source](../../../stellar-colibri-verify/src/archive/paths.rs#L34)

## Enum ResolvedSourceContent

Bytes or local directory supplied to an extractor.

`pub enum ResolvedSourceContent` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L66)

| Variant and payload | Behavior |
| --- | --- |
| [`Archive { bytes: Arc<[u8]>, name: String, format: Format }`](../../../stellar-colibri-verify/src/archive/mod.rs#L68) | Downloaded or caller-supplied archive. `bytes` Original archive contents, still compressed where applicable. `name` File name or locator used to infer the format. `format` Parser selected for these bytes. |
| [`Directory(PathBuf)`](../../../stellar-colibri-verify/src/archive/mod.rs#L77) | Directory to copy into the disposable build workspace. |

## Struct ResolvedVerificationSource

Source material paired with the evidence for its resolution.

`pub struct ResolvedVerificationSource` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L81)

| Public field | Behavior |
| --- | --- |
| [`content: ResolvedSourceContent`](../../../stellar-colibri-verify/src/archive/mod.rs#L83) | Source input to copy or unpack. |
| [`evidence: VerificationSourceEvidence`](../../../stellar-colibri-verify/src/archive/mod.rs#L85) | Origins, source digest and any policy decisions available before extraction. |

| Method | Behavior |
| --- | --- |
| [`pub fn archive(name: impl Into<String>, bytes: impl Into<Arc<[u8]>>, format: Option<Format>) -> Result<Self>`](../../../stellar-colibri-verify/src/archive/mod.rs#L94) | Record an in-memory archive with its measured size, SHA-256 and selected format. |
| [`pub fn directory(path: impl Into<PathBuf>) -> Self`](../../../stellar-colibri-verify/src/archive/mod.rs#L126) | Record a local source path without reading it. |

## Struct VerificationArchiveEntry

Decoded regular file or directory, prior to destination validation.

`pub struct VerificationArchiveEntry` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L56)

| Public field | Behavior |
| --- | --- |
| [`path: String`](../../../stellar-colibri-verify/src/archive/mod.rs#L58) | Relative member name subject to normalization before extraction. |
| [`bytes: Vec<u8>`](../../../stellar-colibri-verify/src/archive/mod.rs#L60) | Uncompressed file contents. |
| [`directory: bool`](../../../stellar-colibri-verify/src/archive/mod.rs#L62) | True for a directory entry. |

## Trait VerificationArchiveExtractor

Provide a build tree from a resolved source under the supplied limits.

`pub trait VerificationArchiveExtractor: Send + Sync` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L170)

| Method | Behavior |
| --- | --- |
| [`async fn extract(&self, input: VerificationArchiveExtractorInput<'_>) -> Result<VerificationArchiveExtractorOutput>`](../../../stellar-colibri-verify/src/archive/mod.rs#L172) | Copy or unpack into this run's workspace and return the measured root. |

**Available implementations**

- [`impl VerificationArchiveExtractor for DefaultVerificationArchiveExtractor`](../../../stellar-colibri-verify/src/archive/mod.rs#L181)

## Struct VerificationArchiveExtractorInput

Borrowed source, workspace and extraction budget for one build.

`pub struct VerificationArchiveExtractorInput<'a>` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L148)

| Public field | Behavior |
| --- | --- |
| [`source: &'a ResolvedVerificationSource`](../../../stellar-colibri-verify/src/archive/mod.rs#L150) | Resolved material, including any remote origin information. |
| [`workspace_directory: &'a Path`](../../../stellar-colibri-verify/src/archive/mod.rs#L152) | Disposable directory that will hold the extracted source tree. |
| [`limits: &'a BuildVerificationLimits`](../../../stellar-colibri-verify/src/archive/mod.rs#L154) | Maximum sizes, entry count and path length allowed for this run. |

## Struct VerificationArchiveExtractorOutput

Build root and measured extraction totals.

`pub struct VerificationArchiveExtractorOutput` · [Source](../../../stellar-colibri-verify/src/archive/mod.rs#L158)

| Public field | Behavior |
| --- | --- |
| [`source_directory: PathBuf`](../../../stellar-colibri-verify/src/archive/mod.rs#L160) | Working directory for the build command. |
| [`format: Option<VerificationArchiveFormat>`](../../../stellar-colibri-verify/src/archive/mod.rs#L162) | Archive format used, absent when copying a directory. |
| [`files: usize`](../../../stellar-colibri-verify/src/archive/mod.rs#L164) | Number of source entries handled by the extractor. |
| [`extracted_bytes: usize`](../../../stellar-colibri-verify/src/archive/mod.rs#L166) | Total uncompressed file bytes. |
