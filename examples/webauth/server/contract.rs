//! The server signs its own entry first. The client completes the challenge
//! with a passkey assertion. Both sides enforce the same signed invocations.
use super::*;
use stellar_colibri::{
    auth,
    processes::{AuthMode, SimulationOptions},
    values,
    webauth::*,
    wire,
    xdr::SorobanCredentials,
};

impl State {
    pub(super) async fn issue_contract(
        &self,
        config: &Contracts,
        account: &str,
    ) -> ServerResult<Output> {
        if account != config.account.to_string() {
            return Err("Unexpected account for this fixture".into());
        }

        // Bind a fresh nonce, both domains, the server key and the account in the root invocation.
        let home = &self.identity.home_domain;
        let nonce = hex::encode(generate_random_salt());
        let args = values::record([
            ("account", values::string(account)?),
            ("home_domain", values::string(home)?),
            ("web_auth_domain", values::string(home)?),
            (
                "web_auth_domain_account",
                values::string(self.server.public_key().to_string())?,
            ),
            ("nonce", values::string(nonce)?),
        ])?;

        // Ask RPC to record the entries required by web_auth_verify.
        let tx = sep45_simulation_transaction(
            config.verifier.clone(),
            args,
            AuthorizationEntries::default(),
        );
        let simulation = self
            .client
            .rpc()
            .simulate(
                &tx,
                SimulationOptions {
                    auth_mode: Some(AuthMode::Record),
                    ..Default::default()
                },
            )
            .await?;
        let until = simulation
            .latest_ledger
            .checked_add(30)
            .ok_or("Ledger overflow")?;
        let mut entries: AuthorizationEntries = simulation.auth().to_vec().try_into()?;

        // SEP-45 uses the original address credential. Normalize newly recorded
        // entries before either participant signs. Never rewrite a signed challenge.
        let mut issued = None;
        for entry in entries.iter_mut() {
            if let SorobanCredentials::AddressV2(address) = &entry.credentials {
                entry.credentials = SorobanCredentials::Address(address.clone());
            }
            if auth::address_signer(entry)? == &self.server.address() {
                *entry =
                    self.server
                        .authorize_entry(entry, until, self.client.passphrase(), None)?;
                issued = Some(wire::base64(entry)?);
            }
        }
        let expected = Sep45Verification {
            server: self.identity.clone(),
            request: Sep45Request::new(config.account.clone()),
            web_auth_contract_id: config.verifier.clone(),
            latest_ledger: simulation.latest_ledger,
            client_domain_account: None,
        };
        let raw = encode_sep45_authorization_entries(&entries)?;
        *self.smart.lock().unwrap() =
            Some((issued.ok_or("Missing server authorization")?, expected));
        Ok(json_response(
            200,
            json!({"authorization_entries":raw,"network_passphrase":self.client.passphrase()}),
        ))
    }

    pub(super) async fn check_contract(&self, raw: &str) -> ServerResult<Output> {
        // The server-signed entry identifies the exact challenge, including the nonce.
        let entries = decode_sep45_authorization_entries(raw)?;
        let entry = entries
            .iter()
            .find(|e| auth::address_signer(e).ok() == Some(&self.server.address()))
            .ok_or("Missing server entry")?;
        let key = wire::base64(entry)?;
        let Some((issued, mut expected)) = self.smart.lock().unwrap().clone() else {
            return Ok(replay());
        };
        if issued != key {
            return Ok(replay());
        }

        // Verify every role and binding, then enforce the passkey contract in simulation.
        expected.latest_ledger = self.client.rpc().latest_ledger().await?.sequence;
        let authorized = verify_sep45_submission(raw, &expected)?;
        simulate_sep45_challenge(&authorized, self.client.rpc()).await?;

        // Atomically consume the issued challenge before granting a token.
        let mut pending = self.smart.lock().unwrap();
        if pending.take_if(|(known, _)| known == &key).is_none() {
            return Ok(replay());
        }
        self.token(&authorized.verified().account.to_string())
    }
}
