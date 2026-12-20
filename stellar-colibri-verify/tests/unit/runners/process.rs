use super::*;
#[test]
fn child_wait_failure_preserves_operating_system_details() {
    let err = wait_error(std::io::Error::other("process is no longer available"));
    assert!(err.is(BLDV_038));
    assert_eq!(
        std::error::Error::source(&err).unwrap().to_string(),
        "process is no longer available"
    );
}
