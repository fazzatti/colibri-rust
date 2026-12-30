// Run from the repository root after make env-wasm. No service or public network.
import assert from "node:assert/strict"
import { Buffer } from "node:buffer"
import {
  Account,
  Asset,
  Keypair,
  Operation,
  TransactionBuilder,
  xdr,
} from "npm:@stellar/stellar-sdk@17.5.0"
import { initSync, StellarEnv } from "../../target/env-web/mod.ts"

initSync({
  module: await Deno.readFile("target/env-web/stellar_colibri_env_bg.wasm"),
})
using env = StellarEnv.create({ mode: "manual", timestamp: 1_700_000_000 })
// Public test seeds. Only use these keys in isolated environments.
const sender = Keypair.fromRawEd25519Seed(Buffer.alloc(32, 1))
const payee = Keypair.fromRawEd25519Seed(Buffer.alloc(32, 2)).publicKey()
env.fund(sender.publicKey())
const before = env.fund(payee)

// Read the real XDR sequence number instead of guessing it from the ledger.
const key = xdr.LedgerKey.account(
  new xdr.LedgerKeyAccount({ accountId: sender.xdrAccountId() }),
)
const entry = env.entry(key.toXDR("base64"))
assert.ok(entry)
const data = xdr.LedgerEntry.fromXDR(entry, "base64").data
assert.equal(data.type, "account")
const transaction = new TransactionBuilder(
  new Account(sender.publicKey(), data.account.seqNum.toString()),
  { fee: String(env.fees.base), networkPassphrase: env.config.passphrase },
).addOperation(Operation.payment({
  asset: Asset.native(),
  destination: payee,
  amount: "1",
})).setTimeout(0).build()
transaction.sign(sender)
const ack = env.submit(transaction.toXDR())
assert.equal(ack.status, "PENDING")
assert.equal(env.receipt(ack.hash), undefined)

using branch = StellarEnv.restore(env.snapshot())
branch.advanceTime(600n)
branch.closeLedger()
assert.equal(branch.receipt(ack.hash)?.status, "SUCCESS")
assert.equal(branch.balance(payee), before + 10_000_000n)
assert.equal(env.balance(payee), before)
assert.equal(env.pending.length, 1)
console.log("Branch committed one XLM. The original payment is still queued.")
