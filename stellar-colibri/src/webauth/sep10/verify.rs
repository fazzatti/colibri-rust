use super::*;

pub(super) fn decode(raw: &str) -> Result<TransactionEnvelope> {
    wire::from_base64(raw).map_err(|e| SEP10_CHAL_INVALID_XDR.caused_by(e))
}
fn name(data: &ManageDataOp) -> &[u8] {
    data.data_name.0.as_slice()
}
fn value(data: &ManageDataOp) -> Option<&[u8]> {
    data.data_value.as_ref().map(|d| d.0.as_slice())
}
pub(super) fn has_client_domain(tx: &TransactionEnvelope) -> bool {
    tx::operations(tx)
        .iter()
        .any(|op| matches!(&op.body,OperationBody::ManageData(d) if name(d)==b"client_domain"))
}
/// Check whether a decoded challenge includes an operation for the client domain.
pub fn has_sep10_client_domain_operation(raw: &str) -> Result<bool> {
    decode(raw).map(|tx| has_client_domain(&tx))
}

pub(super) fn time(bounds: &TimeBounds, now: u64) -> Result<()> {
    let min = bounds.min_time.0;
    let max = bounds.max_time.0;
    if max == 0 {
        return Err(SEP10_CHAL_TIMEBOUNDS_INFINITE.failure());
    }
    if now < min {
        return Err(SEP10_CHAL_NOT_YET_VALID.data(json!({"minTime":min,"now":now})));
    }
    if now > max {
        return Err(SEP10_CHAL_EXPIRED.data(json!({"maxTime":max,"now":now})));
    }
    Ok(())
}
fn envelope<'a>(
    tx: &'a TransactionEnvelope,
    input: &Sep10Verification,
) -> Result<(&'a TimeBounds, &'a Memo)> {
    let (seq, memo) = match tx {
        TransactionEnvelope::Tx(e) => (e.tx.seq_num.0, &e.tx.memo),
        TransactionEnvelope::TxV0(e) => (e.tx.seq_num.0, &e.tx.memo),
        TransactionEnvelope::TxFeeBump(_) => {
            return Err(SEP10_CHAL_INVALID_XDR.error("Expected a transaction, not a fee bump"));
        }
    };
    if seq != 0 {
        return Err(SEP10_CHAL_INVALID_SEQUENCE.data(json!({"actual":seq.to_string()})));
    }
    let source = tx::source(tx);
    if source != input.server.server_account.clone().into() {
        return Err(SEP10_CHAL_INVALID_SERVER_ACCOUNT.data(
            json!({"expected":input.server.server_account.to_string(),"actual":source.to_string()}),
        ));
    }
    let time_bounds = tx::time_bounds(tx).ok_or_else(|| SEP10_CHAL_TIMEBOUNDS_MISSING.failure())?;
    time(time_bounds, input.now)?;
    Ok((time_bounds, memo))
}
fn first(op: &Operation, input: &Sep10Verification) -> Result<()> {
    let (OperationBody::ManageData(data), Some(user)) = (&op.body, &op.source_account) else {
        return Err(SEP10_CHAL_INVALID_OPERATION.failure());
    };
    if user != &input.request.account {
        return Err(SEP10_CHAL_ACCOUNT_MISMATCH.data(
            json!({"expected":input.request.account.to_string(),"actual":user.to_string()}),
        ));
    }
    let expected = &input.server.home_domain;
    if name(data) != format!("{expected} auth").as_bytes() {
        let actual = String::from_utf8_lossy(name(data));
        return Err(SEP10_CHAL_INVALID_HOME_DOMAIN.data(
            json!({"expected":expected,"actual":actual.strip_suffix(" auth").unwrap_or(&actual)}),
        ));
    }
    let len = value(data).map_or(0, <[u8]>::len);
    if len != 64 {
        return Err(SEP10_CHAL_INVALID_NONCE.data(json!({"actualLength":len})));
    }
    Ok(())
}
fn validate_memo(memo: &Memo, requested: Option<u64>) -> Result<()> {
    match (memo,requested){
 (Memo::None,None)=>Ok(()),
 (Memo::Id(id),Some(expected)) if *id==expected=>Ok(()),
 _=>Err(SEP10_CHAL_MEMO_MISMATCH.data(json!({"expected":requested.map(|m|m.to_string()),"actualType":memo.discriminant().name()})))
 }
}

fn validate_domain(
    data: &ManageDataOp,
    source: &MuxedAccount,
    input: &Sep10Verification,
) -> Result<AccountId> {
    let domain = input
        .request
        .client_domain
        .as_ref()
        .ok_or_else(|| SEP10_CHAL_CLIENT_DOMAIN_UNEXPECTED.failure())?;
    if value(data) != Some(domain.as_bytes()) {
        return Err(SEP10_CHAL_CLIENT_DOMAIN_VALUE_MISMATCH.data(json!({"expected":domain})));
    }
    input
        .client_domain_account
        .clone()
        .filter(|account| *source == account.clone().into())
        .ok_or_else(|| SEP10_CHAL_CLIENT_DOMAIN_SIGNING_KEY.failure())
}
fn extensions(ops: &[Operation], input: &Sep10Verification) -> Result<Option<AccountId>> {
    let server = input.server.server_account.clone().into();
    let mut web = false;
    let mut domain = None;
    for (index, op) in ops.iter().enumerate() {
        let source = op.source_account.as_ref().unwrap_or(&server);
        let OperationBody::ManageData(data) = &op.body else {
            return Err(SEP10_CHAL_INVALID_OPERATION.data(json!({"index":index+1})));
        };
        match name(data) {
            b"web_auth_domain" => {
                if web
                    || source != &server
                    || value(data) != Some(input.server.web_auth_domain.as_bytes())
                {
                    return Err(SEP10_CHAL_INVALID_WEB_AUTH_DOMAIN.failure());
                }
                web = true;
            }
            b"client_domain" => {
                if domain.is_some() {
                    return Err(SEP10_CHAL_CLIENT_DOMAIN_UNEXPECTED.failure());
                }
                domain = Some(validate_domain(data, source, input)?)
            }
            _ if source != &server => {
                return Err(SEP10_CHAL_INVALID_OPERATION.data(json!({"index":index+1})));
            }
            _ => {}
        }
    }
    if !web {
        return Err(SEP10_CHAL_INVALID_WEB_AUTH_DOMAIN.error("Missing web_auth_domain"));
    }
    Ok(domain)
}
fn signature(tx: &TransactionEnvelope, identity: &ServerIdentity) -> Result<()> {
    let valid = signer::transaction_hash(tx, &identity.network_passphrase).is_ok_and(|digest| {
        signer::signatures(tx).iter().any(|sig| {
            signer::verify_signature(&identity.server_account, &digest, &sig.signature.0)
        })
    });
    if !valid {
        return Err(SEP10_CHAL_INVALID_SERVER_SIGNATURE.failure());
    }
    Ok(())
}

pub(super) fn validate(
    raw: &str,
    tx: TransactionEnvelope,
    input: &Sep10Verification,
) -> Result<Sep10Challenge> {
    let (bounds, memo) = envelope(&tx, input)?;
    let (lead, later) = tx::operations(&tx)
        .split_first()
        .ok_or_else(|| SEP10_CHAL_NO_OPERATIONS.failure())?;
    first(lead, input)?;
    validate_memo(memo, input.request.memo)?;
    let key = extensions(later, input)?;
    signature(&tx, &input.server)?;
    let verified = VerifiedSep10Challenge {
        server: input.server.clone(),
        account: input.request.account.clone(),
        memo: input.request.memo,
        client_domain: key.as_ref().and(input.request.client_domain.clone()),
        client_domain_account: key,
        time_bounds: bounds.clone(),
    };
    Ok(Sep10Challenge {
        verified: Arc::new(verified),
        transaction: Arc::new(tx),
        xdr: raw.into(),
    })
}
/// Verify a challenge without making any network calls.
pub fn verify_sep10_challenge(raw: &str, input: &Sep10Verification) -> Result<Sep10Challenge> {
    input.request.validate()?;
    validate(raw, decode(raw)?, input)
}
