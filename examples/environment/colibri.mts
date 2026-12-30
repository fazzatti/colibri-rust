// Run from a Node project with Colibri Core, the Stellar JS SDK and the Wasm
// package installed. See the project setup in this directory's README.
import assert from "node:assert/strict"
import { LocalSigner } from "@colibri/core"
import { NetworkConfig } from "@colibri/core/network"
import { createClassicTransactionPipeline } from "@colibri/core/classic-transaction"
import { Asset, Operation } from "@stellar/stellar-sdk"
import { startStellarEnv } from "stellar-colibri-env/server"

const local = await startStellarEnv({
  preset: "mainnet",
  createNetwork: NetworkConfig.CustomNet,
})
try {
  const sender = LocalSigner.generateRandom()
  const recipient = LocalSigner.generateRandom().publicKey()
  local.env.fund(sender.publicKey())
  const before = local.env.fund(recipient)
  const pipeline = createClassicTransactionPipeline({
    networkConfig: local.networkConfig,
  })
  const result = await pipeline.run({
    operations: [Operation.payment({
      destination: recipient,
      asset: Asset.native(),
      amount: "1",
    })],
    config: {
      source: sender.publicKey(),
      signers: [sender],
      fee: "100",
      timeout: 30,
    },
  })
  assert.equal(local.env.balance(recipient), before + 10_000_000n)
  assert.equal(local.env.receipt(result.hash)?.status, "SUCCESS")
  console.log("Payment confirmed in local ledger", result.ledger)
} finally {
  await local.close()
}
