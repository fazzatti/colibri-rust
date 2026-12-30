// This source ships next to wasm-bindgen's ES module in target/env-web.
// @ts-types="./stellar_colibri_env.d.ts"
import initialize, { initSync, WebEnv } from "./stellar_colibri_env.js"
export { initialize, initSync, WebEnv }

/** Network settings supplied to the Rust constructor. Amounts are stroops. */
export interface EnvConfig {
  /** Copy costs and limits while keeping the standalone passphrase. */
  preset?: "quickstart" | "testnet" | "mainnet"
  /** Limits apply at close and do not resize the pending queue. */
  surge?: {
    classicOperations?: number
    dexOperations?: number
    sorobanTransactions?: number
  }
  passphrase: string
  timestamp: number
  sequence: number
  closeSeconds: number
  baseFee: number
  baseReserve: number
  funding: number
  capacity: number
  history: number
  mode: "auto" | "manual"
  seed: number[]
}

/** Rates per operation, 10,000 instructions, entry or KiB. */
export interface FeeSchedule {
  base: number
  instructions: number
  readEntry: number
  writeEntry: number
  readKib: number
  writeKib: number
  historyKib: number
  eventsKib: number
  bandwidthKib: number
}

/** Base64 XDR is left intact for use with any Stellar SDK. */
export interface Receipt {
  status: "SUCCESS" | "FAILED"
  txHash: string
  innerTxHash?: string
  ledger: number
  createdAt: string
  applicationOrder: number
  feeBump: boolean
  envelopeXdr: string
  resultXdr: string
  resultMetaXdr: string
  diagnosticEventsXdr: string[]
  events: { contractEventsXdr?: string[][]; transactionEventsXdr: string[] }
}

export interface Admission {
  status: "PENDING" | "DUPLICATE" | "TRY_AGAIN_LATER" | "ERROR"
  hash: string
  latestLedger: number
  latestLedgerCloseTime: string
  errorResultXdr?: string
}

export interface Simulation {
  latestLedger: number
  error?: string
  transactionData?: string
  minResourceFee?: string
  cost?: { cpuInsns: string; memBytes: string }
  results?: { xdr: string; auth: string[] }[]
  stateChanges?: {
    type: string
    key: string
    before: string | null
    after: string | null
  }[]
  events?: string[]
}

/** A JSON-RPC error response. The numeric code is retained for assertions. */
export class RpcError extends Error {
  readonly code: number
  constructor(code: number, message: string) {
    super(message)
    this.code = code
  }
}

function bounded(value: bigint, maximum: bigint) {
  if (value < 0n || value > maximum) {
    throw new RangeError("Outside the ledger integer range")
  }
  return value
}

function parameters(values: object): string {
  return JSON.stringify(values, (_, v) => {
    if (typeof v === "number" && !Number.isSafeInteger(v)) {
      throw new RangeError("Expected a safe integer")
    }
    return v
  })
}

/** Initialize the Wasm module once, then create an isolated environment per test. */
export class StellarEnv {
  readonly raw: WebEnv
  private constructor(raw: WebEnv) {
    this.raw = raw
  }

  /** Omit the timestamp for current Unix time. Set it explicitly for deterministic tests. */
  static create(config: Partial<EnvConfig> = {}): StellarEnv {
    const options = { timestamp: Math.floor(Date.now() / 1000), ...config }
    return new StellarEnv(new WebEnv(parameters(options)))
  }

  /** Load the exact versioned JSON emitted by Rust or TypeScript. */
  static restore(snapshot: string): StellarEnv {
    return new StellarEnv(WebEnv.restore(snapshot))
  }

  get config(): EnvConfig {
    return JSON.parse(this.raw.config())
  }
  get header(): string {
    return this.raw.header()
  }
  get fees(): FeeSchedule {
    return JSON.parse(this.raw.fees())
  }
  get pending(): string[] {
    return JSON.parse(this.raw.pending())
  }

  setFees(patch: Partial<FeeSchedule>): void {
    this.raw.set_fees(parameters({ ...this.fees, ...patch }))
  }
  /** Parameters for getLedgerEntries. Does not access a network. */
  static settingsRequest(): { keys: string[] } {
    return JSON.parse(WebEnv.settings_request())
  }
  /** Atomically load the complete base64 RPC result, preserving the local signing domain. */
  loadSettings(response: { entries: { key: string; xdr: string }[] }): void {
    this.raw.load_settings(parameters(response))
  }
  /** Apply a base64 ConfigSettingEntry, including limits and rent denominators. */
  configure(setting: string): void {
    this.raw.configure(setting)
  }
  manual(enabled = true): void {
    this.raw.manual(enabled)
  }
  fund(account: string): bigint {
    return this.raw.fund(account)
  }
  balance(account: string): bigint | undefined {
    return this.raw.balance(account)
  }
  createAccount(account: string, stroops: bigint): void {
    this.raw.create_account(account, bounded(stroops, (1n << 63n) - 1n))
  }
  entry(key: string): string | undefined {
    return this.raw.entry(key)
  }
  /** Inspect expired persistent data or code without restoring it. */
  archivedEntry(key: string): string | undefined {
    return this.raw.archived_entry(key)
  }
  /** Seed an archived entry, specifying its last live ledger sequence. */
  putArchivedEntry(entry: string, liveUntil: number): void {
    bounded(BigInt(liveUntil), 0xffffffffn)
    this.raw.put_archived_entry(entry, liveUntil)
  }
  putEntry(entry: string, liveUntil?: number): void {
    if (liveUntil !== undefined) bounded(BigInt(liveUntil), 0xffffffffn)
    this.raw.put_entry(entry, liveUntil)
  }
  /** Install matching contract and TTL ledger entries as base64 XDR for exact replay. */
  putEntryWithTtl(entry: string, ttl: string): void {
    this.raw.put_entry_with_ttl(entry, ttl)
  }
  /** Move only the virtual clock. TTLs are measured in ledgers. */
  advanceTime(seconds: bigint): bigint {
    return this.raw.advance_time(bounded(seconds, (1n << 64n) - 1n))
  }
  advanceLedgers(count: number): number {
    bounded(BigInt(count), 0xffffffffn)
    return this.raw.advance_ledgers(count)
  }
  closeLedger(): Receipt[] {
    return JSON.parse(this.raw.close_ledger())
  }
  fork(): StellarEnv {
    return new StellarEnv(this.raw.fork())
  }
  snapshot(): string {
    return this.raw.snapshot()
  }

  /** Call a Stellar JSON-RPC method in process. Transport faults are thrown by Wasm. */
  rpc<T = unknown>(method: string, params: object = {}): T {
    const json = this.raw.request(
      JSON.stringify({ jsonrpc: "2.0", id: 1, method, params }),
    )
    const { result, error } = JSON.parse(json)
    if (error) throw new RpcError(error.code, error.message)
    return result as T
  }

  simulate(
    transaction: string,
    options: {
      authMode?: "record" | "record_allow_nonroot" | "enforce"
      useUpgradedAuth?: boolean
      resourceConfig?: { instructionLeeway: number }
    } = {},
  ): Simulation {
    return this.rpc("simulateTransaction", {
      useUpgradedAuth: true,
      ...options,
      transaction,
    })
  }
  submit(transaction: string): Admission {
    return this.rpc("sendTransaction", { transaction })
  }
  execute(transaction: string): Receipt {
    return JSON.parse(this.raw.execute(transaction))
  }
  /** Actual host counters in Core units. Unknown or pending hashes return undefined. */
  hostMetrics(hash: string): Record<string, number> | undefined {
    const metrics = this.raw.host_metrics(hash)
    return metrics === undefined ? undefined : JSON.parse(metrics)
  }
  receipt(hash: string): Receipt | undefined {
    const result = this.rpc<Receipt | { status: "NOT_FOUND" }>(
      "getTransaction",
      { hash },
    )
    return result.status === "NOT_FOUND" ? undefined : result
  }
  /** Drop the next request before dispatch or lose its response after execution. */
  failNext(after = false): void {
    this.raw.fail_next(after)
  }

  /** Fetch-compatible handler for a test server. Bind only to a loopback address. */
  async handle(req: Request): Promise<Response> {
    const bytes = new Uint8Array(await req.arrayBuffer())
    if (bytes.length > 16 << 20) {
      return new Response(null, { status: 413 })
    }
    const { status, body } = JSON.parse(
      this.raw.http(req.method, req.url, bytes),
    )
    return Response.json(body, { status })
  }
  /** Release the Rust handle. Can also be called by a TypeScript using declaration. */
  free(): void {
    this.raw.free()
  }
  [Symbol.dispose](): void {
    this.free()
  }
}
