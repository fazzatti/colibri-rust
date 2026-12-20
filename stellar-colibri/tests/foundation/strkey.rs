use stellar_colibri::strkey::{StrKeyType as Kind, *};
const G: &str = "GA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJVSGZ";
const M: &str = "MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAAAAAAAACJUQ";
const S: &str = "SBU2RRGLXH3E5CQHTD3ODLDF2BWDCYUSSBLLZ5GNW7JXHDIYKXZWHOKR";
const P: &str = "PA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAQACAQDAQCQMBYIBEFAWDANBYHRAEISCMKBKFQXDAMRUGY4DUPB6IBZGM";
const X: &str = "XBU2RRGLXH3E5CQHTD3ODLDF2BWDCYUSSBLLZ5GNW7JXHDIYKXZWGTOG";
const T: &str = "TBU2RRGLXH3E5CQHTD3ODLDF2BWDCYUSSBLLZ5GNW7JXHDIYKXZWHXL7";
const C: &str = "CA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUWDA";
const L: &str = "LA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUPJN";
const B: &str = "BAAD6DBUX6J22DMZOHIEZTEQ64CVCHEDRKWZONFEUL5Q26QD7R76RGR4TU";

#[test]
fn family_names() {
    assert_eq!(Kind::PublicKey.name(), "ed25519PublicKey");
    assert_eq!(Kind::SecretSeed.name(), "ed25519SecretKey");
    assert_eq!(Kind::MuxedAddress.name(), "med25519PublicKey");
    assert_eq!(Kind::PreAuthTx.name(), "preAuthTx");
    assert_eq!(Kind::Sha256Hash.name(), "sha256Hash");
    assert_eq!(Kind::SignedPayload.name(), "signedPayload");
    assert_eq!(Kind::Contract.name(), "contract");
    assert_eq!(Kind::LiquidityPool.name(), "liquidityPool");
    assert_eq!(Kind::ClaimableBalance.name(), "claimableBalance");
}

#[test]
fn public_prefix() {
    assert_eq!(Kind::detect(G), Some(Kind::PublicKey));
}

#[test]
fn seed_prefix() {
    assert_eq!(Kind::detect(S), Some(Kind::SecretSeed));
}

#[test]
fn muxed_prefix() {
    assert_eq!(Kind::detect(M), Some(Kind::MuxedAddress));
}

#[test]
fn preauth_prefix() {
    assert_eq!(Kind::detect(T), Some(Kind::PreAuthTx));
}

#[test]
fn hash_prefix() {
    assert_eq!(Kind::detect(X), Some(Kind::Sha256Hash));
}

#[test]
fn payload_prefix() {
    assert_eq!(Kind::detect(P), Some(Kind::SignedPayload));
}

#[test]
fn contract_prefix() {
    assert_eq!(Kind::detect(C), Some(Kind::Contract));
}

#[test]
fn pool_prefix() {
    assert_eq!(Kind::detect(L), Some(Kind::LiquidityPool));
}

#[test]
fn balance_prefix() {
    assert_eq!(Kind::detect(B), Some(Kind::ClaimableBalance));
}

#[test]
fn unknown_prefix() {
    assert!(Kind::detect("ZABC123").is_none());
    assert!(Kind::detect("").is_none());
}

#[test]
fn public_shape() {
    assert!(Kind::PublicKey.matches(G));
    assert!(Kind::PublicKey.matches("GBBM6BKZPEHWYO3E3YKREDPQXMS4VK35YLNU7NFBRI26RAN7GI5POFBB"));
}

#[test]
fn wrong_public_prefix() {
    assert!(!Kind::PublicKey.matches(S));
}

#[test]
fn invalid_public_length() {
    assert!(!Kind::PublicKey.matches("GAAAAAAAACGC6"));
    assert!(!Kind::PublicKey.matches(&format!("{G}A")));
}

#[test]
fn invalid_base32() {
    assert!(!Kind::PublicKey.matches("GA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJV1G8"));
}

#[test]
fn secret_shape() {
    assert!(Kind::SecretSeed.matches(S));
}

#[test]
fn wrong_seed_prefix() {
    assert!(!Kind::SecretSeed.matches(G));
}

#[test]
fn seed_length() {
    assert!(!Kind::SecretSeed.matches("SAFGAMN5Z6IHVI3IVEPIILS7ITZDYSCEPLN4FN5Z3IY63DRH4CIYEV"));
}

#[test]
fn muxed_shape() {
    assert!(Kind::MuxedAddress.matches(M));
}

#[test]
fn wrong_muxed_prefix() {
    assert!(!Kind::MuxedAddress.matches(G));
}

#[test]
fn payload_shape() {
    assert!(Kind::SignedPayload.matches(P));
}

#[test]
fn wrong_payload_prefix() {
    assert!(!Kind::SignedPayload.matches(G));
}

#[test]
fn contract_shape() {
    assert!(Kind::Contract.matches(C));
}

#[test]
fn wrong_contract_prefix() {
    assert!(!Kind::Contract.matches(G));
}

#[test]
fn preauth_shape() {
    assert!(Kind::PreAuthTx.matches(T));
}

#[test]
fn wrong_preauth_prefix() {
    assert!(!Kind::PreAuthTx.matches(G));
}

#[test]
fn hash_shape() {
    assert!(Kind::Sha256Hash.matches(X));
}

#[test]
fn wrong_hash_prefix() {
    assert!(!Kind::Sha256Hash.matches(G));
}

#[test]
fn pool_shape() {
    assert!(Kind::LiquidityPool.matches(L));
}

#[test]
fn balance_shape() {
    assert!(Kind::ClaimableBalance.matches(B));
}

#[test]
fn public_checksums() {
    assert!(Kind::PublicKey.validate(G));
    assert!(Kind::PublicKey.validate("GBBM6BKZPEHWYO3E3YKREDPQXMS4VK35YLNU7NFBRI26RAN7GI5POFBB"));
}

#[test]
fn invalid_mod_eight() {
    assert!(!Kind::PublicKey.validate("GA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJVSGZA"));
}

#[test]
fn invalid_algorithm() {
    assert!(!Kind::PublicKey.validate("G47QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJVP2I"));
}

#[test]
fn bad_checksum() {
    let value = "GBPXXOA5N4JYPESHAADMQKBPWZWQDQ64ZV6ZL2S3LAGW4SY7NTCMWIVT";
    assert!(Kind::PublicKey.matches(value));
    assert!(!Kind::PublicKey.validate(value));
}

#[test]
fn too_few_decoded_bytes() {
    assert!(!Kind::PublicKey.validate("GAAAAAAAACGC6"));
}

#[test]
fn too_many_decoded_bytes() {
    assert!(
        !Kind::PublicKey.validate("GA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUACUSI")
    );
}

#[test]
fn rejects_noncanonical_encoding() {
    assert!(!Kind::PublicKey.validate("GBPXX0A5N4JYPESHAADMQKBPWZWQDQ64ZV6ZL2S3LAGW4SY7NTCMWIVL"));
    assert!(
        !Kind::PublicKey.validate("GCFZB6L25D26RQFDWSSBDEYQ32JHLRMTT44ZYE3DZQUTYOL7WY43PLBG++")
    );
}

#[test]
fn valid_seeds() {
    assert!(Kind::SecretSeed.validate(S));
    assert!(Kind::SecretSeed.validate("SAB5556L5AN5KSR5WF7UOEFDCIODEWEO7H2UR4S5R62DFTQOGLKOVZDY"));
}

#[test]
fn public_is_not_seed() {
    assert!(!Kind::SecretSeed.validate(G));
}

#[test]
fn valid_muxed_addresses() {
    assert!(Kind::MuxedAddress.validate(M));
    assert!(
        Kind::MuxedAddress
            .validate("MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJVAAAAAAAAAAAAAJLK")
    );
}

#[test]
fn muxed_trailing_bit() {
    assert!(
        !Kind::MuxedAddress
            .validate("MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAAAAAAAACJUR")
    );
}

#[test]
fn muxed_invalid_algorithm() {
    assert!(
        !Kind::MuxedAddress
            .validate("M47QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAAAAAAAACJUQ")
    );
}

#[test]
fn muxed_padding() {
    assert!(
        !Kind::MuxedAddress
            .validate("MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAAAAAAAACJUK===")
    );
}

#[test]
fn muxed_bad_checksum() {
    assert!(
        !Kind::MuxedAddress
            .validate("MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAAAAAAAACJUO")
    );
}

#[test]
fn muxed_wrong_byte_count() {
    assert!(
        !Kind::MuxedAddress
            .validate("MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJVAAAAAAAAAAAAAAV75I")
    );
}

#[test]
fn payload_checksums() {
    assert!(Kind::SignedPayload.validate(P));
    assert!(Kind::SignedPayload.validate("PA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAOQCAQDAQCQMBYIBEFAWDANBYHRAEISCMKBKFQXDAMRUGY4DUAAAAFGBU"));
}

#[test]
fn public_is_not_payload() {
    assert!(!Kind::SignedPayload.validate(G));
}

#[test]
fn contract_checksum() {
    assert!(Kind::Contract.validate("CA3D5KRYM6CB7OWQ6TWYRR3Z4T7GNZLKERYNZGGA5SOAOPIFY6YQGAXE"));
    assert_eq!(C.parse::<ContractId>().unwrap().to_string(), C);
}

#[test]
fn public_is_not_contract() {
    assert!(!Kind::Contract.validate(G));
}

#[test]
fn pool_checksum() {
    assert!(Kind::LiquidityPool.validate(L));
    assert_eq!(L.parse::<LiquidityPoolId>().unwrap().to_string(), L);
}

#[test]
fn public_is_not_pool() {
    assert!(!Kind::LiquidityPool.validate(G));
}

#[test]
fn balance_checksum() {
    assert!(Kind::ClaimableBalance.validate(B));
    assert_eq!(B.parse::<ClaimableBalanceId>().unwrap().to_string(), B);
}

#[test]
fn balance_trailing_bit() {
    assert!(
        !Kind::ClaimableBalance
            .validate("BAAD6DBUX6J22DMZOHIEZTEQ64CVCHEDRKWZONFEUL5Q26QD7R76RGR4TV")
    );
}

#[test]
fn public_is_not_balance() {
    assert!(!Kind::ClaimableBalance.validate(G));
}

#[test]
fn short_payload_length() {
    assert!(!Kind::SignedPayload.validate("PA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAQACAQDAQCQMBYIBEFAWDANBYHRAEISCMKBKFQXDAMRUGY4DUPB6IAAAAAAAAPM"));
}

#[test]
fn long_payload_length() {
    assert!(!Kind::SignedPayload.validate("PA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAOQCAQDAQCQMBYIBEFAWDANBYHRAEISCMKBKFQXDAMRUGY4Z2PQ"));
}

#[test]
fn missing_payload_padding() {
    assert!(!Kind::SignedPayload.validate("PA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAOQCAQDAQCQMBYIBEFAWDANBYHRAEISCMKBKFQXDAMRUGY4DXFH6"));
}

#[test]
fn unknown_balance_version() {
    assert!(
        !Kind::ClaimableBalance
            .validate("BAAT6DBUX6J22DMZOHIEZTEQ64CVCHEDRKWZONFEUL5Q26QD7R76RGXACA")
    );
}

#[test]
fn preauth_bytes_round_trip() {
    let pre = T.parse::<PreAuthTx>().unwrap();
    assert_eq!(PreAuthTx(pre.0).to_string().as_str(), T);
    assert_eq!(Sha256Hash(pre.0).to_string().as_str(), X);
}

#[test]
fn signed_payload_encodes_exact_length() {
    let key = G.parse::<Ed25519PublicKey>().unwrap();
    let payload: Vec<u8> = (1..=32).collect();
    assert_eq!(
        SignedPayload::new(key.0, &payload)
            .unwrap()
            .to_string()
            .as_str(),
        P
    );
}

#[test]
fn seed_encoding_is_explicit() {
    let seed = S.parse::<SecretSeed>().unwrap();
    assert_eq!(seed.as_unredacted().to_string().as_str(), S);
    assert!(!format!("{seed:?}").contains(S));
    assert!(S.parse::<StrKey>().is_err());
}

#[test]
fn muxed_resolves_to_a_valid_account() {
    assert!(Kind::PublicKey.validate(&muxed_to_base(M).unwrap().to_string()));
}

#[test]
fn only_base_changes_when_account_changes() {
    let expected = G.parse::<AccountId>().unwrap();
    assert_eq!(muxed_to_base(M).unwrap(), expected);
    assert_eq!(
        muxed_to_base("MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJVAAAAAAAAAAAAAJLK")
            .unwrap(),
        expected
    );
}

#[test]
fn rejects_non_muxed_address() {
    assert_eq!(muxed_to_base(G).unwrap_err().code, "ADDR_MTBA_001");
}

#[test]
fn rejects_noncanonical_muxed_address() {
    assert_eq!(
        muxed_to_base("MA7QYNF7SOWQ3GLR2BGMZEHXAVIRZA4KVWLTJJFC7MGXUA74P7UJUAAAAAAAAAAAACJUO")
            .unwrap_err()
            .code,
        "ADDR_MTBA_002"
    );
}

#[test]
fn decoded_muxed_account_has_infallible_base() {
    let account = account_id([40; 32]);
    let muxed = muxed_account(&account, u64::MAX);
    assert_eq!(
        muxed.to_string().parse::<MuxedAddress>().unwrap().id,
        u64::MAX
    );
    assert_eq!(muxed.account_id(), account);
    assert_eq!(public_key(&account), [40; 32]);
}
