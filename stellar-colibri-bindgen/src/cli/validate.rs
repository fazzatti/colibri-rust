use super::*;
use std::fs;

fn fail(message: &str, err: io::Error) -> ColibriError {
    let code = if err.kind() == io::ErrorKind::PermissionDenied {
        CBG_004
    } else {
        CBG_001
    };
    code.error(format!("{message}. {err}")).with_cause(err)
}
fn input_error(e: io::Error) -> ColibriError {
    fail("Cannot read the Wasm file", e)
}
fn input(path: &Path) -> Result<()> {
    let info = path.metadata().map_err(input_error)?;
    if !info.is_file() {
        return Err(CBG_001.error("Choose a regular Wasm file"));
    }
    fs::File::open(path).map(drop).map_err(input_error)
}
fn output(path: &Path) -> Result<()> {
    check_directory(path)?;
    std::path::absolute(path)
        .map_err(output::io_error)
        .and_then(|full| parent_directory(&full, &mut |p| p.metadata().map(|m| m.is_dir())))
}
fn parent_directory(path: &Path, is_dir: &mut dyn FnMut(&Path) -> io::Result<bool>) -> Result<()> {
    for p in path.ancestors() {
        match is_dir(p) {
            Ok(true) => return Ok(()),
            Ok(false) => return Err(CBG_001.error("The output directory or its parent is a file")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => continue,
            Err(e) => return Err(fail("Cannot access the output directory", e)),
        }
    }
    Err(CBG_001.error("Missing output filesystem root"))
}
fn endpoint(value: &str, http: bool) -> Result<()> {
    let config = NetworkConfig::testnet().with_endpoints(Endpoints {
        allow_http: Some(http),
        ..Default::default()
    });
    if value.contains("://") && config.validate_endpoint(value).is_ok() {
        return Ok(());
    }
    Err(CBG_001.error("Use a complete HTTPS RPC URL or pass --allow-http to use HTTP"))
}
/// Check one answer without creating directories or making network requests.
pub fn validate_cli_value(key: &str, value: &str, allow_http: bool) -> Result<()> {
    if value.trim().is_empty() {
        return Err(CBG_001.error(format!("A value for --{key} is required")));
    }
    let choices = options::choices(key);
    if !choices.is_empty() && !choices.iter().any(|&(s, _)| s == value) {
        return Err(CBG_001.error(format!(
            "Choose --{key} {}",
            choices
                .iter()
                .map(|(s, _)| *s)
                .collect::<Vec<_>>()
                .join("|")
        )));
    }
    validate_text(key, value, allow_http)
}
fn validate_text(key: &str, value: &str, allow_http: bool) -> Result<()> {
    match key {
        "wasm" | "out" if value.contains('\0') => {
            Err(CBG_001.error("Paths cannot contain null characters"))
        }
        "wasm" => input(Path::new(value)),
        "out" => output(Path::new(value)),
        "contract-id" => value
            .parse::<ContractId>()
            .map(drop)
            .map_err(|_| CBG_001.error("Enter a C-address with a valid checksum (56 characters)")),
        "wasm-hash" => keys::parse_hash(value)
            .map(drop)
            .map_err(|_| CBG_001.error("Enter exactly 64 hexadecimal digits for the Wasm hash")),
        "rpc-url" => endpoint(value, allow_http),
        "client-name" | "class-name" => validate_client_name(value),
        "package-name" => validate_package_name(value),
        _ => Ok(()),
    }
}
#[cfg(test)]
#[path = "../../tests/unit/cli/validate.rs"]
mod tests;
