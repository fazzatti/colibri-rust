use super::*;
struct Currency {
    c: Client,
    issuer: LocalSigner,
    token: StellarAssetContract,
}
impl Currency {
    async fn new() -> SetupResult<Self> {
        let c = client();
        let issuer = funded(&c).await?;
        set_flags(
            &c,
            &issuer,
            AccountFlags::RevocableFlag as u32 | AccountFlags::ClawbackEnabledFlag as u32,
        )
        .await?;
        let token = issued(&c, &issuer).to_contract()?;
        token.deploy(signed(&issuer)).await?;
        Ok(Self { c, issuer, token })
    }
    async fn holder(&self) -> SetupResult<LocalSigner> {
        let user = funded(&self.c).await?;
        self.c
            .asset(self.token.asset().clone())
            .change_trust(Amount::MAX, signed(&user))
            .await?;
        Ok(user)
    }
    async fn credited(&self) -> SetupResult<LocalSigner> {
        let user = self.holder().await?;
        self.token
            .mint(&user.address(), 1000, signed(&self.issuer))
            .await?;
        Ok(user)
    }
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn from_asset() -> TestResult {
    let c = client();
    let issuer = funded(&c).await?;
    let asset = issued(&c, &issuer);
    let token = StellarAssetContract::from_asset(c, asset.asset().clone())?;
    assert_eq!(token.code(), "CLB");
    assert_eq!(token.issuer(), Some(&issuer.public_key()));
    assert_eq!(asset.to_contract()?.id(), token.id());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn native_xlm() -> TestResult {
    let c = client();
    let token = native(&c).await?;
    assert!(token.is_native_xlm());
    assert_eq!(token.code(), "XLM");
    assert_eq!(token.issuer(), None);
    assert_eq!(token.name().await?, "native");
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn deploy() -> TestResult {
    let c = client();
    let issuer = funded(&c).await?;
    let token = issued(&c, &issuer).to_contract()?;
    token.deploy(signed(&issuer)).await?;
    assert_eq!(token.admin().await?, issuer.address());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn deployment_is_idempotent() -> TestResult {
    let s = Currency::new().await?;
    s.token.deploy(signed(&s.issuer)).await?;
    assert_eq!(s.token.admin().await?, s.issuer.address());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn trust() -> TestResult {
    let s = Currency::new().await?;
    let user = funded(&s.c).await?;
    s.token
        .trust(&user.address(), jointly(&s.issuer, &user))
        .await?;
    assert_eq!(s.token.balance(&user.address()).await?, 0);
    assert!(s.token.authorized(&user.address()).await?);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn resolve_sac_from_instance() -> TestResult {
    let s = Currency::new().await?;
    let token = StellarAssetContract::from_contract_id(s.c, s.token.id()).await?;
    assert_eq!(token.id(), s.token.id());
    assert_eq!(token.code(), "CLB");
    assert_eq!(token.issuer(), Some(&s.issuer.public_key()));
    assert!(!token.is_native_xlm());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn descriptors() -> TestResult {
    let s = Currency::new().await?;
    assert_eq!(
        s.token.name().await?,
        format!("CLB:{}", s.issuer.public_key())
    );
    assert_eq!(s.token.symbol().await?, "CLB");
    assert_eq!(s.token.decimals().await?, 7);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn footprint_and_instance() -> TestResult {
    let s = Currency::new().await?;
    let entry = s.token.instance().await?;
    assert_eq!(entry.key, LedgerKey::ContractData(s.token.footprint()));
    assert_eq!(
        entry.instance()?.executable,
        ContractExecutable::StellarAsset
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn admin_changes_independently_of_issuer() -> TestResult {
    let s = Currency::new().await?;
    let admin = funded(&s.c).await?;
    assert_eq!(s.token.admin().await?, s.issuer.address());
    s.token
        .set_admin(&admin.address(), signed(&s.issuer))
        .await?;
    assert_eq!(s.token.admin().await?, admin.address());
    let secondary = StellarAssetContract::from_contract_id(s.c.clone(), s.token.id()).await?;
    assert_eq!(secondary.issuer(), Some(&s.issuer.public_key()));
    s.token
        .set_admin(&s.issuer.address(), signed(&admin))
        .await?;
    assert_eq!(s.token.admin().await?, s.issuer.address());
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn mint_and_burn() -> TestResult {
    let s = Currency::new().await?;
    let holder = s.holder().await?;
    s.token
        .mint(&holder.address(), 2000, signed(&s.issuer))
        .await?;
    assert_eq!(s.token.balance(&holder.address()).await?, 2000);
    s.token.burn(&holder.address(), 75, signed(&holder)).await?;
    assert_eq!(s.token.balance(&holder.address()).await?, 1925);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn authorization() -> TestResult {
    let s = Currency::new().await?;
    let holder = s.holder().await?;
    s.token
        .set_authorized(&holder.address(), false, signed(&s.issuer))
        .await?;
    assert!(!s.token.authorized(&holder.address()).await?);
    s.token
        .set_authorized(&holder.address(), true, signed(&s.issuer))
        .await?;
    assert!(s.token.authorized(&holder.address()).await?);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn clawback() -> TestResult {
    let s = Currency::new().await?;
    let holder = s.credited().await?;
    s.token
        .clawback(&holder.address(), 150, signed(&s.issuer))
        .await?;
    assert_eq!(s.token.balance(&holder.address()).await?, 850);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn transfer() -> TestResult {
    let s = Currency::new().await?;
    let sender = s.credited().await?;
    let recipient = s.holder().await?;
    s.token
        .transfer(&sender.address(), &recipient.address(), 45, signed(&sender))
        .await?;
    assert_eq!(s.token.balance(&sender.address()).await?, 955);
    assert_eq!(s.token.balance(&recipient.address()).await?, 45);
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn allowance() -> TestResult {
    let s = Currency::new().await?;
    let owner = s.credited().await?;
    let spender = s.holder().await?;
    assert_eq!(
        s.token
            .allowance(&owner.address(), &spender.address())
            .await?,
        0
    );
    let ledger = s.c.rpc().latest_ledger().await?.sequence + 100;
    s.token
        .approve(
            &owner.address(),
            &spender.address(),
            400,
            ledger,
            signed(&owner),
        )
        .await?;
    assert_eq!(
        s.token
            .allowance(&owner.address(), &spender.address())
            .await?,
        400
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn transfer_from() -> TestResult {
    let s = Currency::new().await?;
    let owner = s.credited().await?;
    let spender = s.holder().await?;
    let recipient = s.holder().await?;
    let ledger = s.c.rpc().latest_ledger().await?.sequence + 100;
    s.token
        .approve(
            &owner.address(),
            &spender.address(),
            400,
            ledger,
            signed(&owner),
        )
        .await?;
    s.token
        .transfer_from(
            &spender.address(),
            &owner.address(),
            &recipient.address(),
            250,
            signed(&spender),
        )
        .await?;
    assert_eq!(s.token.balance(&recipient.address()).await?, 250);
    assert_eq!(s.token.balance(&owner.address()).await?, 750);
    assert_eq!(
        s.token
            .allowance(&owner.address(), &spender.address())
            .await?,
        150
    );
    Ok(())
}
#[ignore = "requires the local test-network harness"]
#[tokio::test]
async fn burn_from() -> TestResult {
    let s = Currency::new().await?;
    let owner = s.credited().await?;
    let spender = s.holder().await?;
    let ledger = s.c.rpc().latest_ledger().await?.sequence + 100;
    s.token
        .approve(
            &owner.address(),
            &spender.address(),
            400,
            ledger,
            signed(&owner),
        )
        .await?;
    s.token
        .burn_from(&spender.address(), &owner.address(), 300, signed(&spender))
        .await?;
    assert_eq!(s.token.balance(&owner.address()).await?, 700);
    assert_eq!(
        s.token
            .allowance(&owner.address(), &spender.address())
            .await?,
        100
    );
    Ok(())
}
