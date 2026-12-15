// Interactive click-captcha modal wired to `@i18n.site/icode/hix/net.js`.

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
import { ON_CAPTCHA, net, set } from '@i18n.site/icode/hix/net.js'

const TIP_D = /*#__PURE__*/ struct([enu(2), bytes]),
  ROUND_D = /*#__PURE__*/ struct([struct([u8]), u8, bytes, vec(TIP_D), bytes]),
  CHALLENGE_D = /*#__PURE__*/ struct([arr(u8, 16), u16, u16, vec(ROUND_D)]),
  CLICK_E = /*#__PURE__*/ tuple([arrE(u8E, 16), vecE(tuple([u16E, u16E]))]),
  TEXT_DEC = /*#__PURE__*/ new TextDecoder(),
  clamp = (val, lo, hi) => (val < lo ? lo : val > hi ? hi : val),
  elNew = (tag, css) => {
    const el = document.createElement(tag)
    if (css) el.style.cssText = css
    return el
  },
  tipSrc = ([fmt, data]) => {
    if (fmt === 0) {
      return (
        'data:image/svg+xml;charset=utf-8,' +
        encodeURIComponent(
          '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024">' +
            TEXT_DEC.decode(data) +
            '</svg>'
        )
      )
    }
    return URL.createObjectURL(new Blob([data], { type: 'image/webp' }))
  }

// Register click-captcha modal handler; closing without submitting aborts the RPC.
export default () =>
  set(ON_CAPTCHA, (challenge, signal, submit) => {
    if (signal?.aborted) return
    return new Promise((resolve) => {
      const dlg = elNew(
          'dialog',
          'padding:1rem;border:1px solid #8884;border-radius:.5rem;max-width:26rem'
        ),
        head = elNew(
          'div',
          'display:flex;justify-content:space-between;align-items:center;margin-bottom:.5rem'
        ),
        title = elNew('span', 'font-weight:600;font-size:.95rem'),
        tip_box = elNew(
          'div',
          'display:flex;gap:.4rem;align-items:center;min-height:2rem;margin-bottom:.5rem'
        ),
        btn_row = elNew('div', 'display:flex;gap:.4rem'),
        btn_ref = elNew('button'),
        btn_close = elNew('button'),
        stage = elNew(
          'div',
          'position:relative;user-select:none;cursor:crosshair'
        ),
        img = elNew('img', 'display:block;width:100%;height:auto'),
        dot_box = elNew('div', 'position:absolute;inset:0;pointer-events:none')

      btn_ref.textContent = '换一张'
      btn_close.textContent = '取消'
      img.draggable = false
      btn_row.append(btn_ref, btn_close)
      head.append(title, btn_row)
      stage.append(img, dot_box)
      dlg.append(head, tip_box, stage)
      document.body.append(dlg)

      let done = false,
        busy = false,
        seed = null,
        width = 350,
        height = 350,
        round_li = [],
        round_idx = 0,
        click_all_li = [],
        click_round_li = [],
        url_li = [],
        fetch_ac = null,
        retry_timer = null

      const revokeAll = () => {
          for (const url of url_li) URL.revokeObjectURL(url)
          url_li = []
        },
        timerClear = () => {
          if (retry_timer) {
            clearTimeout(retry_timer)
            retry_timer = null
          }
        },
        close = () => {
          if (done) return
          done = true
          timerClear()
          fetch_ac?.abort()
          signal?.removeEventListener('abort', close)
          revokeAll()
          dlg.close()
          dlg.remove()
          resolve()
        },
        dotDraw = () => {
          dot_box.textContent = ''
          click_round_li.forEach(([cx, cy], idx) => {
            const mark = elNew(
              'span',
              'position:absolute;transform:translate(-50%,-50%);width:1.4rem;height:1.4rem;' +
                'border-radius:999px;background:#1677ff;color:#fff;font-size:.75rem;' +
                'display:flex;align-items:center;justify-content:center'
            )
            mark.style.left = ((cx / width) * 100).toFixed(2) + '%'
            mark.style.top = ((cy / height) * 100).toFixed(2) + '%'
            mark.textContent = String(idx + 1)
            dot_box.append(mark)
          })
        },
        roundShow = (idx) => {
          round_idx = idx
          click_round_li = []
          dot_box.textContent = ''
          tip_box.textContent = ''
          revokeAll()
          const [[kind], cnt, arg_li, tip_li, webp] = round_li[idx],
            img_url = URL.createObjectURL(
              new Blob([webp], { type: 'image/webp' })
            )
          url_li.push(img_url)
          img.src = img_url
          if (kind === 1) {
            title.textContent =
              '第 ' +
              (idx + 1) +
              '/' +
              round_li.length +
              ' 轮：请按顺序点击（' +
              cnt +
              ' 个）'
            tip_li.forEach((tip, i) => {
              const src = tipSrc(tip),
                tip_img = elNew('img', 'width:1.5rem;height:1.5rem'),
                num = elNew('span', 'font-size:.75rem;opacity:.7')
              if (src.startsWith('blob:')) url_li.push(src)
              num.textContent = String(i + 1)
              tip_img.src = src
              tip_box.append(num, tip_img)
            })
          } else {
            title.textContent =
              '请按序号点击：' + Array.from(arg_li).join(' → ')
          }
        },
        challengeApply = (raw) => {
          const decoded = CHALLENGE_D(raw)
          seed = decoded[0]
          width = decoded[1]
          height = decoded[2]
          round_li = decoded[3]
          click_all_li = []
          click_round_li = []
          stage.style.aspectRatio = width + '/' + height
          roundShow(0)
        },
        load = async () => {
          timerClear()
          busy = true
          title.textContent = '加载验证码…'
          fetch_ac?.abort()
          fetch_ac = new AbortController()
          try {
            const resp = await net('/captcha', {
              method: 'POST',
              credentials: 'include',
              signal: fetch_ac.signal
            })
            if (done) return
            if (!resp.ok) {
              title.textContent = '加载失败，请重试'
              return
            }
            challengeApply(new Uint8Array(await resp.arrayBuffer()))
          } catch (err) {
            if (!done && err?.name !== 'AbortError') {
              title.textContent = '网络错误，请重试'
            }
          } finally {
            busy = false
          }
        }

      btn_ref.onclick = () => {
        if (!busy) load()
      }
      btn_close.onclick = close
      dlg.oncancel = (evt) => {
        evt.preventDefault()
        close()
      }
      stage.onclick = async (evt) => {
        if (busy || !seed) return
        const rect = stage.getBoundingClientRect()
        if (rect.width <= 0 || rect.height <= 0) return
        const cx = clamp(
            Math.round(((evt.clientX - rect.left) * width) / rect.width),
            0,
            width
          ),
          cy = clamp(
            Math.round(((evt.clientY - rect.top) * height) / rect.height),
            0,
            height
          )
        click_round_li.push([cx, cy])
        dotDraw()
        if (click_round_li.length < round_li[round_idx][1]) return
        click_all_li.push(...click_round_li)
        if (round_idx + 1 < round_li.length) {
          roundShow(round_idx + 1)
          return
        }
        busy = true
        title.textContent = '校验中…'
        let keep_busy = false
        try {
          const res = await submit(CLICK_E([seed, click_all_li]))
          if (done) return
          if (res?.constructor === Uint8Array) {
            keep_busy = true
            title.textContent = '点选有误，请重试'
            timerClear()
            retry_timer = setTimeout(() => {
              retry_timer = null
              if (done) return
              if (res.length) {
                try {
                  challengeApply(res)
                  busy = false
                  return
                } catch {}
              }
              load()
            }, 600)
            return
          }
          close()
        } catch (err) {
          if (done) return
          if (err?.name === 'AbortError') close()
          else {
            click_all_li = []
            click_round_li = []
            dot_box.textContent = ''
            title.textContent = '网络错误，请刷新重试'
          }
        } finally {
          if (!keep_busy) busy = false
        }
      }

      signal?.addEventListener('abort', close, { once: true })
      dlg.showModal()
      if (challenge.length) {
        try {
          challengeApply(challenge)
        } catch {
          load()
        }
      } else {
        load()
      }
    })
  })
