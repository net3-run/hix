import { existsSync, readFileSync } from 'node:fs'

export async function caught(promise) {
  try {
    await promise
  } catch (err) {
    return err
  }
  throw new Error('expected the promise to reject')
}

export async function serverUrl(proc, ready, attempts) {
  for (let i = 0; i < attempts; ++i) {
    if (existsSync(ready)) {
      const port = readFileSync(ready, 'utf8').trim()
      if (port) return 'http://127.0.0.1:' + port
    }
    if (proc.exitCode !== null) break
    await Bun.sleep(50)
  }
  if (proc.exitCode === null) proc.kill('SIGKILL')
  const err = await new Response(proc.stderr).text()
  throw new Error('server did not become ready\n' + err)
}

export async function stopServer(proc) {
  if (!proc || proc.exitCode !== null) return
  proc.kill('SIGTERM')
  const timer = setTimeout(() => {
    if (proc.exitCode === null) proc.kill('SIGKILL')
  }, 2000)
  try {
    await proc.exited
  } finally {
    clearTimeout(timer)
  }
}
