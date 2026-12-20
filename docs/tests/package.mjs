import { createHash } from 'node:crypto'
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs'
import { resolve } from 'node:path'
import { pathToFileURL } from 'node:url'

export function stage(root) {
  const json = file => JSON.parse(readFileSync(resolve(root, file), 'utf8').replace(/^\uFEFF/, ''))
  const { version } = json('package.json')
  if (!/^\d+\.\d+\.\d+$/.test(version) || version !== json('src-tauri/tauri.conf.json').version)
    throw Error('Expected matching X.Y.Z versions')
  const dir = resolve(root, 'src-tauri/target/release/bundle/nsis')
  const files = readdirSync(dir).filter(name => name.endsWith('_' + version + '_x64-setup.exe'))
  if (files.length !== 1) throw Error('Expected exactly one matching x64 installer')
  const bytes = readFileSync(resolve(dir, files[0]))
  if (bytes.length < 64 || bytes.readUInt16LE(0) !== 0x5a4d) throw Error('Invalid executable header')
  const name = 'Open-GPT-Companion-v' + version + '-x64-setup.exe'
  const out = resolve(root, 'release-assets')
  mkdirSync(out)
  writeFileSync(resolve(out, name), bytes)
  const hash = createHash('sha256').update(bytes).digest('hex')
  writeFileSync(resolve(out, 'SHA256SUMS.txt'), hash + '  ' + name + '\n')
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) stage(process.cwd())
