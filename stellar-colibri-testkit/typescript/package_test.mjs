// Use the transpiled public API with Node's ES module loader.
import assert from "node:assert/strict"
import { readFileSync } from "node:fs"
import { homedir } from "node:os"
import { join, sep } from "node:path"
import { initSync, StellarEnv } from "../../target/env-web/mod.js"

const module = readFileSync("target/env-web/stellar_colibri_env_bg.wasm")
const cargo = process.env.CARGO_HOME || join(homedir(), ".cargo")
for (const path of [process.cwd(), cargo]) {
  if (!["/colibri", "/cargo"].includes(path)) {
    assert.equal(module.includes(path + sep), false, "local path in Wasm")
  }
}
initSync({ module })

// Use the same independently captured quotes as the native profile tests.
const quotes = JSON.parse(readFileSync(
  "stellar-colibri-testkit/tests/fixtures/public-upload.json",
  "utf8",
))
for (const sample of quotes.samples) {
  const network = StellarEnv.create({
    preset: sample.name,
    passphrase: sample.passphrase,
    sequence: sample.latestLedger,
  })
  try {
    // Strip LedgerEntryData's 4-byte discriminant for configure().
    network.configure(Buffer.from(sample.stateSizeWindow, "base64").subarray(4).toString("base64"))
    const actual = network.simulate(quotes.transaction)
    for (const field of ["transactionData", "minResourceFee", "stateChanges"]) {
      assert.deepEqual(actual[field], sample[field], sample.name + " " + field)
    }
    assert.equal(actual.results[0].xdr, sample.returnValue)
  } finally {
    network.free()
  }
}
const fixture = readFileSync(
  "stellar-colibri-testkit/tests/fixtures/portable-v1.json",
  "utf8",
).trim()
const env = StellarEnv.restore(fixture)
try {
  assert.equal(env.snapshot(), fixture)
  assert.equal(env.pending.length, 1)
  const branch = env.fork()
  try {
    const [receipt] = branch.closeLedger()
    assert.equal(receipt.status, "SUCCESS")
    assert.equal(receipt.ledger, 2)
    assert.equal(branch.receipt(receipt.txHash).resultXdr, receipt.resultXdr)
    assert.equal(env.receipt(receipt.txHash), undefined)
    assert.equal(env.snapshot(), fixture)
  } finally {
    branch.free()
  }
} finally {
  env.free()
}

import { startStellarEnv } from "../../target/env-web/server.js"

const service = await startStellarEnv()
const { env: ledger, networkConfig } = service
const rpc = async (url, method) => {
  const r = await fetch(url, {
    method: "POST",
    body: JSON.stringify({ jsonrpc: "2.0", id: 1, method }),
  })
  return (await r.json()).result
}
try {
  assert.equal(ledger.config.preset, "quickstart")
  assert.equal(networkConfig.allowHttp, true)
  assert.match(networkConfig.rpcUrl, /^http:\/\/127\.0\.0\.1:\d+\/rpc$/)
  assert.equal("horizonUrl" in networkConfig, false)
  const network = await rpc(networkConfig.rpcUrl, "getNetwork")
  assert.equal(network.passphrase, networkConfig.networkPassphrase)
  assert.equal(network.friendbotUrl, networkConfig.friendbotUrl)
  const port = Number(new URL(networkConfig.rpcUrl).port)
  await assert.rejects(startStellarEnv({ port }), { code: "EADDRINUSE" })
  await assert.rejects(startStellarEnv({ port: 65536 }), RangeError)
  await assert.rejects(startStellarEnv({ snapshot: fixture, mode: "manual" }), TypeError)
  await assert.rejects(startStellarEnv({ createNetwork() { throw Error("bad network") } }), /bad network/)
  ledger.advanceLedgers(4)
  const second = await startStellarEnv({
    snapshot: ledger.snapshot(),
    createNetwork: (config) => ({ ...config, custom: true }),
  })
  try {
    const another = second.networkConfig
    assert.equal(another.custom, true)
    assert.notEqual(another.rpcUrl, networkConfig.rpcUrl)
    assert.equal((await rpc(another.rpcUrl, "getLatestLedger")).sequence, 5)
    second.env.advanceLedgers(2)
    assert.equal((await rpc(networkConfig.rpcUrl, "getLatestLedger")).sequence, 5)
  } finally {
    await second[Symbol.asyncDispose]()
  }
} finally {
  await Promise.all([service.close(), service.close()])
}
await assert.rejects(rpc(networkConfig.rpcUrl, "getNetwork"))
