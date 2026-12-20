use super::*;
use std::error::Error;

#[test]
fn workspace_io_retains_the_native_filesystem_error() {
    let e = workspace_io(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
    let original = e
        .source()
        .unwrap()
        .downcast_ref::<std::io::Error>()
        .unwrap();
    assert_eq!(original.kind(), std::io::ErrorKind::PermissionDenied);
}
