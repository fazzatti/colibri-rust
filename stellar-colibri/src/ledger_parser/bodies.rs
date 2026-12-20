use super::*;
use crate::asset::{canonical, parse_change_trust_asset};
/// Decode a native envelope at an untrusted byte boundary.
pub fn decode_envelope(bytes: &[u8]) -> Result<TransactionEnvelope> {
    if let Some(raw) = bytes.first_chunk::<4>() {
        let version = i32::from_be_bytes(*raw);
        if !matches!(version, 0 | 2 | 5) {
            return Err(LDP_009.data(json!({"version":version})));
        }
    }
    wire::decode(bytes).map_err(|e| LDP_013.caused_by(e))
}
/// Decode an operation independently of its parent transaction.
pub fn decode_operation(bytes: &[u8], index: usize) -> Result<xdr::Operation> {
    wire::decode(bytes).map_err(|e| LDP_010.data(json!({"index":index})).with_cause(e))
}
/// Obtain the protocol operation type for a native operation.
pub fn operation_type(discriminant: i32) -> Result<OperationType> {
    OperationType::try_from(discriminant)
        .map_err(|e| LDP_007.data(json!({"type":discriminant})).with_cause(e))
}
fn price(p: &Price) -> Value {
    json!({"n":p.n,"d":p.d})
}
fn signer_key(key: &SignerKey) -> Result<String> {
    match key {
        SignerKey::Ed25519(v) | SignerKey::HashX(v) | SignerKey::PreAuthTx(v) => {
            Ok(hex::encode(v.0))
        }
        SignerKey::Ed25519SignedPayload(v) => wire::encode(v).map(hex::encode),
    }
}
fn options(op: &SetOptionsOp) -> Result<Value> {
    let mut body = json!({"inflationDest":op.inflation_dest.as_ref().map(ToString::to_string),"clearFlags":op.clear_flags,"setFlags":op.set_flags,
 "masterWeight":op.master_weight,"lowThreshold":op.low_threshold,"medThreshold":op.med_threshold,"highThreshold":op.high_threshold,
 "homeDomain":op.home_domain.as_ref().map(|v|String::from_utf8_lossy(v.0.as_slice()))});
    body.as_object_mut()
        .expect("set options object")
        .retain(|_, v| !v.is_null());
    if let Some(signer) = &op.signer {
        return signer_key(&signer.key).map(|key| {
            body["signer"] = json!({"key":key,"weight":signer.weight});
            body
        });
    }
    Ok(body)
}
fn claim_id(ClaimableBalanceId::ClaimableBalanceIdTypeV0(hash): &ClaimableBalanceId) -> String {
    hex::encode(hash.0)
}
fn balance_creation(op: &CreateClaimableBalanceOp, amount: fn(i64) -> String) -> Value {
    let claimants=op.claimants.iter().map(|Claimant::ClaimantTypeV0(c)|json!({"destination":c.destination.to_string(),"predicate":c.predicate})).collect::<Vec<_>>();
    json!({"asset":canonical(&op.asset),"amount":amount(op.amount),"claimants":claimants})
}
fn sponsorship(op: &RevokeSponsorshipOp) -> Value {
    match op {
        RevokeSponsorshipOp::LedgerEntry(key) => json!({"type":"ledgerEntry","ledgerKey":key}),
        RevokeSponsorshipOp::Signer(signer) => json!({"type":"signer","signer":signer}),
    }
}
fn path(assets: &[Asset]) -> Vec<String> {
    assets.iter().map(canonical).collect()
}
fn exchange(body: &OperationBody, amount: fn(i64) -> String) -> Option<Value> {
    use OperationBody::*;
    Some(match body {
        CreateAccount(v) => {
            json!({"destination":v.destination.to_string(),"startingBalance":amount(v.starting_balance)})
        }
        Payment(v) => {
            json!({"destination":v.destination.to_string(),"asset":canonical(&v.asset),"amount":amount(v.amount)})
        }
        PathPaymentStrictReceive(v) => {
            json!({"sendAsset":canonical(&v.send_asset),"sendMax":amount(v.send_max),"destination":v.destination.to_string(),"destAsset":canonical(&v.dest_asset),"destAmount":amount(v.dest_amount),"path":path(&v.path)})
        }
        PathPaymentStrictSend(v) => {
            json!({"sendAsset":canonical(&v.send_asset),"sendAmount":amount(v.send_amount),"destination":v.destination.to_string(),"destAsset":canonical(&v.dest_asset),"destMin":amount(v.dest_min),"path":path(&v.path)})
        }
        ManageSellOffer(v) => {
            json!({"selling":canonical(&v.selling),"buying":canonical(&v.buying),"amount":amount(v.amount),"price":price(&v.price),"offerId":v.offer_id.to_string()})
        }
        ManageBuyOffer(v) => {
            json!({"selling":canonical(&v.selling),"buying":canonical(&v.buying),"buyAmount":amount(v.buy_amount),"price":price(&v.price),"offerId":v.offer_id.to_string()})
        }
        CreatePassiveSellOffer(v) => {
            json!({"selling":canonical(&v.selling),"buying":canonical(&v.buying),"amount":amount(v.amount),"price":price(&v.price)})
        }
        LiquidityPoolDeposit(v) => {
            json!({"liquidityPoolId":hex::encode(v.liquidity_pool_id.0.0),"maxAmountA":amount(v.max_amount_a),"maxAmountB":amount(v.max_amount_b),"minPrice":price(&v.min_price),"maxPrice":price(&v.max_price)})
        }
        LiquidityPoolWithdraw(v) => {
            json!({"liquidityPoolId":hex::encode(v.liquidity_pool_id.0.0),"amount":amount(v.amount),"minAmountA":amount(v.min_amount_a),"minAmountB":amount(v.min_amount_b)})
        }
        _ => return None,
    })
}
fn accounts(body: &OperationBody, amount: fn(i64) -> String) -> Option<Value> {
    use OperationBody::*;
    Some(match body {
        AllowTrust(v) => {
            json!({"trustor":v.trustor.to_string(),"asset":match v.asset{AssetCode::CreditAlphanum4(_)=>"assetTypeCreditAlphanum4",AssetCode::CreditAlphanum12(_)=>"assetTypeCreditAlphanum12"},"authorize":v.authorize})
        }
        AccountMerge(v) => json!({"destination":v.to_string()}),
        ManageData(v) => {
            json!({"dataName":String::from_utf8_lossy(v.data_name.0.as_slice()),"dataValue":v.data_value.as_ref().map(|data|hex::encode(data.0.as_slice()))})
        }
        BumpSequence(v) => json!({"bumpTo":v.bump_to.0.to_string()}),
        CreateClaimableBalance(v) => balance_creation(v, amount),
        ClaimClaimableBalance(v) => json!({"balanceId":claim_id(&v.balance_id)}),
        BeginSponsoringFutureReserves(v) => json!({"sponsoredId":v.sponsored_id.to_string()}),
        RevokeSponsorship(v) => sponsorship(v),
        Clawback(v) => {
            json!({"asset":canonical(&v.asset),"from":v.from.to_string(),"amount":amount(v.amount)})
        }
        ClawbackClaimableBalance(v) => json!({"balanceId":claim_id(&v.balance_id)}),
        SetTrustLineFlags(v) => {
            json!({"asset":canonical(&v.asset),"trustor":v.trustor.to_string(),"clearFlags":v.clear_flags,"setFlags":v.set_flags})
        }
        _ => return None,
    })
}
/// Monetary fields are strings so JSON never rounds an integer for a browser.
/// Protocol-specific nested fields retain their native Stellar XDR JSON shapes.
pub fn operation_body(body: &OperationBody) -> Result<Value> {
    project(body, |v| v.to_string())
}
pub(super) fn decimal_body(body: &OperationBody) -> Result<Value> {
    project(body, |v| {
        let units = v.unsigned_abs();
        format!(
            "{}{}.{:07}",
            if v < 0 { "-" } else { "" },
            units / 10_000_000,
            units % 10_000_000
        )
    })
}
fn project(body: &OperationBody, amount: fn(i64) -> String) -> Result<Value> {
    use OperationBody::*;
    match body {
        SetOptions(v) => options(v),
        ChangeTrust(v) => parse_change_trust_asset(&v.line)
            .map(|line| json!({"line":line,"limit":amount(v.limit)})),
        InvokeHostFunction(v) => Ok(json!({"hostFunction":v.host_function,"auth":v.auth})),
        ExtendFootprintTtl(v) => Ok(json!({"extendTo":v.extend_to})),
        // Inflation, EndSponsoringFutureReserves and RestoreFootprint have empty bodies.
        _ => Ok(exchange(body, amount)
            .or_else(|| accounts(body, amount))
            .unwrap_or_else(|| json!({}))),
    }
}
