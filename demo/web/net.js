import { baseUrl, net, setFetch } from './ui/hix/_.js'

export const putWatch = (onPut) =>
    setFetch((url, init) => {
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
    return new Uint8Array(await resp.arrayBuffer())
  }
