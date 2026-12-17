// End-to-end check of the demo: starts the built server, then drives it with
// the generated browser modules exactly like the page does.
import {
  afterAll,
  afterEach,
  beforeAll,
  describe,
  expect,
  test
} from 'bun:test'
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

import { caught, serverUrl, stopServer } from '../test/runtime.js'
import { challengeDecode, clickEncode } from './testCodec.js'
import {
  setCaptcha,
  ERR_PAYLOAD,
  ERR_STATE,
  statusOf,
  init,
  net,
  STATE_CAPTCHA
} from './web/ui/hix/_.js'

const HERE = import.meta.dirname,
  BIN = join(HERE, 'target', 'debug', 'hix_demo')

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
  base = await serverUrl(proc, ready, 400)
  init(base)
  api = await import(
    pathToFileURL(join(HERE, 'web', 'ui', 'Todo.hix', 'api.js')).href
  )
})

afterAll(async () => {
  await stopServer(proc)
  if (tmp) rmSync(tmp, { recursive: true, force: true })
})

test('page and bundle are served by the demo itself', async () => {
  const page = await net(base + '/')
  expect(page.headers.get('content-type')).toContain('text/html')
  expect(await page.text()).toContain('/app.js')
  const app = await net(base + '/app.js')
  expect(app.headers.get('content-type')).toContain('javascript')
  const text = await app.text()
  expect(text).toContain('Todo.hix/api.js')
  expect(text).not.toContain('globalThis.fetch')
})

test('device cookie, client ip and Set-Cookie', async () => {
  const [device, ip] = (await api.who()).split('|')
  expect(device).toHaveLength(22)
  expect(ip).toBe('127.0.0.1')
  expect(await api.login('alice')).toBe('hello, alice')
})

describe('a nonempty todo list', () => {
  let item
  beforeAll(async () => {
    expect(await api.list()).toEqual([])
    item = await api.add('  first  ')
    expect(item[api.TODO_TITLE]).toBe('first')
    expect(item[api.TODO_DONE]).toBe(false)
    expect(await api.list()).toHaveLength(1)
  })

  test('toggle and typed business errors', async () => {
    expect(await caught(api.add('   '))).toBe(api.TODO_ERR_EMPTY_TITLE)
    expect(await api.toggle(item[api.TODO_ID])).toBe(true)
    expect(await caught(api.toggle(999))).toBe(api.TODO_ERR_NOT_FOUND)
  })

  afterEach(() => {
    setCaptcha(null)
  })

  test('captcha POST challenge, reqCap codegen, and CORS preflight work end to end', async () => {
    const entry_li = readdirSync(join(HERE, 'web', 'ui')).filter((name) =>
      name.endsWith('.hix')
    )
    expect(entry_li).toContain('Todo.hix')
    const gen_code = readFileSync(
      join(HERE, 'web', 'ui', 'Todo.hix', 'api.js'),
      'utf8'
    )
    expect(gen_code).toContain('../hix/_.js')
    expect(gen_code).toContain('clear = /*#__PURE__*/ reqCap.bind(')
    expect(gen_code).toContain('verify = /*#__PURE__*/ reqCap.bind(0, R, 8,')

    expect(await api.list()).toHaveLength(1)
    const origin = 'http://127.0.0.1:3001'
    for (const [path, method, hdr] of [
      ['/captcha', 'POST', 'accept-language'],
      ['/todo', 'PUT', 'accept-language']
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
        .split(',')
        .map((name) => name.trim())
      expect(allowed).toContain(hdr)
      expect(allowed).not.toContain('c')
    }

    const challenge = await fetch(base + '/captcha', {
      method: 'POST',
      headers: { Origin: origin },
      credentials: 'include'
    })
    expect(challenge.status).toBe(200)
    expect(challenge.headers.get('access-control-allow-origin')).toBe(origin)
    expect(challenge.headers.get('access-control-allow-credentials')).toBe(
      'true'
    )
    expect(challenge.headers.get('content-type')).toBe(
      'application/octet-stream'
    )
    const ch = challengeDecode(await challenge.bytes())
    expect(ch[0]).toHaveLength(16)
    expect(ch[1]).toBe(318)
    expect(ch[2]).toBe(318)
    expect(ch[3]).toHaveLength(1)

    const [[[kind], tips, webp]] = ch[3]
    expect([kind, tips.length]).toEqual([1, 3])
    expect(
      tips.every((svg) => svg.startsWith('<svg ') && svg.endsWith('</svg>'))
    ).toBe(true)
    expect(new TextDecoder().decode(webp.slice(8, 12))).toBe('WEBP')
    const view = new DataView(webp.buffer, webp.byteOffset, webp.byteLength)
    let frames = 0
    for (let pos = 12; pos + 8 <= webp.length;) {
      if (view.getUint32(pos) === 0x414e4d46) ++frames
      const size = view.getUint32(pos + 4, true)
      pos += 8 + size + (size & 1)
    }
    expect(frames).toBe(12)

    // An unset solver falls back to a PUT with no extensions returning State::Captcha.
    const err = await caught(api.verify())
    expect(statusOf(err)[ERR_STATE]).toBe(STATE_CAPTCHA)
    const retry_ch = challengeDecode(statusOf(err)[ERR_PAYLOAD])
    expect(retry_ch[0]).toHaveLength(16)
    expect(retry_ch[3]).toHaveLength(1)

    // Returning without calling submit aborts reqCap before any PUT.
    setCaptcha(async () => {})
    expect((await caught(api.clear())).name).toBe('AbortError')

    // Submitting wrong coordinates returns a fresh decodable Challenge in-place.
    let in_place_ch = null
    setCaptcha(async (_ch, _signal, submit) => {
      const res = await submit(clickEncode([ch[0], [[0, 0]]]))
      expect(res).toBeInstanceOf(Uint8Array)
      in_place_ch = challengeDecode(res)
    })
    expect((await caught(api.clear())).name).toBe('AbortError')
    expect(in_place_ch[0]).toHaveLength(16)
    expect(in_place_ch[3]).toHaveLength(1)
    expect(await api.list()).toHaveLength(1)
  }, 30_000)
})

test('streaming yields in order', async () => {
  const got = []
  for await (const val of api.progress(4, 1)) got.push(val)
  expect(got).toEqual([0, 1, 2, 3])
})
