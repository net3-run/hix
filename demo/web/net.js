// Instrumented transport wrapper for the demo page without mutating `globalThis.fetch`.

import { NET_FETCH, baseUrl, net, netSet } from './ui/hix/_.js'

let put_cnt = 0,
  put_hook = null

netSet(NET_FETCH, (url, init) => {
  if (init?.method === 'PUT') {
    ++put_cnt
    put_hook?.(put_cnt)
  }
  return fetch(url, init)
})

export const captchaLoad = async (signal) => {
    const resp = await net(baseUrl() + '/captcha', {
      method: 'POST',
      credentials: 'include',
      signal
    })
    if (!resp.ok) throw new Error('captcha HTTP ' + resp.status)
    return new Uint8Array(await resp.arrayBuffer())
  },
  putCnt = () => put_cnt,
  putOn = (fn) => {
    put_hook = fn
  }
