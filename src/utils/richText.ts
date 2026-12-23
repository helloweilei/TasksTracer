const ALLOWED_TAGS = new Set([
  'a',
  'b',
  'blockquote',
  'br',
  'code',
  'del',
  'div',
  'em',
  'h1',
  'h2',
  'h3',
  'i',
  'li',
  'ol',
  'p',
  'pre',
  's',
  'strong',
  'u',
  'ul',
]);

const RICH_TAG_PATTERN =
  /<\s*\/?\s*(?:a|b|blockquote|br|code|del|div|em|h[1-3]|i|li|ol|p|pre|s|strong|u|ul|img)\b/i;
const IMAGE_DATA_PATTERN = /^data:image\/(?:png|jpeg|gif|webp);base64,[a-z0-9+/]+=*$/i;
const BLOCK_TAGS = new Set(['blockquote', 'div', 'h1', 'h2', 'h3', 'li', 'p', 'pre']);

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;');
}

function plainTextToHtml(value: string): string {
  return value
    .replace(/\r\n?/g, '\n')
    .split('\n')
    .map((line) => (line ? `<p>${escapeHtml(line)}</p>` : '<p><br></p>'))
    .join('');
}

function safeLink(value: string): string | null {
  const href = value.trim();
  if (/^(https?:|mailto:)/i.test(href) || href.startsWith('#')) return href;
  return null;
}

export function sanitizeRichText(value: string | null | undefined): string {
  if (!value) return '';
  if (!RICH_TAG_PATTERN.test(value)) return plainTextToHtml(value);

  const parsed = new DOMParser().parseFromString(value, 'text/html');
  const cleanNode = (node: Node): string => {
    if (node.nodeType === 3) return escapeHtml(node.nodeValue || '');
    if (node.nodeType !== 1) return '';

    const element = node as HTMLElement;
    const tag = element.tagName.toLowerCase();
    if (tag === 'img') {
      const src = element.getAttribute('src') || '';
      if (!IMAGE_DATA_PATTERN.test(src)) return '';
      const alt = (element.getAttribute('alt') || '').slice(0, 500);
      return `<img src="${escapeHtml(src)}" alt="${escapeHtml(alt)}">`;
    }

    const children = Array.from(element.childNodes, cleanNode).join('');
    if (!ALLOWED_TAGS.has(tag)) return children;
    if (tag === 'br') return '<br>';
    if (tag === 'a') {
      const href = safeLink(element.getAttribute('href') || '');
      return href ? `<a href="${escapeHtml(href)}" rel="noopener noreferrer">${children}</a>` : children;
    }
    return `<${tag}>${children}</${tag}>`;
  };

  const html = Array.from(parsed.body.childNodes, cleanNode).join('');
  const textOnly = html.replace(/<[^>]*>/g, '').replace(/&nbsp;/g, ' ').trim();
  return !textOnly && !/<img\b/i.test(html) ? '' : html;
}

export function richTextToPlainText(value: string | null | undefined): string {
  const html = sanitizeRichText(value);
  if (!html) return '';

  const parsed = new DOMParser().parseFromString(html, 'text/html');
  const textFromNode = (node: Node): string => {
    if (node.nodeType === 3) return node.nodeValue || '';
    if (node.nodeType !== 1) return '';

    const element = node as HTMLElement;
    const tag = element.tagName.toLowerCase();
    if (tag === 'br') return '\n';
    if (tag === 'img') return element.getAttribute('alt') || '';

    const text = Array.from(element.childNodes, textFromNode).join('');
    return BLOCK_TAGS.has(tag) ? `${text}\n` : text;
  };

  return Array.from(parsed.body.childNodes, textFromNode)
    .join('')
    .replace(/[ \t]+\n/g, '\n')
    .replace(/\n{3,}/g, '\n\n')
    .trim();
}
