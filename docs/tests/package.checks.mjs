import { test } from 'node:test'
import assert from 'node:assert/strict'
import { createHash } from 'node:crypto'
import { mkdirSync, mkdtempSync, writeFileSync, readFileSync, rmSync, readdirSync } from 'node:fs'
import { join } from 'node:path'
import { stage } from './package.mjs'

function fixture(t) {
  const root = mkdtempSync(join('docs/tests', 'fixture-'))
  t.after(() => rmSync(root, { recursive: true }))
  const dir = join(root, 'src-tauri/target/release/bundle/nsis')
  mkdirSync(dir, { recursive: true })
  for (const file of ['package.json', 'src-tauri/tauri.conf.json'])
    writeFileSync(join(root, file), JSON.stringify({ version: '0.1.0' }))
  const bytes = Buffer.alloc(128)
  bytes.write('MZ')
  const add = (name, data = bytes) => writeFileSync(join(dir, name), data)
  return { root, add, bytes }
}

const src = 'Demo_0.1.0_x64-setup.exe'
test('only the versioned installer and LF checksum are distributed', t => {
  const { root, add, bytes } = fixture(t)
  add(src)
  add('profile.json', '{}')
  stage(root)
  const dir = join(root, 'release-assets')
  const name = 'Open-GPT-Companion-v0.1.0-x64-setup.exe'
  assert.deepEqual(readdirSync(dir).sort(), [name, 'SHA256SUMS.txt'])
  assert.deepEqual(readFileSync(join(dir, name)), bytes)
  assert.equal(readFileSync(join(dir, 'SHA256SUMS.txt'), 'utf8'),
    createHash('sha256').update(bytes).digest('hex') + '  ' + name + '\n')
  assert.throws(() => stage(root), /EEXIST/)
})
test('rejects stale, ambiguous and truncated builds', t => {
  const { root, add } = fixture(t)
  add('Demo_0.0.1_x64-setup.exe')
  assert.throws(() => stage(root), /exactly one/)
  add(src, 'MZ')
  assert.throws(() => stage(root), /header/)
  add('Another_' + src)
  assert.throws(() => stage(root), /exactly one/)
})
test('rejects manifest drift', t => {
  const { root, add } = fixture(t)
  add(src)
  writeFileSync(join(root, 'package.json'), '{"version":"1.0.0"}')
  assert.throws(() => stage(root), /versions/)
})
