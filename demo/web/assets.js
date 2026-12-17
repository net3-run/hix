#!/usr/bin/env bun
// Keep relative WebC imports intact. Only expose files from the current install.
import manifest from './dist/webc.json' with { type: 'json' }

const MIME = { js: 'text/javascript', css: 'text/css', svg: 'image/svg+xml' },
  { written_li, skipped_li, kept_li } = manifest,
  route_li = [],
  add = (url, path) => {
    const type = MIME[path.split('.').pop()]
    if (!type) return
    route_li.push(
      JSON.stringify('/' + url) +
        ' => (include_str!(' +
        JSON.stringify(path) +
        '), "' +
        type +
        '; charset=utf-8"),'
    )
  }

for (const file of [
  'Todo.hix/api.js',
  ...written_li,
  ...skipped_li,
  ...kept_li
]) {
  add('ui/' + file, '../ui/' + file)
}
for (const file of ['encode.js', 'decode.js']) add('icode/' + file, file)
console.log(
  'match ctx.path() {\n' +
    route_li.sort().join('\n') +
    '\n_ => return NoRoute.call(ctx).await,\n}'
)
