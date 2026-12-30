const assert = require("node:assert/strict")
const { WebEnv } = require("../../target/env-node/stellar_colibri_env.js")

const env = new WebEnv('{"timestamp":1700000000}')
try {
  const network = JSON.parse(
    env.request('{"jsonrpc":"2.0","id":1,"method":"getNetwork"}'),
  )
  assert.equal(network.result.protocolVersion, 30)
  assert.equal(env.advance_time(90n), 1700000090n)
  const copy = WebEnv.restore(env.snapshot())
  try {
    assert.equal(copy.advance_ledgers(2), 3)
    assert.equal(env.advance_ledgers(0), 1)
  } finally {
    copy.free()
  }
} finally {
  env.free()
}
