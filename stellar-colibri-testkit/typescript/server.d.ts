// @ts-types="./mod.d.ts"
import type { EnvConfig, StellarEnv } from "./mod.js"

/** Fields accepted by Colibri's NetworkConfig.CustomNet. */
export interface LocalNetwork {
  networkPassphrase: string
  rpcUrl: string
  friendbotUrl: string
  allowHttp: true
}

export type ServerOptions<T = LocalNetwork> = {
  /** The OS allocates a loopback port by default. */
  port?: number
  /** Supply NetworkConfig.CustomNet to return a Colibri configuration instance. */
  createNetwork?: (details: LocalNetwork) => T
} & (Partial<EnvConfig> & { snapshot?: never } | { snapshot: string })

export interface RunningStellarEnv<T = LocalNetwork> {
  /** Direct control over the same ledger served over HTTP. The server owns this handle. */
  readonly env: StellarEnv
  /** Local endpoints, or the value returned by createNetwork. */
  readonly networkConfig: T
  /** Shut down HTTP and free the ledger. Repeated calls are safe. */
  close(): Promise<void>
  [Symbol.asyncDispose](): Promise<void>
}

/**
 * Load the bundled Wasm and start a loopback server.
 * Defaults to Quickstart settings. A restored snapshot supplies its own configuration.
 * Rejects invalid options, invalid snapshots, read errors and bind failures.
 */
export function startStellarEnv<T = LocalNetwork>(
  options?: ServerOptions<T>,
): Promise<RunningStellarEnv<T>>
