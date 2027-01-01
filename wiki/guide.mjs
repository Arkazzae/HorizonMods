// The guides. English comes straight from the README of each mod, without the parts for developers.
// Polish lives in `pl/<mod>.md`. Each of its sections carries a fingerprint of the English text it
// was translated from, so the build can tell which ones are out of date.
//
//   node wiki/guide.mjs angler            what there is to translate, with fingerprints
//   node wiki/guide.mjs --stale           sections whose English text has changed since
import { createHash } from 'node:crypto';
import { existsSync, readFileSync } from 'node:fs';
import { order, skipped } from './mods.mjs';

const root = new URL('../', import.meta.url);
const developer = /\]\((?:design|mod|tools|tests|engine|server)\/|`?(?:mod\/src|design)\/|`?tools\/[a-z]|#build-|\.hmod`|cargo |\.rs\b|MerryChristmasCraft|merrychristmascraft|christmasfestivities|original build/;

export const slug = (title) => title.toLowerCase().replace(/[^\p{L}\p{N} _-]/gu, '').trim().replace(/ /g, '-');
const fingerprint = (text) => createHash('sha1').update(text.replace(/\s+/g, ' ').trim()).digest('hex').slice(0, 8);

/** Blocks are separated by blank lines. A list, a table or a fence stays in one piece. */
function blocks(text) {
  const out = [];
  let fence = false;
  for (const line of text.split('\n')) {
    if (!line.trim() && !fence) {
      if (out.at(-1)?.length) out.push([]);
      continue;
    }
    if (line.startsWith('```')) fence = !fence;
    (out.at(-1) ?? out[out.push([]) - 1]).push(line);
  }
  return out.filter((b) => b.length).map((b) => b.join('\n'));
}

/** Drops what is only for developers: a sentence of a paragraph, an item of a list, or the whole block. */
function forPlayers(block, report) {
  const list = /^(?:[-*]|\d+\.) /.test(block);
  if (!developer.test(block)) return block;
  if (/^(?:```|\||!\[|<)/.test(block)) return report(block);
  const parts = block.split(list ? /\n(?=(?:[-*]|\d+\.) )/ : /(?<=[.!?])\s+(?=[\p{Lu}[*`])/u);
  return parts.filter((part) => !developer.test(part) || report(part)).join(list ? '\n' : ' ');
}

/** Sections of a README that players need: `{ id, level, title, text, print }`. */
export function english(mod, report = () => {}) {
  const sections = [{ id: 'intro', level: 1, title: '', text: '' }];
  let fence = false;
  for (const line of readFileSync(new URL(`mods/${mod}/README.md`, root), 'utf8').split('\n')) {
    if (line.startsWith('```')) fence = !fence;
    const head = !fence && line.match(/^(#{1,4}) (.+)$/);
    if (head?.[1] === '#') continue;
    if (head) sections.push({ id: slug(head[2]), level: head[1].length, title: head[2], text: '' });
    else sections.at(-1).text += line + '\n';
  }
  // Two sections may share a title. The later ones get a number, as on GitHub.
  const seen = {};
  for (const s of sections) {
    const n = (seen[s.id] = (seen[s.id] ?? -1) + 1);
    if (n) s.id += '-' + n;
  }
  const skip = skipped(mod);
  return sections
    .filter((s) => !skip(s.id))
    .map((s) => {
      const drop = (part) => void report(`${mod}#${s.id}: ${part.slice(0, 160).replace(/\n/g, ' ')}`);
      const text = blocks(s.text).map((b) => forPlayers(b, drop)).filter(Boolean).join('\n\n');
      return { ...s, text, print: fingerprint(s.title + '\n' + text) };
    })
    .filter((s, i, all) => s.text || (all[i + 1]?.level ?? 0) > s.level);
}

/** The Polish sections by ID. */
function polish(mod) {
  const file = new URL(`pl/${mod}.md`, import.meta.url);
  if (!existsSync(file)) return new Map();
  const parts = readFileSync(file, 'utf8').split(/^<!-- ([\w-]+) ([0-9a-f]{8}) -->$/m);
  const out = new Map();
  for (let i = 1; i < parts.length; i += 3) {
    const [, title = '', text] = parts[i + 2].trim().match(/^(?:#{2,4} (.+)\n*)?([\s\S]*)$/);
    out.set(parts[i], { print: parts[i + 1], title, text });
  }
  return out;
}

/** The guide of a mod in both languages. A section without a translation stays English and says so. */
export function guide(mod, warn) {
  const en = english(mod);
  const done = polish(mod);
  const pl = en.map((s) => {
    const own = done.get(s.id);
    if (!own) warn?.(`${mod}#${s.id} has no Polish text`);
    else if (own.print !== s.print) warn?.(`${mod}#${s.id} has changed since it was translated, now ${s.print}`);
    return own ? { ...s, title: own.title, text: own.text } : { ...s, foreign: true };
  });
  return { en, pl };
}

if (process.argv[1]?.endsWith('guide.mjs')) {
  const [what] = process.argv.slice(2);
  if (what === '--stale') for (const mod of order) guide(mod, console.log);
  else if (what === '--dropped') for (const mod of order) english(mod, console.log);
  else
    for (const s of english(what))
      console.log(`<!-- ${s.id} ${s.print} -->\n${s.title && '#'.repeat(s.level) + ' ' + s.title + '\n\n'}${s.text}\n`);
}
