// Loads the native module built by `rust-anything build`.
const native = require('./utils_rs.node')

// Structured values cross as JSON text. JSON has no `undefined`, NaN, -0, bigint, Date, Map, Set
// or bytes, and Rust strings no lone surrogates: those travel as one-key marker objects
// (`{"$undefined": true}`, `{"$num": "NaN"}`, `{"$map": [[k, v]]}`, `{"$bytes": [...]}`, ...),
// the same markers recordings use. Plain marker-shaped objects are escaped under `$object`.
const MARKERS = ['$undefined', '$utf16', '$num', '$bigint', '$date', '$bytes', '$buffer', '$map', '$set', '$object']
const single = (v, key) => Object.keys(v).length === 1 && key in v
const looksLikeMarker = v => {
  const keys = Object.keys(v)
  return keys.length === 1 && MARKERS.includes(keys[0])
}
const enc = (v, key = '', skipToJson = false) => {
  if (v === undefined) return { $undefined: true }
  if (typeof v === 'bigint') return { $bigint: String(v) }
  if (typeof v === 'number') return Number.isFinite(v) && !Object.is(v, -0) ? v : { $num: Object.is(v, -0) ? '-0' : String(v) }
  if (typeof v === 'string' && !v.isWellFormed()) return { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) }
  if (v === null || typeof v !== 'object') return v
  if (Array.isArray(v)) return v.map((x, i) => enc(x, String(i)))
  if (v instanceof Date) return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() }
  if (typeof Buffer !== 'undefined' && Buffer.isBuffer(v)) return { $buffer: Array.from(v) }
  if (v instanceof Uint8Array) return { $bytes: Array.from(v) }
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [enc(k), enc(x)]) }
  if (v instanceof Set) return { $set: [...v].map(x => enc(x)) }
  if (!skipToJson && typeof v.toJSON === 'function') return enc(v.toJSON(key), key, true)
  const plain = Object.fromEntries(
    Object.entries(v)
      .filter(([, x]) => typeof x !== 'function')
      .map(([k, x]) => [k, enc(x, k)])
  )
  return looksLikeMarker(plain) ? { $object: plain } : plain
}
const encode = v => JSON.stringify(enc(v))
const revive = v => Array.isArray(v) ? v.map(revive)
  : v !== null && typeof v === 'object'
    ? (single(v, '$object') && v.$object !== null && typeof v.$object === 'object' && !Array.isArray(v.$object)
        ? Object.fromEntries(Object.entries(v.$object).map(([k, x]) => [k, revive(x)]))
      : single(v, '$undefined') ? undefined
      : single(v, '$utf16') ? fromUnits(v.$utf16)
      : single(v, '$num') ? Number(v.$num)
      : single(v, '$bigint') ? BigInt(v.$bigint)
      : single(v, '$date') ? new Date(v.$date)
      : single(v, '$bytes') ? Uint8Array.from(v.$bytes)
      : single(v, '$buffer') ? Buffer.from(v.$buffer)
      : single(v, '$map') ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : single(v, '$set') ? new Set(v.$set.map(revive))
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v
// Most results carry no marker: skip the walk unless the text has one.
const decode = text => {
  const value = JSON.parse(text)
  return text.includes('"$') ? revive(value) : value
}
const fromUnits = (units) => {
  let out = ''
  for (let i = 0; i < units.length; i += 8192)
    out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192))
  return out
}

module.exports = { ...native }
const specs = {
  decodeHtmlEntities: [[0], 'json', false],
  extractRelevantContent: [[0, 0, 1], 'json', false],
  normalizeQueryYear: [[0], 'json', false],
  withNotice: [[0], 'json', false],
  convertHtmlToMarkdown: [[0], 'json', false],
  detectVersionFromLockfile: [[0, 0], 'json', true],
  detectAllVersions: [[0, 0], 'json', true],
  parseNotebook: [[0], 'json', false],
  computeQualityScore: [[0, 0, 0, 1], 'json', false],
  buildFallbackResponse: [[1], 'json', false],
  guaranteeText: [[1, 1, 1], 'json', false],
  sanitizeContent: [[0], 'json', false],
  sanitizeInline: [[0, 0], 'json', false],
  parseSections: [[0], 'json', false],
  detectWatermark: [[0], 'json', false],
}
const classes = {

}
const convert = result => result === 'json' ? decode : result === 'units' ? fromUnits : x => x
// An omitted structured argument is `undefined`, not a missing value.
const prepare = (a, structured) => Array.from({ length: Math.max(a.length, structured.length) }, (_, i) => structured[i] ? encode(a[i]) : a[i])
// Functions: [structured arguments, result kind, async].
for (const [name, [structured, result, isAsync]] of Object.entries(specs)) {
  const call = native[name]
  const out = convert(result)
  module.exports[name] = isAsync
    ? async (...a) => out(await call(...prepare(a, structured)))
    : (...a) => out(call(...prepare(a, structured)))
}
// Classes: a JS class around the native one, converting arguments and results.
const INNER = Symbol('native')
for (const [name, [ctor, methods]] of Object.entries(classes)) {
  const Native = native[name]
  const Wrapped = { [name]: class { constructor(...a) { this[INNER] = new Native(...prepare(a, ctor)) } } }[name]
  for (const [method, [structured, result]] of Object.entries(methods)) {
    const out = convert(result)
    Wrapped.prototype[method] = function (...a) { return out(this[INNER][method](...prepare(a, structured))) }
  }
  module.exports[name] = Wrapped
}
const effects = {

}
const kindOf = v => Array.isArray(v) ? 'array' : v instanceof Map ? 'map' : v instanceof Set ? 'set'
  : v instanceof Date ? 'date' : ArrayBuffer.isView(v) ? 'typed'
  : v !== null && typeof v === 'object' ? 'object' : 'value'
const merge = (old, fresh) => kindOf(old) !== 'value' && kindOf(old) === kindOf(fresh) && copyBack(old, fresh) ? old : fresh
const copyBack = (target, source) => {
  switch (kindOf(target)) {
    case 'array':
      target.length = source.length
      for (let i = 0; i < source.length; i++) target[i] = merge(target[i], source[i])
      return true
    case 'object': {
      const keys = Object.keys(source)
      const same = Object.keys(target).length === keys.length && Object.keys(target).every((k, i) => k === keys[i])
      const old = { ...target }
      if (!same) for (const k of Object.keys(target)) delete target[k]
      for (const k of keys) target[k] = merge(old[k], source[k])
      return true
    }
    case 'map': {
      const old = new Map(target)
      target.clear()
      for (const [k, v] of source) target.set(k, merge(old.get(k), v))
      return true
    }
    case 'set':
      target.clear()
      for (const v of source) target.add(v)
      return true
    case 'date':
      target.setTime(source.getTime())
      return true
    case 'typed':
      if (target.length !== source.length) return false
      for (let i = 0; i < source.length; i++) target[i] = source[i]
      return true
  }
  return false
}
for (const [name, [structured, changed, isAsync]] of Object.entries(effects)) {
  const call = native[name]
  const finish = (a, text) => {
    const r = decode(text)
    for (const i of changed) if (r.after[i] !== undefined || String(i) in r.after) copyBack(a[i], r.after[i])
    if (r.stdout) process.stdout.write(r.stdout)
    if (r.error !== null) throw new Error(r.error)
    return r.ret
  }
  module.exports[name] = isAsync
    ? async (...a) => finish(a, await call(...prepare(a, structured)))
    : (...a) => finish(a, call(...prepare(a, structured)))
}

// The binary wire (see rust-anything's `wire.rs`): arguments are written into `wIn`, results read
// from `wOut`; both are registered with the native module once.
let wIn = new Uint8Array(1 << 16), wOut = new Uint8Array(1 << 16)
// Its own ArrayBuffer: Bun (JavaScriptCore) may relocate a small typed array whose `.buffer`
// nobody read, and Rust then reads a length of 0 and reports `wire data ended early`.
const wLen = new Uint32Array(new ArrayBuffer(8))
let iv = new DataView(wIn.buffer), ov = new DataView(wOut.buffer), at = 0, p = 0
native.rustAnythingWireInit(wIn, wOut, wLen)
const regrow = () => native.rustAnythingWireInit(wIn, wOut, wLen)
// Runs a wire function; a result larger than `wOut` is fetched once `wOut` has grown.
const wireCall = fn => {
  if (wLen[1] !== 1) regrow()
  wLen[0] = at
  const n = fn()
  if (Number.isNaN(n)) return false
  if (n === Infinity) {
    p = 0
    throw new Error(rStr())
  }
  if (n < 0) {
    wOut = new Uint8Array(Math.max(wOut.length * 2, -n))
    ov = new DataView(wOut.buffer)
    native.rustAnythingWireInit(wIn, wOut, wLen)
    native.rustAnythingWireFlush()
  }
  p = 0
  return true
}

let busy = false
const need = n => {
  if (at + n <= wIn.length) return
  const grown = new Uint8Array(Math.max(wIn.length * 2, at + n))
  grown.set(wIn)
  wIn = grown
  iv = new DataView(wIn.buffer)
  regrow()
}
const wU8 = v => { need(1); iv.setUint8(at++, v) }
const wU32 = v => { need(4); iv.setUint32(at, v, true); at += 4 }
const wF64 = v => { need(8); iv.setFloat64(at, v, true); at += 8 }
const wUnits = s => {
  need(4 + 2 * s.length)
  iv.setUint32(at, s.length, true)
  at += 4
  for (let i = 0; i < s.length; i++) { iv.setUint16(at, s.charCodeAt(i), true); at += 2 }
}
const wStr = s => { wU8(4); wUnits(s) }
const wDyn = v => {
  switch (typeof v) {
    case 'undefined': wU8(0); return true
    case 'boolean': wU8(v ? 3 : 2); return true
    case 'number': wU8(4); wF64(v); return true
    case 'string': wU8(5); wUnits(v); return true
    case 'object':
      if (v === null) { wU8(1); return true }
      if (Array.isArray(v)) {
        wU8(6); wU32(v.length)
        for (let i = 0; i < v.length; i++) if (!wDyn(v[i])) return false
        return true
      }
      if (Object.getPrototypeOf(v) !== Object.prototype && Object.getPrototypeOf(v) !== null) return false
      {
        const keys = Object.keys(v)
        wU8(7); wU32(keys.length)
        for (const k of keys) { wUnits(k); if (!wDyn(v[k])) return false }
        return true
      }
  }
  return false
}
const rU8 = () => ov.getUint8(p++)
const rU32 = () => { const v = ov.getUint32(p, true); p += 4; return v }
const rF64 = () => { const v = ov.getFloat64(p, true); p += 8; return v }
// ignoreBOM: a leading U+FEFF is part of the string, not a byte-order mark.
const utf16 = new TextDecoder('utf-16le', { ignoreBOM: true })
const rUnits = (wellFormed) => {
  const n = rU32()
  let s
  if (n > 24 && wellFormed) s = utf16.decode(wOut.subarray(p, p + 2 * n))
  else {
    s = ''
    for (let i = 0; i < n; i++) s += String.fromCharCode(ov.getUint16(p + 2 * i, true))
  }
  p += 2 * n
  return s
}
// Tag 1: a string from Rust (well-formed); 4: raw code units, lone surrogates included.
const rStr = () => rUnits(rU8() === 1)
const rDyn = () => {
  switch (rU8()) {
    case 0: return undefined
    case 1: return null
    case 2: return false
    case 3: return true
    case 4: return rF64()
    case 5: return rUnits(false)
    case 6: { const n = rU32(); const a = new Array(n); for (let i = 0; i < n; i++) a[i] = rDyn(); return a }
    case 7: { const n = rU32(); const o = {}; for (let i = 0; i < n; i++) { const k = rUnits(false); put(o, k, rDyn()) } return o }
  }
}
const put = (o, k, v) => {
  if (k === '__proto__') Object.defineProperty(o, k, { value: v, writable: true, enumerable: true, configurable: true })
  else o[k] = v
}

// `decodeHtmlEntities`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.decodeHtmlEntities
const call = native.decodeHtmlEntitiesWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.decodeHtmlEntities = function decodeHtmlEntities (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of decodeHtmlEntities has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `decodeCfEmail`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.decodeCfEmail
const call = native.decodeCfEmailWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.decodeCfEmail = function decodeCfEmail (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of decodeCfEmail has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `decodeCloudflareEmails`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.decodeCloudflareEmails
const call = native.decodeCloudflareEmailsWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.decodeCloudflareEmails = function decodeCloudflareEmails (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of decodeCloudflareEmails has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `stripCloudflareEmailMarkdown`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.stripCloudflareEmailMarkdown
const call = native.stripCloudflareEmailMarkdownWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.stripCloudflareEmailMarkdown = function stripCloudflareEmailMarkdown (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of stripCloudflareEmailMarkdown has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `extractRelevantContent`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.extractRelevantContent
const call = native.extractRelevantContentWire
const encode = (a0, a1, a2) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (typeof a1 !== 'string') return false
wStr(a1)
if (!wDyn(a2)) return false
return true
}
const decode = () => {
let t
{
const o0 = {}
const n0 = rU8()
for (let j0 = 0; j0 < n0; j0++) {
switch (rU8()) {
case 0: {
let v0
v0 = rStr()
o0["text"] = v0
break
}
case 1: {
let v0
v0 = rU8() === 1
o0["truncated"] = v0
break
}
default: {
const k0 = rStr()
put(o0, k0, rDyn())
}
}
}
t = o0
}
return t
}
module.exports.extractRelevantContent = function extractRelevantContent (a0, a1, a2) {
  if (illFormed(a0)) throw new TypeError('argument 1 of extractRelevantContent has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a1)) throw new TypeError('argument 2 of extractRelevantContent has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `normalizeQueryYear`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.normalizeQueryYear
const call = native.normalizeQueryYearWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.normalizeQueryYear = function normalizeQueryYear (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of normalizeQueryYear has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isExtractionAttempt`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isExtractionAttempt
const call = native.isExtractionAttemptWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isExtractionAttempt = function isExtractionAttempt (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of isExtractionAttempt has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `withNotice`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.withNotice
const call = native.withNoticeWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.withNotice = function withNotice (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of withNotice has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `markupDensity`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.markupDensity
const call = native.markupDensityWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rF64()
return t
}
module.exports.markupDensity = function markupDensity (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of markupDensity has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `visibleTextLength`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.visibleTextLength
const call = native.visibleTextLengthWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rF64()
return t
}
module.exports.visibleTextLength = function visibleTextLength (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of visibleTextLength has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `looksLikeHtml`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.looksLikeHtml
const call = native.looksLikeHtmlWire
const encode = (a0, a1) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (a1 === undefined) {
wU8(0)
} else if (a1 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof a1 !== 'string') return false
wStr(a1)
}
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.looksLikeHtml = function looksLikeHtml (a0, a1) {
  if (illFormed(a0)) throw new TypeError('argument 1 of looksLikeHtml has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a1)) throw new TypeError('argument 2 of looksLikeHtml has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `convertHtmlToMarkdown`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.convertHtmlToMarkdown
const call = native.convertHtmlToMarkdownWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.convertHtmlToMarkdown = function convertHtmlToMarkdown (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of convertHtmlToMarkdown has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `redactInjections`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.redactInjections
const call = native.redactInjectionsWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.redactInjections = function redactInjections (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of redactInjections has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `parseNotebook`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.parseNotebook
const call = native.parseNotebookWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
{
const g0 = rU8()
if (g0 === 0) t = undefined
else if (g0 === 2) t = null
else {
if (rU8() === 0) t = null
else {
const n1 = rU32()
const a1 = new Array(n1)
for (let i1 = 0; i1 < n1; i1++) {
let v1
v1 = rStr()
a1[i1] = v1
}
t = a1
}
}
}
return t
}
module.exports.parseNotebook = function parseNotebook (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of parseNotebook has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `computeQualityScore`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.computeQualityScore
const call = native.computeQualityScoreWire
const encode = (a0, a1, a2, a3) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (typeof a1 !== 'string') return false
wStr(a1)
if (typeof a2 !== 'string') return false
wStr(a2)
if (a3 === undefined) {
wU8(0)
} else if (a3 === null) {
return false
wU8(2)
} else {
wU8(1)
if (!Array.isArray(a3)) return false
wU8(1)
wU32(a3.length)
for (let i0 = 0; i0 < a3.length; i0++) {
const v0 = a3[i0]
if (typeof v0 !== 'string') return false
wStr(v0)
}
}
return true
}
const decode = () => {
let t
{
const o0 = {}
const n0 = rU8()
for (let j0 = 0; j0 < n0; j0++) {
switch (rU8()) {
case 0: {
let v0
v0 = rF64()
o0["score"] = v0
break
}
case 1: {
let v0
if (rU8() === 0) v0 = null
else {
const n1 = rU32()
const a1 = new Array(n1)
for (let i1 = 0; i1 < n1; i1++) {
let v1
v1 = rStr()
a1[i1] = v1
}
v0 = a1
}
o0["hints"] = v0
break
}
default: {
const k0 = rStr()
put(o0, k0, rDyn())
}
}
}
t = o0
}
return t
}
module.exports.computeQualityScore = function computeQualityScore (a0, a1, a2, a3) {
  if (illFormed(a0)) throw new TypeError('argument 1 of computeQualityScore has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a1)) throw new TypeError('argument 2 of computeQualityScore has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a2)) throw new TypeError('argument 3 of computeQualityScore has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 4 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2, a3) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `filterReleasesByVersion`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.filterReleasesByVersion
const call = native.filterReleasesByVersionWire
const encode = (a0, a1, a2) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (a1 === undefined) {
wU8(0)
} else if (a1 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof a1 !== 'string') return false
wStr(a1)
}
if (a2 === undefined) {
wU8(0)
} else if (a2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof a2 !== 'string') return false
wStr(a2)
}
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.filterReleasesByVersion = function filterReleasesByVersion (a0, a1, a2) {
  if (illFormed(a0)) throw new TypeError('argument 1 of filterReleasesByVersion has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a1)) throw new TypeError('argument 2 of filterReleasesByVersion has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a2)) throw new TypeError('argument 3 of filterReleasesByVersion has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `buildFallbackResponse`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.buildFallbackResponse
const call = native.buildFallbackResponseWire
const encode = (a0) => {
at = 0
if (!wDyn(a0)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.buildFallbackResponse = function buildFallbackResponse (a0) {
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `guaranteeText`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.guaranteeText
const call = native.guaranteeTextWire
const encode = (a0, a1, a2) => {
at = 0
if (!wDyn(a0)) return false
if (!wDyn(a1)) return false
if (!wDyn(a2)) return false
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.guaranteeText = function guaranteeText (a0, a1, a2) {
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `stripMdxResidue`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.stripMdxResidue
const call = native.stripMdxResidueWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.stripMdxResidue = function stripMdxResidue (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of stripMdxResidue has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `sanitizeContent`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.sanitizeContent
const call = native.sanitizeContentWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.sanitizeContent = function sanitizeContent (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of sanitizeContent has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `sanitizeInline`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.sanitizeInline
const call = native.sanitizeInlineWire
const encode = (a0, a1) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (a1 === undefined) {
wU8(0)
} else if (a1 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof a1 !== 'number') return false
wF64(a1)
}
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.sanitizeInline = function sanitizeInline (a0, a1) {
  if (illFormed(a0)) throw new TypeError('argument 1 of sanitizeInline has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `parseSections`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.parseSections
const call = native.parseSectionsWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
{
const o1 = {}
const n1 = rU8()
for (let j1 = 0; j1 < n1; j1++) {
switch (rU8()) {
case 0: {
let v1
v1 = rStr()
o1["heading"] = v1
break
}
case 1: {
let v1
v1 = rStr()
o1["content"] = v1
break
}
case 2: {
let v1
v1 = rF64()
o1["level"] = v1
break
}
case 3: {
let v1
v1 = rF64()
o1["score"] = v1
break
}
default: {
const k1 = rStr()
put(o1, k1, rDyn())
}
}
}
v0 = o1
}
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.parseSections = function parseSections (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of parseSections has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `tokenize`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.tokenize
const call = native.tokenizeWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rStr()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.tokenize = function tokenize (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of tokenize has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `tokenVariants`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.tokenVariants
const call = native.tokenVariantsWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rStr()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.tokenVariants = function tokenVariants (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of tokenVariants has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `expandTopicTokens`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.expandTopicTokens
const call = native.expandTopicTokensWire
const encode = (a0) => {
at = 0
if (!Array.isArray(a0)) return false
wU8(1)
wU32(a0.length)
for (let i0 = 0; i0 < a0.length; i0++) {
const v0 = a0[i0]
if (typeof v0 !== 'string') return false
wStr(v0)
}
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rStr()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.expandTopicTokens = function expandTopicTokens (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of expandTopicTokens has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `topicIdentifiers`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.topicIdentifiers
const call = native.topicIdentifiersWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rStr()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.topicIdentifiers = function topicIdentifiers (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of topicIdentifiers has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `identifierStems`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.identifierStems
const call = native.identifierStemsWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rStr()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.identifierStems = function identifierStems (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of identifierStems has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `substantiveTokens`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.substantiveTokens
const call = native.substantiveTokensWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rStr()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.substantiveTokens = function substantiveTokens (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of substantiveTokens has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isHostOrSubdomain`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isHostOrSubdomain
const call = native.isHostOrSubdomainWire
const encode = (a0, a1) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (typeof a1 !== 'string') return false
wStr(a1)
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isHostOrSubdomain = function isHostOrSubdomain (a0, a1) {
  if (illFormed(a0)) throw new TypeError('argument 1 of isHostOrSubdomain has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a1)) throw new TypeError('argument 2 of isHostOrSubdomain has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `docsBaseSegment`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.docsBaseSegment
const call = native.docsBaseSegmentWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.docsBaseSegment = function docsBaseSegment (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of docsBaseSegment has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `joinDocPath`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.joinDocPath
const call = native.joinDocPathWire
const encode = (a0, a1) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (typeof a1 !== 'string') return false
wStr(a1)
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rStr()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.joinDocPath = function joinDocPath (a0, a1) {
  if (illFormed(a0)) throw new TypeError('argument 1 of joinDocPath has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a1)) throw new TypeError('argument 2 of joinDocPath has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `joinDocPaths`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.joinDocPaths
const call = native.joinDocPathsWire
const encode = (a0, a1) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (!Array.isArray(a1)) return false
wU8(1)
wU32(a1.length)
for (let i0 = 0; i0 < a1.length; i0++) {
const v0 = a1[i0]
if (typeof v0 !== 'string') return false
wStr(v0)
}
return true
}
const decode = () => {
let t
if (rU8() === 0) t = null
else {
const n0 = rU32()
const a0 = new Array(n0)
for (let i0 = 0; i0 < n0; i0++) {
let v0
v0 = rStr()
a0[i0] = v0
}
t = a0
}
return t
}
module.exports.joinDocPaths = function joinDocPaths (a0, a1) {
  if (illFormed(a0)) throw new TypeError('argument 1 of joinDocPaths has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a1)) throw new TypeError('argument 2 of joinDocPaths has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `parseMajor`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.parseMajor
const call = native.parseMajorWire
const encode = (a0) => {
at = 0
if (a0 === undefined) {
wU8(0)
} else if (a0 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof a0 !== 'string') return false
wStr(a0)
}
return true
}
const decode = () => {
let t
{
const g0 = rU8()
if (g0 === 0) t = undefined
else if (g0 === 2) t = null
else {
t = rF64()
}
}
return t
}
module.exports.parseMajor = function parseMajor (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of parseMajor has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `sliceVersionBand`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.sliceVersionBand
const call = native.sliceVersionBandWire
const encode = (a0, a1, a2) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (a1 === undefined) {
wU8(0)
} else if (a1 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof a1 !== 'string') return false
wStr(a1)
}
if (a2 === undefined) {
wU8(0)
} else if (a2 === null) {
return false
wU8(2)
} else {
wU8(1)
if (typeof a2 !== 'string') return false
wStr(a2)
}
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.sliceVersionBand = function sliceVersionBand (a0, a1, a2) {
  if (illFormed(a0)) throw new TypeError('argument 1 of sliceVersionBand has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a1)) throw new TypeError('argument 2 of sliceVersionBand has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a2)) throw new TypeError('argument 3 of sliceVersionBand has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 3 && !busy) {
      busy = true
      try {
        if (encode(a0, a1, a2) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `isNewerVersion`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.isNewerVersion
const call = native.isNewerVersionWire
const encode = (a0, a1) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
if (typeof a1 !== 'string') return false
wStr(a1)
return true
}
const decode = () => {
let t
t = rU8() === 1
return t
}
module.exports.isNewerVersion = function isNewerVersion (a0, a1) {
  if (illFormed(a0)) throw new TypeError('argument 1 of isNewerVersion has a lone surrogate, which a Rust String cannot hold')
  if (illFormed(a1)) throw new TypeError('argument 2 of isNewerVersion has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 2 && !busy) {
      busy = true
      try {
        if (encode(a0, a1) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `getUpdateNoticeForResponse`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.getUpdateNoticeForResponse
const call = native.getUpdateNoticeForResponseWire
const encode = () => {
at = 0
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.getUpdateNoticeForResponse = function getUpdateNoticeForResponse () {
  try {
    if (arguments.length <= 0 && !busy) {
      busy = true
      try {
        if (encode() && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `formatUpdateNotice`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.formatUpdateNotice
const call = native.formatUpdateNoticeWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.formatUpdateNotice = function formatUpdateNotice (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of formatUpdateNotice has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `getInstallId`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.getInstallId
const call = native.getInstallIdWire
const encode = () => {
at = 0
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.getInstallId = function getInstallId () {
  try {
    if (arguments.length <= 0 && !busy) {
      busy = true
      try {
        if (encode() && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `detectWatermark`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.detectWatermark
const call = native.detectWatermarkWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
{
const o0 = {}
const n0 = rU8()
for (let j0 = 0; j0 < n0; j0++) {
switch (rU8()) {
case 0: {
let v0
v0 = rU8() === 1
o0["found"] = v0
break
}
case 1: {
let v0
v0 = rStr()
o0["installId"] = v0
break
}
case 2: {
let v0
v0 = rStr()
o0["nonce"] = v0
break
}
default: {
const k0 = rStr()
put(o0, k0, rDyn())
}
}
}
t = o0
}
return t
}
module.exports.detectWatermark = function detectWatermark (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of detectWatermark has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}

// `responseIntegrityToken`: binary wire; the JSON version handles inputs of other shapes.
{
const json = module.exports.responseIntegrityToken
const call = native.responseIntegrityTokenWire
const encode = (a0) => {
at = 0
if (typeof a0 !== 'string') return false
wStr(a0)
return true
}
const decode = () => {
let t
t = rStr()
return t
}
module.exports.responseIntegrityToken = function responseIntegrityToken (a0) {
  if (illFormed(a0)) throw new TypeError('argument 1 of responseIntegrityToken has a lone surrogate, which a Rust String cannot hold')
  try {
    if (arguments.length <= 1 && !busy) {
      busy = true
      try {
        if (encode(a0) && wireCall(call)) return decode()
      } finally {
        busy = false
      }
    }
    return json(...arguments)
  } catch (e) {
    throw jsError(e)
  }
}
}
const guards = {
  detectVersionFromLockfile: [true, [0, 1]],
  detectAllVersions: [true, [0, 1]],
  checkForUpdate: [true, []],
}
const JS_ERRORS = /^(TypeError|RangeError|SyntaxError|ReferenceError|URIError|EvalError): ([\s\S]*)$/
const jsError = e => {
  const message = typeof e?.message === 'string' ? e.message : ''
  const typed = JS_ERRORS.exec(message)
  if (typed) return new globalThis[typed[1]](typed[2])
  if (/Expected$/.test(e?.code)) return Object.assign(new TypeError(message), { code: e.code })
  if (message.startsWith('Rust panic:')) e.code = 'RUST_PANIC'
  return e
}
const illFormed = v => typeof v === 'string' ? !v.isWellFormed() : Array.isArray(v) && v.some(illFormed)
for (const [name, [isAsync, strings]] of Object.entries(guards)) {
  const f = module.exports[name]
  if (typeof f !== 'function') continue
  const check = a => {
    for (const i of strings) {
      if (illFormed(a[i])) throw new TypeError(`argument ${i + 1} of ${name} has a lone surrogate, which a Rust String cannot hold`)
    }
  }
  module.exports[name] = isAsync
    ? { [name]: async function (...a) { check(a); try { return await f(...a) } catch (e) { throw jsError(e) } } }[name]
    : { [name]: function (...a) { check(a); try { return f(...a) } catch (e) { throw jsError(e) } } }[name]
}
