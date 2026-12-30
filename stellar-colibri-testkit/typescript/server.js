// @ts-self-types="./server.d.ts"
// The portable entry point never imports Node builtins.
import { Buffer } from "node:buffer"
import { once } from "node:events"
import { readFile } from "node:fs/promises"
import { createServer } from "node:http"
import { initSync, StellarEnv } from "./mod.js"

const MAX_BODY = 16 << 20
const HOST = "127.0.0.1"

async function handle(env, base, req, res) {
  const url = new URL(req.url, base)
  if (url.origin !== base || req.headers.host !== url.host) {
    res.writeHead(400).end()
    return
  }
  const chunks = []
  let size = 0
  for await (const chunk of req) {
    size += chunk.byteLength
    if (size > MAX_BODY) {
      res.writeHead(413, { connection: "close" }).end()
      return
    }
    chunks.push(chunk)
  }
  const response = await env.handle(new Request(url, {
    method: req.method,
    body: size ? Buffer.concat(chunks) : undefined,
  }))
  res.writeHead(response.status, { "content-type": "application/json" })
  res.end(Buffer.from(await response.arrayBuffer()))
}

/** Start a loopback-only RPC server backed by a new or restored Wasm ledger. */
export async function startStellarEnv(options = {}) {
  const { port = 0, snapshot, createNetwork, ...config } = options
  if (!Number.isInteger(port) || port < 0 || port > 65535) {
    throw new RangeError("port must be an integer between 0 and 65535")
  }
  if (snapshot !== undefined && Object.keys(config).length) {
    throw new TypeError("a snapshot already contains the ledger configuration")
  }
  const wasm = new URL("./stellar_colibri_env_bg.wasm", import.meta.url)
  initSync({ module: await readFile(wasm) })
  const env = snapshot === undefined
    ? StellarEnv.create({ preset: "quickstart", ...config })
    : StellarEnv.restore(snapshot)
  const server = createServer((req, res) => {
    handle(env, base, req, res).catch(() => res.writeHead(400).end())
  })
  let base
  let closing
  const close = () => closing ??= new Promise((resolve) => {
    if (server.listening) {
      server.close(resolve)
      server.closeAllConnections()
    } else {
      resolve()
    }
  }).finally(() => env.free())
  try {
    server.listen(port, HOST)
    await once(server, "listening")
    base = "http://" + HOST + ":" + server.address().port
    const details = {
      networkPassphrase: env.config.passphrase,
      rpcUrl: base + "/rpc",
      friendbotUrl: base + "/friendbot",
      allowHttp: true,
    }
    const networkConfig = createNetwork ? createNetwork(details) : details
    return { env, networkConfig, close, [Symbol.asyncDispose]: close }
  } catch (error) {
    await close()
    throw error
  }
}
