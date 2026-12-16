// Instrumented transport wrapper for the demo page without mutating `globalThis.fetch`.

import { NET_FETCH, baseUrl, net, netSet } from './ui/hix/_.js'

export const putWatch = (onPut) =>
    netSet(NET_FETCH, (url, init) => {
      if (init?.method === 'PUT') onPut()
      return fetch(url, init)
    }),
  captchaLoad = async (signal) => {
    const resp = await net(baseUrl() + '/captcha', {
      method: 'POST',
      credentials: 'include',
      signal
    })
    if (!resp.ok) throw new Error('captcha HTTP ' + resp.status)
    return resp.bytes()
  }
