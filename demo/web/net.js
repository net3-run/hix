// Instrumented transport wrapper for the demo page without mutating `globalThis.fetch`.

import { NET_FETCH, set } from '@i18n.site/icode/hix/net.js'

let put_cnt = 0,
  put_hook = null

set(NET_FETCH, (url, init) => {
  if (init?.method === 'PUT') {
    ++put_cnt
    put_hook?.(put_cnt)
  }
  return fetch(url, init)
})

export const putCnt = () => put_cnt,
  putOn = (fn) => {
    put_hook = fn
  }
