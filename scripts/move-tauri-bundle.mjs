import { mkdir, rename, rm, stat } from 'node:fs/promises'
import { dirname, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const bundlePath = resolve(projectRoot, 'src-tauri/target/release/bundle')
const releaseBundlePath = resolve(projectRoot, 'release/bundle')

const bundleStats = await stat(bundlePath)
if (!bundleStats.isDirectory()) {
  throw new Error(`Tauri bundle path is not a directory: ${bundlePath}`)
}

await mkdir(dirname(releaseBundlePath), { recursive: true })
await rm(releaseBundlePath, { recursive: true, force: true })
await rename(bundlePath, releaseBundlePath)

console.log(`Tauri bundle moved to ${releaseBundlePath}`)
