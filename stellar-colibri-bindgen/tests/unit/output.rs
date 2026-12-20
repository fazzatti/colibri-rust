use super::*;
#[test]
fn successful_creation_is_reported_once() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("mod.rs");
    let item = Pending {
        path: path.clone(),
        name: "mod.rs",
        text: "module",
        replace: false,
    };
    let result = save(vec![item], Default::default()).unwrap();
    assert_eq!(result.written, ["mod.rs"]);
    assert_eq!(fs::read_to_string(path).unwrap(), "module");
}
#[test]
fn concurrent_create_preserves_destination_and_removes_temporary_sibling() {
    let root = tempfile::tempdir().unwrap();
    let file = root.path().join("client.rs");
    let pending = Pending {
        path: file.clone(),
        name: "client.rs",
        text: "new",
        replace: false,
    };
    fs::write(&file, "written after preflight").unwrap();
    assert!(
        save(vec![pending], Default::default())
            .unwrap_err()
            .is(CBG_004)
    );
    assert_eq!(fs::read_to_string(file).unwrap(), "written after preflight");
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}
#[test]
fn failed_replacement_preserves_the_destination_directory() {
    let root = tempfile::tempdir().unwrap();
    let path = root.path().join("client.rs");
    let pending = Pending {
        path: path.clone(),
        name: "client.rs",
        text: "new",
        replace: true,
    };
    fs::create_dir(&path).unwrap();
    assert!(pending.write().is_err());
    assert!(path.is_dir());
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 1);
}
