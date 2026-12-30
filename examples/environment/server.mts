// Run with Node.js from the repository root after make env-package.
import { startStellarEnv } from "../../target/env-web/server.js"

const server = await startStellarEnv({ preset: "testnet", mode: "manual" })
try {
  const { env, networkConfig } = server
  // The application only receives an ordinary URL.
  async function currentLedger(rpcUrl: string): Promise<number> {
    const response = await fetch(rpcUrl, {
      method: "POST",
      headers: { "content-type": "application/json" },
      body: JSON.stringify({ jsonrpc: "2.0", id: 1, method: "getLatestLedger", params: {} }),
    })
    const body = await response.json()
    if (!response.ok || body.error) throw new Error("Unable to read the ledger")
    return body.result.sequence
  }

  const first = await currentLedger(networkConfig.rpcUrl)
  const saved = env.snapshot()
  env.advanceLedgers(3)
  const observed = await currentLedger(networkConfig.rpcUrl)
  if (observed !== first + 3) throw new Error("Client and test ledger diverged")

  const replay = await startStellarEnv({ snapshot: saved })
  try {
    const original = await currentLedger(replay.networkConfig.rpcUrl)
    if (original !== first) throw new Error("Snapshot changed")
    console.log("The backend saw ledger", observed, "and the replay started at ledger", original)
  } finally {
    await replay.close()
  }
} finally {
  await server.close()
}
