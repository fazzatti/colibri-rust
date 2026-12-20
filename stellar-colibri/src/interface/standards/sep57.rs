use super::*;

/// Reference interfaces for the components of a SEP-57 deployment.
#[derive(Debug)]
pub struct Sep57Interfaces {
    /// Real-world asset token interface.
    pub rwa_token: Catalog,
    /// Identity verification service.
    pub identity_verifier: Catalog,
    /// Transfer and compliance checks.
    pub compliance: Catalog,
    /// Registry of claim topics and trusted issuers.
    pub claim_topics_and_issuers: Catalog,
    /// Storage interface for registered identities.
    pub identity_registry_storage: Catalog,
    /// Claims attached to an identity.
    pub identity_claims: Catalog,
    /// Issuance and validation of claims.
    pub claim_issuer: Catalog,
}
/// Minimum required service interfaces specified by SEP-57.
#[derive(Debug)]
pub struct Sep57Minimum {
    /// Required identity-verification subset.
    pub identity_verifier: Catalog,
    /// Required compliance subset.
    pub compliance: Catalog,
}
/// SEP-57 reference and minimum interfaces. The default catalog selects the real-world
/// asset token.
#[derive(Debug)]
pub struct Sep57Catalog {
    /// Full reference interfaces.
    pub reference: Sep57Interfaces,
    /// Minimum service requirements.
    pub minimum: Sep57Minimum,
}
impl std::ops::Deref for Sep57Catalog {
    type Target = Catalog;
    fn deref(&self) -> &Self::Target {
        &self.reference.rwa_token
    }
}
fn catalog(make: fn(&str) -> Interface) -> Catalog {
    Catalog::build(57, &["0.3.0", "0.4.0"], make)
}
/// SEP-57 real-world asset token and associated service interfaces.
pub static SEP57: LazyLock<Sep57Catalog> = LazyLock::new(|| Sep57Catalog {
    reference: Sep57Interfaces {
        rwa_token: catalog(|_| token()),
        identity_verifier: catalog(|_| verifier()),
        compliance: catalog(|_| compliance()),
        claim_topics_and_issuers: catalog(|_| topics()),
        identity_registry_storage: catalog(|_| registry()),
        identity_claims: catalog(|_| claims()),
        claim_issuer: catalog(|_| {
            Interface::new(
                "claim-issuer",
                "Claim Issuer",
                [Function::new("is_claim_valid")
                    .input("identity", Address)
                    .input("claim_topic", U32)
                    .input("scheme", U32)
                    .input("sig_data", Bytes)
                    .input("claim_data", Bytes)],
            )
        }),
    },
    minimum: Sep57Minimum {
        identity_verifier: catalog(|_| {
            Interface::new(
                "identity-verifier-minimum",
                "Minimum Identity Verifier",
                verification_hooks(),
            )
        }),
        compliance: catalog(|_| {
            Interface::new(
                "compliance-minimum",
                "Minimum Compliance",
                compliance_hooks(),
            )
            .with_types([snapshot(), transfer_kind()])
        }),
    },
});

fn token() -> Interface {
    Interface::new(
        "rwa-token",
        "RWA Token",
        [
            Function::new("total_supply").output(I128),
            Function::new("forced_transfer")
                .input("from", Address)
                .input("to", Address)
                .input("amount", I128)
                .input("operator", Address),
            Function::new("mint")
                .input("to", Address)
                .input("amount", I128)
                .input("operator", Address),
            Function::new("burn")
                .input("user_address", Address)
                .input("amount", I128)
                .input("operator", Address),
            Function::new("recover_balance")
                .input("old_account", Address)
                .input("new_account", Address)
                .input("operator", Address)
                .output(Bool),
            Function::new("set_address_frozen")
                .input("user_address", Address)
                .input("freeze", Bool)
                .input("operator", Address),
            Function::new("freeze_partial_tokens")
                .input("user_address", Address)
                .input("amount", I128)
                .input("operator", Address),
            Function::new("unfreeze_partial_tokens")
                .input("user_address", Address)
                .input("amount", I128)
                .input("operator", Address),
            Function::new("is_frozen")
                .input("user_address", Address)
                .output(Bool),
            Function::new("get_frozen_tokens")
                .input("user_address", Address)
                .output(I128),
            Function::new("version").output(String),
            Function::new("onchain_id").output(Address),
            Function::new("set_compliance")
                .input("compliance", Address)
                .input("operator", Address),
            Function::new("set_identity_verifier")
                .input("identity_verifier", Address)
                .input("operator", Address),
            Function::new("compliance").output(Address),
            Function::new("identity_verifier").output(Address),
            Function::new("pause").input("caller", Address),
            Function::new("unpause").input("caller", Address),
        ],
    )
}
fn verification_hooks() -> [Function; 2] {
    [
        Function::new("verify_identity").input("user_address", Address),
        Function::new("recovery_target")
            .input("old_account", Address)
            .output(option(Address)),
    ]
}
fn verifier() -> Interface {
    let mut functions = verification_hooks().to_vec();
    functions.push(
        Function::new("set_claim_topics_and_issuers")
            .input("contract", Address)
            .input("operator", Address),
    );
    functions.push(Function::new("claim_topics_and_issuers").output(Address));
    Interface::new("identity-verifier", "Identity Verifier", functions)
}
fn snapshot() -> UserType {
    UserType::structure(
        "AccountSnapshot",
        [("address", Address), ("balance", I128), ("frozen", I128)],
    )
}
fn transfer_kind() -> UserType {
    UserType::union(
        "TransferKind",
        [
            ("Standard", None),
            ("Delegated", Some(vec![Address])),
            ("Forced", None),
        ],
    )
}
fn compliance_hooks() -> [Function; 3] {
    [
        Function::new("transferred")
            .input("from", udt("AccountSnapshot"))
            .input("to", udt("AccountSnapshot"))
            .input("amount", I128)
            .input("kind", udt("TransferKind"))
            .input("token", Address),
        Function::new("created")
            .input("to", udt("AccountSnapshot"))
            .input("amount", I128)
            .input("token", Address),
        Function::new("destroyed")
            .input("from", udt("AccountSnapshot"))
            .input("amount", I128)
            .input("token", Address),
    ]
}
fn compliance() -> Interface {
    let mut functions = vec![
        Function::new("add_module_to")
            .input("hook", udt("ComplianceHook"))
            .input("module", Address)
            .input("operator", Address),
        Function::new("remove_module_from")
            .input("hook", udt("ComplianceHook"))
            .input("module", Address)
            .input("operator", Address),
        Function::new("get_modules_for_hook")
            .input("hook", udt("ComplianceHook"))
            .output(vector(Address)),
        Function::new("is_module_registered")
            .input("hook", udt("ComplianceHook"))
            .input("module", Address)
            .output(Bool),
    ];
    functions.extend(compliance_hooks());
    Interface::new("compliance", "Compliance", functions).with_types([
        snapshot(),
        transfer_kind(),
        UserType::union(
            "ComplianceHook",
            [
                ("Transferred", None),
                ("Created", None),
                ("Destroyed", None),
            ],
        ),
    ])
}

fn topics() -> Interface {
    Interface::new(
        "claim-topics-and-issuers",
        "Claim Topics and Issuers",
        [
            Function::new("add_claim_topic")
                .input("claim_topic", U32)
                .input("operator", Address),
            Function::new("remove_claim_topic")
                .input("claim_topic", U32)
                .input("operator", Address),
            Function::new("get_claim_topics").output(vector(U32)),
            Function::new("add_trusted_issuer")
                .input("trusted_issuer", Address)
                .input("claim_topics", vector(U32))
                .input("operator", Address),
            Function::new("remove_trusted_issuer")
                .input("trusted_issuer", Address)
                .input("operator", Address),
            Function::new("update_issuer_claim_topics")
                .input("trusted_issuer", Address)
                .input("claim_topics", vector(U32))
                .input("operator", Address),
            Function::new("get_trusted_issuers").output(vector(Address)),
            Function::new("get_claim_topic_issuers")
                .input("claim_topic", U32)
                .output(vector(Address)),
            Function::new("get_claim_topics_and_issuers").output(map(U32, vector(Address))),
            Function::new("is_trusted_issuer")
                .input("issuer", Address)
                .output(Bool),
            Function::new("get_trusted_issuer_claim_topics")
                .input("trusted_issuer", Address)
                .output(vector(U32)),
            Function::new("has_claim_topic")
                .input("issuer", Address)
                .input("claim_topic", U32)
                .output(Bool),
        ],
    )
}
fn registry() -> Interface {
    Interface::new(
        "identity-registry-storage",
        "Identity Registry Storage",
        [
            Function::new("add_identity")
                .input("account", Address)
                .input("identity", Address)
                .input("country_data_list", vector(Val))
                .input("operator", Address),
            Function::new("remove_identity")
                .input("account", Address)
                .input("operator", Address),
            Function::new("modify_identity")
                .input("account", Address)
                .input("identity", Address)
                .input("operator", Address),
            Function::new("recover_identity")
                .input("old_account", Address)
                .input("new_account", Address)
                .input("operator", Address),
            Function::new("stored_identity")
                .input("account", Address)
                .output(Address),
            Function::new("get_recovered_to")
                .input("old_account", Address)
                .output(option(Address)),
        ],
    )
}
fn id() -> ScSpecTypeDef {
    BytesN(ScSpecTypeBytesN { n: 32 })
}
fn claims() -> Interface {
    Interface::new(
        "identity-claims",
        "Identity Claims",
        [
            Function::new("add_claim")
                .input("topic", U32)
                .input("scheme", U32)
                .input("issuer", Address)
                .input("signature", Bytes)
                .input("data", Bytes)
                .input("uri", String)
                .output(id()),
            Function::new("get_claim")
                .input("claim_id", id())
                .output(udt("Claim")),
            Function::new("get_claim_ids_by_topic")
                .input("topic", U32)
                .output(vector(id())),
        ],
    )
    .with_types([UserType::structure(
        "Claim",
        [
            ("data", Bytes),
            ("issuer", Address),
            ("scheme", U32),
            ("signature", Bytes),
            ("topic", U32),
            ("uri", String),
        ],
    )])
}
