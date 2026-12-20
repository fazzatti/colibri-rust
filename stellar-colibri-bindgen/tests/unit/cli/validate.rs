use super::*;
#[test]
fn accepts_real_root_after_absent_parents() {
    parent_directory(Path::new("/a/b"), &mut |p| {
        if p.parent().is_none() {
            Ok(true)
        } else {
            Err(io::ErrorKind::NotFound.into())
        }
    })
    .unwrap()
}
#[test]
fn missing_wasm_can_be_corrected() {
    assert!(input_error(io::ErrorKind::NotFound.into()).is(CBG_001));
}
#[test]
fn stops_after_a_missing_root() {
    let err = parent_directory(Path::new("/a/b"), &mut |_| {
        Err(io::ErrorKind::NotFound.into())
    })
    .unwrap_err();
    assert!(err.message.contains("root"));
}
#[test]
fn permission_failure_terminates_the_wizard() {
    let err = parent_directory(Path::new("/a/b"), &mut |_| {
        Err(io::ErrorKind::PermissionDenied.into())
    })
    .unwrap_err();
    assert!(err.is(CBG_004));
}
#[test]
fn existing_file_blocks_output() {
    let err = parent_directory(Path::new("/a/b"), &mut |_| Ok(false)).unwrap_err();
    assert!(err.is(CBG_001));
}
