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

const TIP_D = /*#__PURE__*/ struct([enu(2), bytes]),
  ROUND_D = /*#__PURE__*/ struct([struct([u8]), u8, bytes, vec(TIP_D), bytes])

export const challengeDecode = /*#__PURE__*/ struct([
    arr(u8, 16),
    u16,
    u16,
    vec(ROUND_D)
  ]),
  clickEncode = /*#__PURE__*/ tuple([arrE(u8E, 16), vecE(tuple([u16E, u16E]))])
