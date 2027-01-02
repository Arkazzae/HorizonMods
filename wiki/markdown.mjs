// The part of Markdown that the guides use, as HTML.
//
//   link(target, label)   where a link of the README leads on the wiki, as `{ href, label }` or null for plain text
//   name(text)            HTML for a cell or a bold text that is the name of a thing, or null
//   image(path)           the address of a picture
export const escape = (t) => t.replace(/&(?!\w+;|#\d+;)/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
export const plain = (t) => t.replace(/!\[[^\]]*\]\([^)]*\)/g, '').replace(/\[([^\]]+)\]\([^)]+\)/g, '$1').replace(/[*`]/g, '').replace(/\s+/g, ' ').trim();
const cells = (row) => row.trim().replace(/^\||\|$/g, '').split(/(?<!\\)\|/).map((c) => c.trim().replaceAll('\\|', '|'));

export function inline(text, use) {
  const kept = [];
  const keep = (html) => `\u0001${kept.push(html) - 1}\u0002`;
  let t = text.replace(/\s*\n\s*/g, ' ');
  t = t.replace(/`([^`]+)`/g, (_, c) => keep(`<code>${escape(c)}</code>`));
  t = t.replace(/!\[([^\]]*)\]\(([^)]+)\)/g, (_, alt, src) => keep(`<img src="${use.image(src)}" alt="${escape(alt)}" loading="lazy">`));
  t = t.replace(/\[((?:[^\]\[]|\[[^\]]*\])+)\]\(([^)\s]+)\)/g, (_, label, target) => {
    const to = use.link(target);
    return to ? keep(`<a href="${to}">`) + label + keep('</a>') : label;
  });
  t = t.replace(/<br\s*\/?>/g, () => keep('<br>'));
  t = escape(t);
  t = t.replace(/\*\*(.+?)\*\*/g, (_, b) => use.name?.(b) ?? `<strong>${b}</strong>`);
  t = t.replace(/(^|[^\w*])\*(?!\s)(.+?)\*(?!\w)/g, '$1<em>$2</em>').replace(/(^|[^\w])_(?!\s)([^_]+)_(?!\w)/g, '$1<em>$2</em>');
  for (let n = 0; n < 3; n++) t = t.replace(/\u0001(\d+)\u0002/g, (_, i) => kept[i]);
  return t;
}

/** Items of a list, with the lines and lists that belong to them. */
const items = (block) => block.split(/\n(?=(?:[-*]|\d+\.) )/).map((i) => i.replace(/^(?:[-*]|\d+\.) /, ''));

/** Splits a text into blocks the way `html` and the excerpts count them. */
export function blocks(text) {
  const out = [];
  let fence = false;
  let open = false;
  for (const line of text.split('\n')) {
    if (!line.trim() && !fence) {
      open = false;
      continue;
    }
    if (line.startsWith('```')) fence = !fence;
    if (open) out[out.length - 1] += '\n' + line;
    else out.push(line);
    open = true;
  }
  // An indented paragraph after a list still belongs to its last item.
  return out.reduce((all, b) => (/^\s{2,}/.test(b) && /^(?:[-*]|\d+\.) /.test(all.at(-1) ?? '') ? [...all.slice(0, -1), all.at(-1) + '\n' + b] : [...all, b]), []);
}

export function html(text, use) {
  const list = blocks(text);
  let out = '';
  for (let n = 0; n < list.length; n++) {
    const b = list[n];
    if (b.startsWith('```')) out += `<pre><code>${escape(b.replace(/^```.*\n|\n```$/g, ''))}</code></pre>`;
    else if (/^#{2,5} /.test(b)) out += `<h4>${inline(b.replace(/^#+ /, ''), use)}</h4>`;
    else if (/^\|/.test(b)) {
      const rows = b.split('\n');
      const ends = cells(rows[1]).map((c) => (/^-+:$/.test(c) ? ' class="n"' : ''));
      const pictures = /^!\[/.test(cells(rows[2] ?? '')[0] ?? '');
      if (pictures) {
        const heads = cells(rows[0]);
        out += `<div class="pair">${cells(rows[2]).map((c, i) => `<figure>${inline(c, use)}<figcaption>${inline(heads[i], use)}</figcaption></figure>`).join('')}</div>`;
        continue;
      }
      const cell = (c, i) => `<td${ends[i] ?? ''}>${(i === 0 && use.name?.(c)) || inline(c, use)}</td>`;
      const heads = cells(rows[0]);
      // A table without heads is a grid of ingredients.
      out += `<div class="wide"><table>${heads.some(Boolean) ? `<thead><tr>${heads.map((c, i) => `<th${ends[i] ?? ''}>${inline(c, use)}</th>`).join('')}</tr></thead>` : ''}<tbody>${rows.slice(2).map((r) => `<tr>${cells(r).map(cell).join('')}</tr>`).join('')}</tbody></table></div>`;
    } else if (/^(?:[-*]|\d+\.) /.test(b)) {
      const tag = /^\d/.test(b) ? 'ol' : 'ul';
      out += `<${tag}>${items(b).map((i) => `<li>${inline(i, use)}</li>`).join('')}</${tag}>`;
    } else if (/^!\[[^\]]*\]\([^)]+\)$/.test(b.replace(/\n/g, ' '))) {
      const note = /^\*[^*][\s\S]*\*[^*]*$/.test(list[n + 1] ?? '') ? list[++n] : '';
      out += `<figure>${inline(b, use)}${note && `<figcaption>${inline(note.replace(/\*/g, ''), use)}</figcaption>`}</figure>`;
    } else out += `<p>${inline(b, use)}</p>`;
  }
  return out;
}

const rowsOf = (b) => (b[0] === '|' ? b.split('\n').slice(2) : /^(?:[-*]|\d+\.) /.test(b) ? items(b) : [b]);
/** Where a phrase stands: `[block, row or item]`. */
export function row(text, phrase) {
  const list = blocks(text);
  const n = list.findIndex((b) => plain(b).includes(phrase));
  return n < 0 ? null : [n, Math.max(0, rowsOf(list[n]).findIndex((r) => plain(r).includes(phrase)))];
}
/** The n-th plain paragraph. */
export function lead(text, n = 0) {
  const at = blocks(text).map((b, i) => (/^(?:```|!\[|\||#|\*[^*])/.test(b) ? -1 : i)).filter((i) => i >= 0)[n];
  return at === undefined ? null : [at, 0];
}

/**
 * The smallest piece that talks about a name: `[block, row or item]`, or null. A table row that starts with it wins.
 * `other` tells whether a row is about something else, as the one of Tomato Soup is for a tomato.
 */
export function find(text, word, other = () => false) {
  let best = null;
  blocks(text).forEach((b, n) => {
    if (/^(?:```|!\[)/.test(b)) return;
    rowsOf(b).forEach((row, i) => {
      const words = plain(b[0] === '|' ? cells(row)[0] : row);
      const at = words.search(word);
      if (at < 0 || (b[0] === '|' && other(words))) return;
      const rank = b[0] === '|' ? (at === 0 ? 4 : 1) : at === 0 ? 3 : 2;
      if (!best || rank > best.rank) best = { at: [n, i], rank };
    });
  });
  return best;
}
/** The same piece of another language, as HTML. Rows come out as their cells with the heads of the columns. */
export function piece(text, [n, i], use) {
  const b = blocks(text)[n];
  if (!b) return '';
  if (b[0] === '|') {
    const rows = b.split('\n');
    const heads = cells(rows[0]);
    const row = cells(rows[i + 2] ?? '');
    const rest = row.slice(1).map((c, k) => [heads[k + 1], c]).filter(([, c]) => c && c !== '—');
    return `<dl>${rest.map(([h, c]) => `<div><dt>${inline(h ?? '', use)}</dt><dd>${inline(c, use)}</dd></div>`).join('')}</dl>`;
  }
  return `<p>${inline(/^(?:[-*]|\d+\.) /.test(b) ? (items(b)[i] ?? '') : b, use)}</p>`;
}
