import { afterAll, afterEach, beforeAll, expect, test } from 'bun:test'
import {
  cpSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync
} from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { pathToFileURL } from 'node:url'

import { ERR_STATE, statusOf } from '@i18n.site/icode/hix/err.js'
import {
  NET_BASE,
  NET_FETCH,
  ON_CAPTCHA,
  ON_STATUS,
  set
} from '@i18n.site/icode/hix/net.js'
import { REQ_HEADER, REQ_SIGNAL } from '@i18n.site/icode/hix/opt.js'
import {
  STATE_NEED_SIGNIN,
  STATE_RATE_LIMIT
} from '@i18n.site/icode/hix/state.js'

const HERE = import.meta.dirname,
  REPO = join(HERE, '..', '..'),
  HIO = join(REPO, '..', 'hio'),
  SRV_DIR = join(HERE, 'e2e_srv'),
  delay = (ms) => new Promise((resolve) => setTimeout(resolve, ms)),
  cleanEnv = () => {
    const env = { ...process.env }
    delete env.CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER
    delete env.CARGO_TARGET_DIR
    return env
  },
  run = async (program, arg_li, cwd) => {
    const proc = Bun.spawn([program, ...arg_li], {
      cwd,
      env: cleanEnv(),
      stdout: 'pipe',
      stderr: 'pipe'
    })
    const [out, err, code] = await Promise.all([
      new Response(proc.stdout).text(),
      new Response(proc.stderr).text(),
      proc.exited
    ])
    if (code !== 0) {
      throw new Error(
        program +
          ' ' +
          arg_li.join(' ') +
          ' failed (' +
          code +
          ')\n' +
          out +
          '\n' +
          err
      )
    }
    return [out, err]
  },
  writeManifest = (dir) => {
    const dep = (path) => '{ path = "' + join(REPO, path) + '" }'
    writeFileSync(
      join(dir, 'Cargo.toml'),
      `[package]
name = "hix_e2e_srv"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
hio = { path = "${join(HIO, 'hio')}", default-features = false, features = ["epoll", "tcp", "signal"] }
hix = ${dep('core')}
hix_cookie = ${dep('cookie')}
hix_captcha = ${dep('captcha')}
hio_srv = { path = "${join(HIO, 'http/srv')}" }
hio_srv_mw = { path = "${join(HIO, 'http/srv_mw')}" }
hio_exec = { path = "${join(HIO, 'kernel/exec')}" }
icode = "0.1.1"

[lints.clippy]
absolute_paths = "deny"
disallowed_types = "deny"
`
    )
  },
  spyFetch = () => {
    const call_li = []
    set(NET_FETCH, async (url, init) => {
      const resp = await fetch(url, init)
      call_li.push([
        String(url),
        init,
        new Headers(init?.headers),
        resp.status,
        resp.headers.getSetCookie?.() ?? []
      ])
      return resp
    })
    return call_li
  },
  caught = async (promise) => {
    try {
      await promise
    } catch (err) {
      return err
    }
    throw new Error('expected the promise to reject')
  },
  b64url = (buf) => Buffer.from(buf).toString('base64url')

let temp_dir = null,
  gen_js = null,
  srv_proc = null,
  api = null,
  hook_li = []

beforeAll(async () => {
  temp_dir = mkdtempSync(join(tmpdir(), 'hix_e2e_'))
  symlinkSync(join(REPO, 'node_modules'), join(temp_dir, 'node_modules'), 'dir')
  gen_js = join(temp_dir, 'gen')
  const crate = join(temp_dir, 'srv')
  cpSync(SRV_DIR, crate, { recursive: true })
  writeManifest(crate)

  await run(
    'cargo',
    [
      'run',
      '--offline',
      '-q',
      '--manifest-path',
      join(REPO, 'Cargo.toml'),
      '-p',
      'higen',
      '--bin',
      'higen',
      '--',
      crate,
      '-j',
      gen_js
    ],
    REPO
  )
  await run(
    'cargo',
    [
      'build',
      '--offline',
      '--manifest-path',
      join(crate, 'Cargo.toml'),
      '--target-dir',
      join(REPO, 'target')
    ],
    REPO
  )

  const bin = join(REPO, 'target', 'debug', 'hix_e2e_srv'),
    ready = join(temp_dir, 'ready')
  srv_proc = Bun.spawn([bin, ready], {
    cwd: temp_dir,
    env: cleanEnv(),
    stdout: 'pipe',
    stderr: 'pipe'
  })
  let port = ''
  for (let i = 0; i < 600; ++i) {
    if (existsSync(ready)) {
      port = readFileSync(ready, 'utf8').trim()
      break
    }
    if (srv_proc.exitCode !== null) break
    await delay(50)
  }
  if (!port) {
    srv_proc.kill('SIGKILL')
    const err = await new Response(srv_proc.stderr).text()
    throw new Error('e2e server did not become ready\n' + err)
  }
  set(NET_BASE, 'http://127.0.0.1:' + port)
  api = await import(pathToFileURL(join(gen_js, 'Demo', 'api.js')).href)
}, 300_000)

afterEach(() => {
  set(NET_FETCH, null)
  set(ON_CAPTCHA, null)
  for (const off of hook_li) off()
  hook_li = []
})

afterAll(async () => {
  set(NET_FETCH, null)
  if (srv_proc) {
    srv_proc.kill('SIGTERM')
    await Promise.race([srv_proc.exited, delay(2000)])
    if (srv_proc.exitCode === null) {
      srv_proc.kill('SIGKILL')
      await srv_proc.exited
    }
  }
  if (temp_dir) rmSync(temp_dir, { recursive: true, force: true })
})

test('concurrent calls share one PUT and settle out of order', async () => {
  const call_li = spyFetch(),
    order = [],
    runSlow = async () => {
      const val = await api.slow('s', 80)
      order.push('slow')
      return val
    },
    runFast = async () => {
      const val = await api.fast('f')
      order.push('fast')
      return val
    },
    [slow_val, fast_val] = await Promise.all([runSlow(), runFast()])
  expect(slow_val).toBe('slow:s')
  expect(fast_val).toBe('fast:f')
  expect(order).toEqual(['fast', 'slow'])
  expect(call_li.length).toBe(1)
  expect(call_li[0][0].endsWith('/demo')).toBe(true)
}, 30_000)

test('the write-head barrier returns Set-Cookie with the batch', async () => {
  const call_li = spyFetch(),
    [name, fast] = await Promise.all([api.login('alice'), api.fast('quick')])
  expect(name).toBe('alice')
  expect(fast).toBe('fast:quick')
  expect(call_li.length).toBe(1)
  const sid = call_li[0][4].find((val) => val.startsWith('sid='))
  expect(sid).toBeDefined()
  expect(sid.startsWith('sid=alice')).toBe(true)
  expect(sid).toContain('HttpOnly')
  expect(sid).toContain('Secure')
  expect(sid).toContain('SameSite=Lax')
  expect(sid).toContain('Partitioned')
}, 30_000)

test('CookieI issues and renews the device id and RealIp trusts proxies', async () => {
  const call_li = spyFetch(),
    first = await api.who(),
    [device, ip] = first.split('|')
  expect(ip).toBe('127.0.0.1')
  const id_cookie = call_li[0][4].find((val) => val.startsWith('i='))
  expect(id_cookie).toBeDefined()
  expect(id_cookie).toContain('HttpOnly')
  const id_pair = id_cookie.split(';')[0],
    device_id = id_pair.slice(2, 24),
    day = id_pair.slice(24)
  expect(device_id).toBe(device)
  expect(day).toHaveLength(4)

  // A stale day reissues the same id without a second cookie.
  const renewed = await api.who([
    [REQ_HEADER, [['Cookie', 'i=' + device_id + 'AAAA']]]
  ])
  expect(renewed.split('|')[0]).toBe(device)
  const renew_li = call_li[1][4],
    renewed_cookie = renew_li.find((val) => val.startsWith('i='))
  expect(renewed_cookie).toBeDefined()
  const renewed_value = renewed_cookie.split(';')[0].slice(2)
  expect(renewed_value.slice(0, 22)).toBe(device_id)
  expect(renewed_value.slice(22)).not.toBe('AAAA')
  expect(renew_li.some((val) => val.startsWith('r='))).toBe(false)

  // A live value must not renew again.
  const live = await api.who([[REQ_HEADER, [['Cookie', id_pair]]]])
  expect(live.split('|')[0]).toBe(device)
  expect(call_li[2][4]).toEqual([])

  const cf = await api.who([
    [REQ_HEADER, [['CF-Connecting-IP', '203.0.113.9']]]
  ])
  expect(cf.endsWith('|203.0.113.9')).toBe(true)
  const real = await api.who([[REQ_HEADER, [['X-Real-IP', '198.51.100.4']]]])
  expect(real.endsWith('|198.51.100.4')).toBe(true)
  const forwarded = await api.who([
    [REQ_HEADER, [['X-Forwarded-For', '192.0.2.8, 10.0.0.1']]]
  ])
  // The trusted proxy appends the address it saw; the trailing entry wins.
  expect(forwarded.endsWith('|10.0.0.1')).toBe(true)
}, 30_000)

test('proactive reqCap solves in-place and reactive State::Captcha retries once', async () => {
  let modal_cnt = 0
  set(ON_CAPTCHA, async (challenge, _signal, submit) => {
    const idx = ++modal_cnt
    expect(challenge.length).toBe(0)
    await delay(idx * 15)
    // First attempt fails with in-place challenge payload, second succeeds.
    const retry = await submit(new Uint8Array([0]))
    expect(retry).toBeInstanceOf(Uint8Array)
    expect(retry.length).toBeGreaterThan(0)
    const ok = await submit(new Uint8Array([idx, 7]))
    expect(ok).toBe(true)
  })
  const call_li = spyFetch(),
    [a, b] = await Promise.all([api.captcha('a'), api.captcha('b')])
  expect(a.startsWith('ok:a:')).toBe(true)
  expect(b.startsWith('ok:b:')).toBe(true)
  // The server decodes the token and echoes its exact bytes as hex.
  const echoed = [a, b].map((val) => val.split(':')[2]).sort()
  expect(echoed).toEqual(['0107', '0207'])
  expect(modal_cnt).toBe(2)
  // Proactive reqCap sends 0 unauthenticated PUTs; all 4 PUTs carry the `c` header.
  expect(call_li.length).toBe(4)
  for (const [, init, header] of call_li) {
    expect(init.credentials).toBe('include')
    expect(header.get('c')).toBeTruthy()
  }

  // Closing the modal without submitting cancels with AbortError and sends 0 PUTs.
  set(ON_CAPTCHA, async () => {})
  const cancelled = await caught(api.captcha('cancel'))
  expect(cancelled.name).toBe('AbortError')
  expect(call_li.length).toBe(4)

  // Reactive fallback via &Ctx extractor emits non-empty challenge before submit.
  let lazy_challenge = null
  set(ON_CAPTCHA, async (challenge, _signal, submit) => {
    lazy_challenge = challenge
    expect(await submit(new Uint8Array([9, 8]))).toBe(true)
  })
  expect(await api.captchaLazy('x')).toBe('lazy:x:0908')
  expect(lazy_challenge).toBeInstanceOf(Uint8Array)
  expect(lazy_challenge.length).toBeGreaterThan(0)
  expect(call_li.length).toBe(6)
  expect(call_li[5][2].get('c')).toBe(b64url([9, 8]))
}, 30_000)

test('streaming yields in real time and abort stops the producer', async () => {
  const got = [],
    ac = new AbortController(),
    err = await caught(
      (async () => {
        for await (const val of api.streamNum(1000, 5, [
          [REQ_SIGNAL, ac.signal]
        ])) {
          got.push(val)
          if (got.length === 3) ac.abort()
        }
      })()
    )
  expect(got).toEqual([0, 1, 2])
  expect(err.name).toBe('AbortError')
  await delay(150)
  const first = await api.streamSent()
  await delay(120)
  const second = await api.streamSent()
  expect(second).toBe(first)
  expect(second).toBeLessThan(100)
}, 30_000)

test('business errors keep their typed value and status hooks fire', async () => {
  const bad = await caught(api.biz(0))
  expect(bad).toBe(api.BIZ_ERR_BAD_PASSWORD)
  const locked = await caught(api.biz(1))
  expect(locked).toBe(api.BIZ_ERR_LOCKED)

  const seen = []
  hook_li.push(
    set(ON_STATUS, STATE_NEED_SIGNIN, (_payload, err) =>
      seen.push(statusOf(err)[ERR_STATE])
    )
  )
  hook_li.push(
    set(ON_STATUS, STATE_RATE_LIMIT, (_payload, err) =>
      seen.push(statusOf(err)[ERR_STATE])
    )
  )

  const signin = await caught(api.signin())
  expect(statusOf(signin)[ERR_STATE]).toBe(STATE_NEED_SIGNIN)
  const limit = await caught(api.limit())
  expect(statusOf(limit)[ERR_STATE]).toBe(STATE_RATE_LIMIT)
  expect(seen).toEqual([STATE_NEED_SIGNIN, STATE_RATE_LIMIT])
}, 30_000)
