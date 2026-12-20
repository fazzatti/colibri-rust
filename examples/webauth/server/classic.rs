//! Optional local SEP-10 fixture for the unfunded wallet lesson.
use super::*;
use base64::engine::general_purpose::STANDARD;
use rand::RngCore;
use stellar_colibri::{
    signer,
    webauth::{Sep10Request, verify_sep10_challenge},
    wire,
    xdr::*,
};

fn data(source: AccountId, key: &str, value: &str) -> ServerResult<Operation> {
    Ok(Operation {
        source_account: Some(source.into()),
        body: OperationBody::ManageData(ManageDataOp {
            data_name: String64(key.try_into()?),
            data_value: Some(DataValue(value.as_bytes().try_into()?)),
        }),
    })
}

impl State {
    pub(super) fn issue_classic(&self, account: &str) -> ServerResult<Output> {
        // A sequence of zero keeps this short-lived challenge out of the ledger.
        let user = account.parse::<AccountId>()?;
        let home = &self.identity.home_domain;
        let mut nonce = [0; 48];
        rand::rngs::OsRng.fill_bytes(&mut nonce);
        let operations = vec![
            data(
                user.clone(),
                &format!("{home} auth"),
                &STANDARD.encode(nonce),
            )?,
            data(self.server.public_key(), "web_auth_domain", home)?,
        ];
        let now = unix_seconds();
        let tx = Transaction {
            source_account: self.server.public_key().into(),
            fee: 200,
            seq_num: SequenceNumber(0),
            cond: Preconditions::Time(TimeBounds {
                min_time: TimePoint(now - 1),
                max_time: TimePoint(now + 300),
            }),
            operations: operations.try_into()?,
            ..Default::default()
        };
        let envelope = TransactionEnvelope::Tx(TransactionV1Envelope {
            tx,
            signatures: Default::default(),
        });

        // Remember the signed envelope's transaction hash and expected wallet.
        let pass = self.client.passphrase();
        let digest = signer::transaction_hash(&envelope, pass)?;
        let signed = self.server.sign_transaction_xdr(&envelope, pass)?;
        let expected = Sep10Verification {
            server: self.identity.clone(),
            request: Sep10Request::new(user),
            client_domain_account: None,
            now,
        };
        *self.classic.lock().unwrap() = Some((digest, expected));
        Ok(json_response(
            200,
            json!({"transaction":signed,"network_passphrase":pass}),
        ))
    }

    pub(super) fn check_classic(&self, raw: &str) -> ServerResult<Output> {
        // Require the original challenge, server signature and the wallet's signature.
        let envelope: TransactionEnvelope = wire::from_base64(raw)?;
        let digest = signer::transaction_hash(&envelope, self.client.passphrase())?;
        let mut pending = self.classic.lock().unwrap();
        let Some((original, expected)) = pending.as_mut() else {
            return Ok(replay());
        };
        if *original != digest {
            return Ok(replay());
        }
        expected.now = unix_seconds();
        let challenge = verify_sep10_challenge(raw, expected)?;
        let account = challenge.account().to_string();
        let key = account.parse::<AccountId>()?;
        if !signer::signatures(&envelope)
            .iter()
            .any(|sig| signer::verify_signature(&key, &digest, &sig.signature.0))
        {
            return Err("Missing wallet signature".into());
        }
        *pending = None;
        self.token(&account)
    }
}
