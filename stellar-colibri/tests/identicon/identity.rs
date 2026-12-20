use super::*;

#[test]
fn galaxy_reference() {
    let id = generate_identicon(KEY).unwrap();
    assert_eq!(rows(&id), corpus()["vectors"][0]["matrix"]);
    assert_eq!(id.color().rgb(), [204, 98, 61]);
    assert_eq!(id.hue(), 11. / 255.);
}

#[test]
fn second_reference() {
    let id = Identicon::new(OTHER).unwrap();
    assert_eq!(rows(&id), corpus()["vectors"][1]["matrix"]);
    assert_eq!(json!(id.color().rgb()), corpus()["vectors"][1]["color"])
}

#[test]
fn entire_hue_palette() {
    let palette = hues()
        .map(|key| Identicon::new(&key).unwrap().color().rgb())
        .collect::<Vec<_>>();
    assert_eq!(json!(palette), corpus()["hues"])
}
fn patterns() -> impl Iterator<Item = String> {
    (0..28).map(|index| {
        let mut key = [0; 32];
        key[2..6].copy_from_slice(&(1u32 << (31 - index)).to_be_bytes());
        account_id(key).to_string()
    })
}
fn expected_bits() -> Vec<Matrix> {
    (0..28)
        .map(|i| std::array::from_fn(|y| std::array::from_fn(|x| y * 4 + x.min(6 - x) == i)))
        .collect()
}

#[test]
fn mirrored_basis_account() {
    let images = patterns()
        .map(|s| *Identicon::new(&s).unwrap().matrix())
        .collect::<Vec<_>>();
    assert_eq!(images, expected_bits())
}
fn unused() -> String {
    let mut bytes = [255; 32];
    bytes[1..5].fill(0);
    bytes[5] = 15;
    account_id(bytes).to_string()
}

#[test]
fn ignored_bytes_have_no_influence() {
    let id = Identicon::new(&unused()).unwrap();
    assert_eq!(id.color().rgb(), [204, 61, 61]);
    assert_eq!(*id.matrix(), [[false; 7]; 7])
}

#[test]
fn immutable_and_deterministic() {
    let a = generate_identicon(KEY).unwrap();
    let mut copy = *a.matrix();
    copy[0].fill(false);
    assert_ne!(&copy, a.matrix());
    assert_eq!(a, icon());
    assert_eq!(a.public_key(), KEY);
}

#[test]
fn bad_address() {
    let e = Identicon::new("garbage").unwrap_err();
    assert!(e.is(IDICON_001));
    assert_eq!(e.source, "@colibri/identicon");
    assert_eq!(e.name, "IdenticonError IDICON_001");
}

#[test]
fn unsupported_muxed() {
    let address = muxed_account(&account_id([42; 32]), 9).to_string();
    assert!(Identicon::new(&address).unwrap_err().is(IDICON_001))
}

#[test]
fn corrupt_checksum() {
    assert!(
        Identicon::new(&format!("{}A", &KEY[..55]))
            .unwrap_err()
            .is(IDICON_001)
    )
}

#[test]
fn contract_reference() {
    let id = Identicon::new(&contract(KEY)).unwrap();
    assert_eq!(rows(&id), corpus()["vectors"][0]["matrix"]);
    assert_eq!(json!(id.color().rgb()), corpus()["vectors"][0]["color"])
}

#[test]
fn second_contract_reference() {
    let id = Identicon::new(&contract(OTHER)).unwrap();
    assert_eq!(rows(&id), corpus()["vectors"][1]["matrix"]);
    assert_eq!(json!(id.color().rgb()), corpus()["vectors"][1]["color"])
}

#[test]
fn contract_hue_palette() {
    let palette = hues()
        .map(|key| Identicon::new(&contract(&key)).unwrap().color().rgb())
        .collect::<Vec<_>>();
    assert_eq!(json!(palette), corpus()["hues"])
}

#[test]
fn mirrored_basis_contract() {
    let images = patterns()
        .map(|s| *Identicon::new(&contract(&s)).unwrap().matrix())
        .collect::<Vec<_>>();
    assert_eq!(images, expected_bits())
}

#[test]
fn stable_contract_without_network() {
    let key = contract(KEY);
    let id = Identicon::new(&key).unwrap();
    assert_eq!(id.public_key(), key);
    assert_eq!(id, generate_identicon(&key).unwrap())
}

#[test]
fn unused_contract_bits_do_not_mark_the_type() {
    let id = Identicon::new(&contract(&unused())).unwrap();
    let zero = Identicon::new(&ContractId(Hash([0; 32])).to_string()).unwrap();
    assert_ne!(id.public_key(), zero.public_key());
    assert_eq!(id.matrix(), zero.matrix());
    assert_eq!(id.color(), zero.color())
}

#[test]
fn unique_stable_codes() {
    let codes = [
        IDICON_001, IDICON_002, IDICON_003, IDICON_004, IDICON_005, IDICON_006, IDICON_007,
        IDICON_008, IDICON_009, IDICON_010,
    ];
    let names = codes
        .map(|c| c.condition)
        .into_iter()
        .collect::<std::collections::HashSet<_>>();
    assert_eq!(names.len(), 10);
    assert_eq!(
        codes.map(|c| c.data(json!(1)).to_json()["code"].clone()),
        [
            "IDICON_001",
            "IDICON_002",
            "IDICON_003",
            "IDICON_004",
            "IDICON_005",
            "IDICON_006",
            "IDICON_007",
            "IDICON_008",
            "IDICON_009",
            "IDICON_010"
        ]
    )
}
