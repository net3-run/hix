// End-to-end check of the demo: starts the built server, then drives it with
// the generated browser modules exactly like the page does.
import { afterAll, beforeAll, expect, test } from 'bun:test'
import {
  existsSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync
} from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

import {
  arr,
  bytes,
  enu,
  struct,
  u8,
  u16,
  vec
} from '@i18n.site/icode/decode.js'
import {
  arr as arrE,
  tuple,
  u8 as u8E,
  u16 as u16E,
  vec as vecE
} from '@i18n.site/icode/encode.js'
import { ERR_PAYLOAD, ERR_STATE, statusOf } from '@i18n.site/icode/hix/err.js'
import { NET_BASE, ON_CAPTCHA, net, set } from '@i18n.site/icode/hix/net.js'
import { STATE_CAPTCHA } from '@i18n.site/icode/hix/state.js'

const HERE = import.meta.dirname,
  BIN = join(HERE, 'target', 'debug', 'hix_demo'),
  TIP_D = struct([enu(2), bytes]),
  ROUND_D = struct([struct([u8]), u8, bytes, vec(TIP_D), bytes]),
  CHALLENGE_D = struct([arr(u8, 16), u16, u16, vec(ROUND_D)]),
  CLICK_E = tuple([arrE(u8E, 16), vecE(tuple([u16E, u16E]))])

let tmp = null,
  proc = null,
  base = '',
  api = null

beforeAll(async () => {
  if (!existsSync(BIN)) throw new Error('run ./build.sh first')
  tmp = mkdtempSync(join(tmpdir(), 'hix_demo_'))
  const ready = join(tmp, 'ready')
  proc = Bun.spawn([BIN], {
    cwd: HERE,
    env: { ...process.env, PORT: '0', HIX_DEMO_READY: ready },
    stdout: 'pipe',
    stderr: 'pipe'
  })
  let port = ''
  for (let i = 0; i < 400; ++i) {
    if (existsSync(ready)) {
      port = readFileSync(ready, 'utf8').trim()
      break
    }
    if (proc.exitCode !== null) break
    await Bun.sleep(50)
  }
  if (!port) {
    proc.kill('SIGKILL')
    throw new Error(
      'demo server did not start:\n' + (await new Response(proc.stderr).text())
    )
  }
  base = 'http://127.0.0.1:' + port
  set(NET_BASE, base)
  api = await import(
    pathToFileURL(join(HERE, 'web', 'gen', 'Todo', 'api.js')).href
  )
})

afterAll(() => {
  proc?.kill('SIGTERM')
  if (tmp) rmSync(tmp, { recursive: true, force: true })
})

test('page and bundle are served by the demo itself', async () => {
  const page = await net(base + '/')
  expect(page.headers.get('content-type')).toContain('text/html')
  expect(await page.text()).toContain('/app.js')
  const app = await net(base + '/app.js')
  expect(app.headers.get('content-type')).toContain('javascript')
  const text = await app.text()
  expect(text).toContain('"todo"')
  expect(text).not.toContain('globalThis.fetch')
})

test('add, list and typed business errors', async () => {
  expect(await api.list()).toEqual([])
  const item = await api.add('  first  ')
  expect(item[api.TODO_TITLE]).toBe('first')
  expect(item[api.TODO_DONE]).toBe(false)
  expect(await api.list()).toHaveLength(1)
  let err = null
  try {
    await api.add('   ')
  } catch (caught) {
    err = caught
  }
  expect(err).toBe(api.TODO_ERR_EMPTY_TITLE)
  expect(await api.toggle(item[api.TODO_ID])).toBe(true)
  let missing = null
  try {
    await api.toggle(999)
  } catch (caught) {
    missing = caught
  }
  expect(missing).toBe(api.TODO_ERR_NOT_FOUND)
})

test('device cookie, client ip and Set-Cookie', async () => {
  const [device, ip] = (await api.who()).split('|')
  expect(device).toHaveLength(22)
  expect(ip).toBe('127.0.0.1')
  expect(await api.login('alice')).toBe('hello, alice')
})

test('captcha POST challenge, reqCap codegen, and CORS preflight work end to end', async () => {
  const entry_li = readdirSync(join(HERE, 'web', 'gen')).sort()
  expect(entry_li).toEqual(['Todo'])
  const gen_code = readFileSync(
    join(HERE, 'web', 'gen', 'Todo', 'api.js'),
    'utf8'
  )
  expect(gen_code).toContain('reqCap')
  expect(gen_code).toContain('clear = /*#__PURE__*/ reqCap.bind(')

  expect(await api.list()).toHaveLength(1)
  const origin = 'http://127.0.0.1:3001'
  for (const [path, method, hdr] of [
    ['/captcha', 'POST', 'accept-language'],
    ['/todo', 'PUT', 'accept-language, c']
  ]) {
    const preflight = await fetch(base + path, {
      method: 'OPTIONS',
      headers: {
        Origin: origin,
        'Access-Control-Request-Method': method,
        'Access-Control-Request-Headers': hdr
      }
    })
    expect(preflight.status).toBe(204)
    expect(preflight.headers.get('access-control-allow-origin')).toBe(origin)
    expect(preflight.headers.get('access-control-allow-credentials')).toBe(
      'true'
    )
    const allowed = preflight.headers
      .get('access-control-allow-headers')
      .toLowerCase()
    expect(allowed).toContain('accept-language')
    if (hdr.split(',').some((h) => h.trim() === 'c')) {
      expect(allowed).toContain('c')
    }
  }

  const challenge = await fetch(base + '/captcha', {
    method: 'POST',
    headers: { Origin: origin },
    credentials: 'include'
  })
  expect(challenge.status).toBe(200)
  expect(challenge.headers.get('access-control-allow-origin')).toBe(origin)
  expect(challenge.headers.get('access-control-allow-credentials')).toBe('true')
  expect(challenge.headers.get('content-type')).toBe('application/octet-stream')
  const ch = CHALLENGE_D(new Uint8Array(await challenge.arrayBuffer()))
  expect(ch[0]).toHaveLength(16)
  expect(ch[1]).toBe(350)
  expect(ch[2]).toBe(350)
  expect(ch[3]).toHaveLength(2)

  // Unset ON_CAPTCHA falls back to a headerless PUT returning State::Captcha.
  let err = null
  try {
    await api.clear()
  } catch (caught) {
    err = caught
  }
  expect(statusOf(err)[ERR_STATE]).toBe(STATE_CAPTCHA)
  const retry_ch = CHALLENGE_D(statusOf(err)[ERR_PAYLOAD])
  expect(retry_ch[0]).toHaveLength(16)
  expect(retry_ch[3]).toHaveLength(2)

  // Returning without calling submit aborts reqCap before any PUT.
  set(ON_CAPTCHA, async () => {})
  let aborted = null
  try {
    await api.clear()
  } catch (caught) {
    aborted = caught
  }
  expect(aborted.name).toBe('AbortError')

  // Submitting wrong coordinates returns a fresh decodable Challenge in-place.
  let in_place_ch = null
  set(ON_CAPTCHA, async (_ch, _signal, submit) => {
    const res = await submit(CLICK_E([ch[0], [[0, 0]]]))
    expect(res).toBeInstanceOf(Uint8Array)
    in_place_ch = CHALLENGE_D(res)
  })
  let canceled = null
  try {
    await api.clear()
  } catch (caught) {
    canceled = caught
  } finally {
    set(ON_CAPTCHA, null)
  }
  expect(canceled.name).toBe('AbortError')
  expect(in_place_ch[0]).toHaveLength(16)
  expect(in_place_ch[3]).toHaveLength(2)
  expect(await api.list()).toHaveLength(1)
}, 30_000)

test('streaming yields in order', async () => {
  const got = []
  for await (const val of api.progress(4, 1)) got.push(val)
  expect(got).toEqual([0, 1, 2, 3])
})
